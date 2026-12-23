<!--
  Merge route (`/plans/merge`) — fold a confirmed-duplicate plan into a
  surviving one.

  Purpose:
    Collects the survivor's pid, the duplicate's pid, and an optional
    reason; optionally previews both records side by side; then merges
    after an explicit confirmation (the duplicate is soft-deleted). On
    success it links to the surviving plan and refreshes the recent-merge
    history below.

  $state:
    - mainId / duplicateId / reason : bound form fields.
    - preview                       : the two loaded plans, for confirmation.
    - result                        : the MergeResponse after a merge.
    - recent                        : the merge-history rows (newest first).
    - error / merging               : request + validation status.

  Wire shape (service `src/controllers/plans.rs`): the response is
  `{main_pid, duplicate_pid, main}` — there is no `merge_record` wrapper,
  so the history row is read back from `/api/plans/merges/recent`.
-->
<script lang="ts">
  import { errorReason } from "#lib/error-text.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridCellContext, DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { PlanRepository } from "#lib/api/plans.js";
  import { ApiError } from "#lib/api/client.js";
  import { mergeRefusalKey, validateMerge } from "#lib/components/merge-validation.js";
  import type { MergeRecordRow, MergeResponse, Plan } from "#lib/api/types.js";
  import { t, translate, localeHref, type StringKey } from "#lib/i18n.svelte.js";
  import { formatDateTime } from "#lib/locale-format.js";
  import { askConfirm } from "#lib/confirm.svelte.js";

  const repo = PlanRepository.withFetch();

  let mainId = $state("");
  let duplicateId = $state("");
  let reason = $state("");
  let preview = $state<{ main: Plan | null; duplicate: Plan | null }>({
    main: null,
    duplicate: null,
  });
  const previewed = $derived(!!(preview.main && preview.duplicate));
  let result = $state<MergeResponse | null>(null);
  let recent = $state<MergeRecordRow[]>([]);
  let error = $state<string | null>(null);
  let merging = $state(false);

  // Fetch whichever pids are filled, in parallel, for a side-by-side look
  // before the operator commits to a destructive merge.
  // Counts what was asked for: changing an id makes a preview still on its way stale (AU-179).
  let asked = 0;

  /** The plans shown are for the ids as they were: changing either clears them. */
  function dropPreview() {
    asked += 1;
    preview = { main: null, duplicate: null };
  }

  async function loadPreview() {
    dropPreview();
    const mine = asked;
    error = null;
    try {
      const [main, duplicate] = await Promise.all([
        mainId ? repo.get(mainId) : Promise.resolve(null),
        duplicateId ? repo.get(duplicateId) : Promise.resolve(null),
      ]);
      if (mine !== asked) return;
      preview = { main, duplicate };
    } catch (err) {
      if (mine !== asked) return;
      error = describe(err, "ppm.common.loadFailed");
    }
  }

  // Only the latest of overlapping reads may show (AU-181).
  let loadRecentTurn = 0;
  async function loadRecent() {
    const turn = ++loadRecentTurn;
    try {
      const answer = await repo.recentMerges();
      if (turn !== loadRecentTurn) return;
      recent = answer;
    } catch (err) {
      if (turn !== loadRecentTurn) return;
      error = describe(err, "ppm.common.loadFailed");
    }
  }

  async function doMerge() {
    // Guard first: both pids present and distinct. The check lives in a
    // pure helper so it is unit-testable without mounting this component.
    const main = mainId;
    const duplicate = duplicateId;
    const guard = validateMerge(main, duplicate);
    if (guard) {
      error = translate(guard);
      return;
    }
    // Destructive — the duplicate is soft-deleted. Confirm explicitly.
    const question = translate("merge.confirm", undefined, {
      dup: duplicate,
      main,
    });
    if (!(await askConfirm(question))) return;
    merging = true;
    error = null;
    try {
      result = await repo.merge({
        main_pid: main,
        duplicate_pid: duplicate,
        reason: reason.trim() || null,
      });
      // The history now has one more row; keep the table honest.
      await loadRecent();
    } catch (err) {
      const own = err instanceof ApiError ? mergeRefusalKey(err.status) : null;
      error = own ? translate(own) : describe(err, "ppm.common.actionFailed");
    } finally {
      merging = false;
    }
  }

  // This client's ApiError carries `status` + `message` (no error code), so
  // the status is what makes a failure legible ("404: not found").
  // A connection that failed has neither, so it gets the catalogue's sentence for what was being done.
  function describe(err: unknown, key: StringKey): string {
    if (err instanceof ApiError) return `${err.status}: ${errorReason(err)}`;
    return t(key);
  }

  // One-line summary "Name (kind)" for the preview panel.
  function summary(plan: Plan | null): string {
    if (!plan) return "—";
    return `${plan.name}${plan.kind ? ` (${plan.kind})` : ""}`;
  }

  onMount(loadRecent);

  const mergeColumns: DataGridColumn[] = $derived([
    { id: "created_at", header: t("merge.mergedAt"), rowHeader: true, format: (v) => formatDateTime(String(v)) },
    { id: "main_pid", header: t("merge.main"), cell: mainCell },
    { id: "duplicate_pid", header: t("merge.duplicate"), cell: codeCell },
    { id: "reason", header: t("merge.reason"), format: (v) => (v ? String(v) : "—") },
    { id: "actor", header: t("merge.actor"), format: (v) => (v ? String(v) : "—") },
  ]);
</script>

{#snippet mainCell({ formatted }: DataGridCellContext)}<a href={localeHref(`/plans/${formatted}`)}><code>{formatted}</code></a>{/snippet}

{#snippet codeCell({ formatted }: DataGridCellContext)}<code>{formatted}</code>{/snippet}


<svelte:head><title>{t("p.plans.merge.ppm", { t: t("merge.title") })}</title></svelte:head>

<h1>{t("merge.title")}</h1>

<section class="surface stack">
  <div class="row">
    <label
      >{t("merge.mainId")} <small class="muted">{t("merge.mainIdHint")}</small>
      <input id="merge-main" type="text" bind:value={mainId} oninput={dropPreview} required />
    </label>
    <label
      >{t("merge.dupId")} <small class="muted">{t("merge.dupIdHint")}</small>
      <input id="merge-dup" type="text" bind:value={duplicateId} oninput={dropPreview} required />
    </label>
  </div>
  <label
    >{t("merge.reason")} <small class="muted">{t("merge.reasonHint")}</small>
    <input
      id="merge-reason"
      type="text"
      bind:value={reason}
      placeholder={t("merge.reasonPlaceholder")}
    />
  </label>
  <div class="row">
    <button type="button" class="button" class:primary={!previewed} onclick={loadPreview}>
      {t("merge.loadPreview")}
    </button>
    <button
      type="button"
      class="button"
      class:primary={previewed}
      onclick={doMerge}
      disabled={merging}
    >
      {merging ? t("merge.merging") : t("merge.merge")}
    </button>
  </div>
  {#if error}<p class="banner error" role="alert">{error}</p>{/if}
</section>

{#if preview.main || preview.duplicate}
  <section class="surface stack" style:margin-top="1rem">
    <h2>{t("merge.preview")}</h2>
    <div><strong>{t("merge.main")}</strong> {summary(preview.main)}</div>
    <div>
      <strong>{t("merge.duplicate")}</strong>
      {summary(preview.duplicate)}
    </div>
  </section>
{/if}

{#if result}
  <section class="surface stack" style:margin-top="1rem">
    <h2>{t("merge.completed")}</h2>
    <div><strong>{t("merge.main")}</strong> <code>{result.main_pid}</code></div>
    <div>
      <strong>{t("merge.duplicate")}</strong>
      <code>{result.duplicate_pid}</code>
    </div>
    <!-- SPA navigation to the surviving plan's detail page. -->
    <a
      class="button"
      href={localeHref(`/plans/${result.main_pid}`)}
      onclick={() => result && goto(localeHref(`/plans/${result.main_pid}`))}
    >
      {t("merge.viewMain")}
    </a>
  </section>
{/if}

<section style:margin-top="1.5rem">
  <h2>{t("merge.recent")}</h2>
  <DataTable label={t("merge.mergedAt")} columns={mergeColumns} rows={recent} rowId={(r) => String(r.id)} emptyText={t("merge.recentEmpty")} testid="recent-merges" />
</section>

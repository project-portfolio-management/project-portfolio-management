<!--
  Plan detail route (`/plans/[pid]`).

  Loads one plan, renders its fields, and offers edit / delete /
  check-duplicates (kind does not gate matching). A programme also offers its
  people impact from the workforce service, asked on request (FB-4).
-->
<script lang="ts">
  import { askConfirm } from "#lib/confirm.svelte.js";
  import { ApiError } from "#lib/api/client.js";
  import { errorText } from "#lib/error-text.js";
  import { isAbsent } from "#lib/absent.js";
  import { display } from "#lib/preferences.svelte.js";
  import { effectiveSimple, splitPlanLinks } from "#lib/preferences.js";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { PlanRepository } from "#lib/api/plans.js";
  import type { ScoredRef, Plan } from "#lib/api/types.js";
  import { t, localeHref } from "#lib/i18n.svelte.js";
  import { enumLabel } from "#lib/enum-labels.js";
  import { formatDecimal } from "#lib/locale-format.js";
  import { PpmClient } from "#lib/api/ppm.js";
  import { visiblePlanLinks } from "#lib/modules.js";
  import PeopleImpact from "#lib/components/PeopleImpact.svelte";

  // Reactive: following a link to another plan (a duplicate below) reuses this page, so the
  // record must follow the URL, not the plan the page first opened on (CQ-18).
  const pid = $derived(page.params.pid ?? "");
  const repo = PlanRepository.withFetch();

  let record = $state<Plan | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let duplicates = $state<ScoredRef[] | null>(null);
  let checking = $state(false);
  // RM-7: the modules this plan exposes; null = unknown ⇒ show every link.
  let modules = $state<string[] | null>(null);
  let modulesFailed = $state(false);
  const links = $derived(visiblePlanLinks(modules));
  // Simple view keeps governance, board and schedule in front and the rest behind
  // "More tools" — prominence, not capability: the same links, one step away.
  const simple = $derived(effectiveSimple(display.prefs, page.data?.view));
  const split = $derived(splitPlanLinks(links, simple));
  const front = $derived(split.front);
  const more = $derived(split.more);
  const LINK_LABELS: Record<string, string> = {
    get flow() { return t("p.plans.pid.flow.flow"); },
    get "critical-path"() { return t("p.plans.pid.what_if.critical_path"); },
    get "earned-value"() { return t("p.plans.pid.earned_value.earned_value"); },
    raci: "RACI",
    get calendar() { return t("c.CpmTable.calendar"); },
    get "schedule-health"() { return t("p.plans.pid.schedule_health.schedule_health"); },
    get leveling() { return t("p.plans.pid.leveling"); },
    get "critical-chain"() { return t("p.critical_chain.link_chain"); },
    get buffers() { return t("p.critical_chain.link_buffers"); },
    get "deployment-moves"() { return t("p.moves.link"); },
    get cutover() { return t("p.cutover.link"); },
    get "schedule-risk"() { return t("p.plans.pid.schedule_risk.schedule_risk"); },
    get "cost-risk"() { return t("p.plans.pid.joint_risk.cost_risk"); },
    get "joint-risk"() { return t("p.plans.pid.cost_and_schedule_risk"); },
    get work() { return t("p.plans.pid.work.work_and_assignments"); },
    get "what-if"() { return t("p.plans.pid.what_if.what_if"); },
    get onboarding() { return t("p.plans.pid.onboarding.onboarding_and_offboarding"); },
    get handover() { return t("p.plans.pid.handover.handover"); },
    get wbs() { return t("p.plans.pid.wbs.work_breakdown"); },
    get tolerances() { return t("p.tolerances.plan_link"); },
    get escalations() { return t("p.escalations.plan_link"); },
    get issues() { return t("p.issues.plan_issues_link"); },
    get "change-requests"() { return t("p.change_requests.change_requests"); },
    get "ways-of-working"() { return t("p.frameworks.wow"); },
    get "governance-framework"() { return t("p.frameworks.gov"); },
    get links() { return t("p.links.links"); },
    get import() { return t("p.plans.pid.import.import"); },
    get export() { return t("p.plan_export.title"); },
    get confidence() { return t("p.confidence.title"); },
    get programme() { return t("p.programme.title"); },
    get status() { return t("p.status.link"); },
    get meetings() { return t("p.meetings.link"); },
    get lessons() { return t("p.lessons.link"); },
    get template() { return t("p.template_sync.link"); },
    get components() { return t("p.components.link"); },
    get goals() { return t("p.goals.link"); },
    get fields() { return t("p.custom_fields.link"); },
    get access() { return t("p.plan_access.link"); },
    get roadmap() { return t("p.product_roadmap.title"); },
    get family() { return t("p.roadmap_family.link"); },
    get benefits() { return t("p.benefits.title"); },
    get costs() { return t("p.plans.pid.work.costs"); },
  };
  const linkLabel = (k: string): string =>
    k === "governance" ? t("ppm.common.governance")
    : k === "board" ? t("ppm.common.board")
    : k === "schedule" ? t("ppm.common.schedule")
    : (LINK_LABELS[k] ?? k);

  let latest = 0;
  async function load(id: string) {
    const mine = ++latest;
    record = null;
    loading = true;
    error = null;
    duplicates = null;
    modules = null;
    modulesFailed = false;
    try {
      const found = await repo.get(id);
      if (mine !== latest) return;
      record = found;
      // Best effort: a failure leaves `modules` null and every link shown, and says so.
      PpmClient.withFetch()
        .planModules(id)
        .then((m) => {
          if (mine === latest) modules = m.modules;
        })
        .catch((err: unknown) => {
          if (mine === latest) modulesFailed = !isAbsent(err);
        });
    } catch (err) {
      if (mine === latest) error = errorText(err, "detail.notFound");
    } finally {
      if (mine === latest) loading = false;
    }
  }
  $effect(() => {
    void load(pid);
  });

  let deleteError = $state<string | null>(null);
  async function handleDelete() {
    deleteError = null;
    // The plan the question names, whatever is on the screen when it is answered.
    const id = pid;
    if (!record || !(await askConfirm(t("p.task.delete_plan_ask", { name: record.name })))) return;
    try {
      await repo.remove(id);
    } catch (err) {
      // The service refuses a plan that holds the work of others (AU-115); its own text names them in English only.
      deleteError =
        err instanceof ApiError && err.status === 409
          ? t("p.task.delete_plan_linked")
          : errorText(err, "p.task.delete_plan_failed");
      return;
    }
    await goto(localeHref(`/plans`));
  }

  // Only the latest of overlapping reads may show (AU-181).
  let handleCheckDuplicatesTurn = 0;
  async function handleCheckDuplicates() {
    if (!record) return;
    checking = true;
    const mine = ++handleCheckDuplicatesTurn;
    try {
      const hits = await repo.checkDuplicates(record);
      if (mine !== handleCheckDuplicatesTurn) return;
      duplicates = hits.filter((h: ScoredRef) => h.pid !== pid);
    } catch (err) {
      if (mine !== handleCheckDuplicatesTurn) return;
      error = errorText(err, "detail.checkFailed");
    } finally {
      if (mine === handleCheckDuplicatesTurn) checking = false;
    }
  }
</script>

<svelte:head><title>{t("p.plans.pid.page_title", { name: record?.name ?? t("p.plans.pid.plan_fallback") })}</title></svelte:head>

{#if loading}
  <p>{t("detail.loading")}</p>
{:else if error}
  <p class="banner" role="alert">{error}</p>
{:else if record}
  <h1>{record.name}</h1>
  {#if modulesFailed}<p class="banner" role="note" data-testid="modules-failed">{t("p.plans.pid.modules_failed")}</p>{/if}
  <p class="small tools">
    {#each front as k (k)}
      <a class="button small" href={localeHref(`/plans/${pid}/${k}`)}>{linkLabel(k)}</a>
    {/each}
    {#if more.length > 0}
      <details class="more-tools">
        <summary>{t("p.plans.pid.more_tools")}</summary>
        <span class="tools">
          {#each more as k (k)}
            <a class="button small" href={localeHref(`/plans/${pid}/${k}`)}>{linkLabel(k)}</a>
          {/each}
        </span>
      </details>
    {/if}
  </p>
  <div class="surface stack">
    {#if record.kind}<div><strong>{t("detail.caseType")}</strong> {enumLabel("kind", record.kind)}</div>{/if}
    {#if record.status}
      <div>
        <strong>{t("detail.status")}</strong>
        {typeof record.status === "string"
          ? enumLabel("plan_status", record.status)
          : record.status.Custom}
      </div>
    {/if}
    {#if record.code}<div><strong>{t("detail.caseNumber")}</strong> <code>{record.code}</code></div>{/if}
    {#if record.owner_org_name}<div><strong>{t("detail.agency")}</strong> {record.owner_org_name}</div>{/if}
    {#if record.parent_ref}<div><strong>{t("detail.opened")}</strong> <code>{record.parent_ref}</code></div>{/if}
    {#if record.keywords && record.keywords.length > 0}
      <div><strong>{t("detail.keywords")}</strong> {record.keywords.join(", ")}</div>
    {/if}
    {#if record.tags && record.tags.length > 0}
      <div><strong>{t("detail.subjects")}</strong> {record.tags.join(", ")}</div>
    {/if}
    {#if record.identifiers && record.identifiers.length > 0}
      <div>
        <strong>{t("detail.identifiers")}</strong>
        <ul>
          {#each record.identifiers as id, i (i)}
            <li>
              {typeof id.scheme === "string" ? enumLabel("id_scheme", id.scheme) : t("p.plans.pid.custom_scheme", { name: id.scheme.Custom })}:
              <code>{id.value}</code>
            </li>
          {/each}
        </ul>
      </div>
    {/if}
    <div><strong>{t("detail.id")}</strong> <code>{pid}</code></div>
  </div>

  <div class="row" style:margin-top="1rem">
    <a class="button" href={localeHref(`/plans/${pid}/edit`)}>{t("detail.edit")}</a>
    <!-- Always shown: the tools page belongs to no module, so turning every tool off cannot hide the way back. -->
    <a class="button" href={localeHref(`/plans/${pid}/modules`)}>{t("p.plan_modules.title")}</a>
    <!-- Canvases belong to no module (the service gates them by the plan's readability only), so this is always shown. -->
    <a class="button" href={localeHref(`/plans/${pid}/canvases`)}>{t("p.canvas.plan_title")}</a>
    <a class="button" href={localeHref(`/plans/${pid}/save-as-template`)}>{t("p.plan_templates.save_title")}</a>
    <button class="button" onclick={handleCheckDuplicates} disabled={checking}>
      {checking ? t("detail.checking") : t("detail.checkDuplicates")}
    </button>
    <button onclick={handleDelete}>{t("detail.delete")}</button>
  </div>
  {#if deleteError}<p class="banner" role="alert">{deleteError}</p>{/if}

  {#if record.kind === "Program"}
    <p><a href={localeHref(`/capacity-commitments?plan=${encodeURIComponent(pid)}`)}>{t("p.commitments.from_plan")}</a></p>
    {#key pid}<PeopleImpact {pid} />{/key}
  {/if}

  {#if duplicates}
    <h2>{t("detail.potentialDuplicates")}</h2>
    {#if duplicates.length === 0}
      <p>{t("detail.noneAboveThreshold")}</p>
    {:else}
      <ul class="stack">
        {#each duplicates as dup (dup.pid)}
          <li class="surface row">
            <a href={localeHref(`/plans/${dup.pid}`)}>{dup.name}</a>
            <span>{formatDecimal(dup.score, 3)} · {enumLabel("band", dup.confidence.toLowerCase())}</span>
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
{/if}

<style>
  /* The tool links are a wrapping row of boxes. As plain inline links, a long label broken across two lines made one
     box whose right padding could stick out past the phone viewport (a rare 28px horizontal scroll). */
  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
    align-items: center;
  }
  .tools > details {
    flex: 1 1 100%;
  }
  .tools :global(a.button) {
    max-width: 100%;
  }
  .more-tools .tools {
    margin-block-start: 0.4rem;
  }
</style>

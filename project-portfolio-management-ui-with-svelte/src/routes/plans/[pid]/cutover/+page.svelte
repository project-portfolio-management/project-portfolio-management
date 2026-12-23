<!--
  Cutover go/no-go (`/plans/[pid]/cutover`, EX-6): stop criteria published and frozen before the decision,
  evidence against each, co-signatures by role, and the decision. A no-go or a delay for safety is a decision,
  not slippage. A draft's criteria can be changed until it is published (NC-1 slice 11); the rules are said first.
-->
<script lang="ts">
  import { rowOf } from "#lib/row-of.js";
  import { errorText } from "#lib/error-text.js";
  import { t, tDynamic } from "#lib/i18n.svelte.js";
  import { formatDate, formatDateTime } from "#lib/locale-format.js";
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { PpmClient, type CutoverDecision } from "#lib/api/ppm.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridCellContext, DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import type { Snippet } from "svelte";
  import { ApiError } from "#lib/api/client.js";
  import { criteriaProblem, parseCriteria, sameCriteria, signatureRows, type SignatureRow } from "#lib/cutover-view.js";
  import { rebased } from "#lib/rebase.js";
  import { Openings } from "#lib/openings.js";

  const ppm = PpmClient.withFetch();
  const pid = $derived(page.params.pid ?? "");
  let decisions = $state<CutoverDecision[] | null>(null);
  let error = $state<string | null>(null);
  let busy = $state(false);
  let title = $state("");
  let criteriaText = $state("");
  let evidence = $state<Record<string, string>>({});
  let role = $state<Record<string, string>>({});
  let outcome = $state<Record<string, string>>({});
  let reason = $state<Record<string, string>>({});
  let draftProblem = $state<string | null>(null);
  // Editing a draft's criteria: the text per decision, and what was last said about it.
  let editing = $state<Record<string, string>>({});
  /** One per decision, as the lists of several can be open at once. */
  const openings: Record<string, Openings<{ text: string }>> = {};
  function startEdit(d: CutoverDecision) {
    const text = d.criteria.map((c) => c.criterion).join("\n");
    editing[d.pid] = text;
    (openings[d.pid] ??= new Openings()).open(d.pid, { text });
    editNotice[d.pid] = "";
  }
  let editProblem = $state<Record<string, string>>({});
  let editNotice = $state<Record<string, string>>({});

  const problemText = (p: NonNullable<ReturnType<typeof criteriaProblem>>) =>
    p.key === "p.cutover.problem_length" ? t(p.key, { line: p.line }) : t(p.key);

  async function saveCriteria(d: CutoverDecision) {
    editProblem[d.pid] = "";
    editNotice[d.pid] = "";
    const text = () => editing[d.pid] ?? "";
    const next = parseCriteria(text());
    const problem = criteriaProblem(next);
    if (problem) {
      editProblem[d.pid] = problemText(problem);
      return;
    }
    if (sameCriteria(d.criteria.map((c) => c.criterion), next)) {
      editNotice[d.pid] = t("p.cutover.criteria_unchanged");
      return;
    }
    const opening = openings[d.pid]?.sent({ text: text() });
    busy = true;
    try {
      await ppm.replaceCutoverCriteria(pid, d.pid, next);
      await load();
      editNotice[d.pid] = t("p.cutover.criteria_saved");
      // More was typed meanwhile: the form stays, on the list as it is stored now.
      if (opening?.done({ text: text() })) delete editing[d.pid];
    } catch (err) {
      editProblem[d.pid] =
        err instanceof ApiError && err.status === 409 ? t("p.cutover.criteria_frozen") : errorText(err, "p.cutover.could_not_save");
    } finally {
      busy = false;
    }
  }

  // Only the latest of overlapping reads may show (AU-181).
  let loadTurn = 0;
  async function load() {
    const mine = ++loadTurn;
    try {
      const answer = await ppm.cutoverDecisions(pid);
      if (mine !== loadTurn) return;
      decisions = answer.decisions;
      error = null;
    } catch (err) {
      if (mine !== loadTurn) return;
      error = errorText(err, "p.cutover.could_not_load");
    }
  }
  onMount(() => void load());

  async function run(job: () => Promise<unknown>) {
    busy = true;
    try {
      await job();
      await load();
    } catch (err) {
      error = errorText(err, "p.cutover.could_not_save");
    } finally {
      busy = false;
    }
  }
  const draft = async () => {
    draftProblem = null;
    const criteria = parseCriteria(criteriaText);
    const problem = criteriaProblem(criteria);
    if (problem) {
      draftProblem = problemText(problem);
      return;
    }
    const sent = { title, criteriaText };
    await run(() => ppm.createCutoverDecision(pid, title.trim(), criteria));
    if (!error) { title = rebased(sent.title, title, ""); criteriaText = rebased(sent.criteriaText, criteriaText, ""); }
  };
  const status = (s: string) => tDynamic(`p.cutover.status_${s}`);
  const outcomeWord = (o: string) => tDynamic(`p.cutover.outcome_${o}`);
  type Criterion = CutoverDecision["criteria"][number];
  /** Columns for one decision's criteria: an open decision adds the column that marks them. */
  function criteriaColumns(d: CutoverDecision, mark: Snippet<[DataGridCellContext]>): DataGridColumn[] {
    const cols: DataGridColumn[] = [
      { id: "n", header: t("p.cutover.col_n"), align: "end" },
      { id: "criterion", header: t("p.cutover.col_criterion"), rowHeader: true },
      { id: "met", header: t("p.cutover.col_met"), format: (v) => (v ? t("p.cutover.met") : t("p.cutover.not_met")), cell: metCell, cellClass: (c) => (c.value ? "cell-green" : "cell-red") },
      { id: "evidence", header: t("p.cutover.col_evidence"), format: (v) => (v ? String(v) : "") },
    ];
    if (d.status === "open") cols.push({ id: "mark", header: t("p.cutover.col_mark"), sortable: false, accessor: () => "", cell: mark });
    return cols;
  }
  /** Every co-signature with its time, evidence digest and whether it is still for the evidence (OA-2). */
  const signatureColumns: DataGridColumn[] = [
    { id: "role", header: t("p.cutover.col_role"), rowHeader: true },
    { id: "signed_at", header: t("p.cutover.col_signed_at"), format: (v) => formatDateTime(v as string | null) },
    { id: "digest", header: t("p.cutover.col_digest"), format: (v) => (v ? String(v) : t("p.cutover.sig_no_digest")) },
    { id: "state", header: t("p.cutover.col_state"), cell: stateCell, cellClass: (c) => (c.value === "current" ? "cell-green" : c.value === "stale" ? "cell-amber" : "") },
  ];
  const list = (xs: string[]) => (xs.length ? xs.join(", ") : t("p.cutover.cosign_none"));
</script>

{#snippet stateCell({ row }: DataGridCellContext)}
  {@const s = rowOf<SignatureRow>(row)}
  {#if s.state === "current"}<span aria-hidden="true">●</span> {t("p.cutover.sig_current")}{:else if s.state === "stale"}<span aria-hidden="true">▲</span> {t("p.cutover.sig_stale")}{:else}<span aria-hidden="true">–</span> {t("p.cutover.sig_no_digest")}{/if}
{/snippet}
{#snippet metCell({ value, formatted }: DataGridCellContext)}<span aria-hidden="true">{value ? "●" : "✖"}</span> {formatted}{/snippet}


<svelte:head><title>{t("p.cutover.title")}</title></svelte:head>

<h1>{t("p.cutover.h1")}</h1>
<p class="lede">{t("p.cutover.lede")}</p>
{#if error}<p class="banner error" role="alert">{error}</p>{/if}
{#if !decisions && !error}<p class="muted">{t("p.cutover.loading")}</p>{/if}

{#if decisions}
  <section aria-labelledby="co-new">
    <h2 id="co-new">{t("p.cutover.new_h2")}</h2>
    {#if draftProblem}<p class="banner error" role="alert">{draftProblem}</p>{/if}
    <form onsubmit={(e) => { e.preventDefault(); if (title.trim() && criteriaText.trim()) void draft(); }}>
      <label>{t("p.cutover.new_title")} <input bind:value={title} required maxlength="200" /></label>
      <label>{t("p.cutover.new_criteria")} <textarea bind:value={criteriaText} rows="4" required></textarea></label>
      <button class="button" type="submit" disabled={busy || !title.trim() || !criteriaText.trim()}>{t("p.cutover.draft")}</button>
    </form>
    <p class="small muted">{t("p.cutover.criteria_rules")}</p>
  </section>

  {#if decisions.length === 0}
    <p>{t("p.cutover.none")}</p>
  {/if}

  {#each decisions as d (d.pid)}
{#snippet markCell({ row }: DataGridCellContext)}
  {@const c = rowOf<Criterion>(row)}
  <label>{t("p.cutover.evidence")} <input bind:value={evidence[`${d.pid}-${c.n}`]} maxlength="500" /></label>
  <button class="button" type="button" disabled={busy} aria-label={t("p.cutover.mark_met", { name: `${c.n}` })} onclick={() => void run(() => ppm.markCutoverCriterion(pid, d.pid, c.n, true, (evidence[`${d.pid}-${c.n}`] ?? "").trim()))}>{t("p.cutover.mark_met_short")}</button>
  <button class="button" type="button" disabled={busy} aria-label={t("p.cutover.mark_unmet", { name: `${c.n}` })} onclick={() => void run(() => ppm.markCutoverCriterion(pid, d.pid, c.n, false, (evidence[`${d.pid}-${c.n}`] ?? "").trim()))}>{t("p.cutover.mark_unmet_short")}</button>
{/snippet}
  {@const cols = criteriaColumns(d, markCell)}
    <section class="decision" aria-labelledby={`co-${d.pid}`}>
      <h2 id={`co-${d.pid}`}>{d.title} <small>({t("p.cutover.version", { n: d.version })}, {status(d.status)})</small></h2>
      {#if d.outcome && d.decided_on}
        <p class="banner" role="note">{t("p.cutover.decided_line", { on: formatDate(d.decided_on), outcome: outcomeWord(d.outcome), why: d.decision_reason ?? "" })}</p>
      {/if}

      <h3>{t("p.cutover.criteria_h3")}</h3>
      <DataTable label={`${d.title}: ${t("p.cutover.criteria_h3")}`} columns={cols} rows={d.criteria} rowId={(r) => `${d.pid}-${r.n}`} />
      {#if d.status === "draft"}
        {#if editProblem[d.pid]}<p class="banner error" role="alert">{editProblem[d.pid]}</p>{/if}
        <p class="small" role="status">{editNotice[d.pid] ?? ""}</p>
        {#if editing[d.pid] === undefined}
          <button class="button" type="button" disabled={busy} onclick={() => startEdit(d)}>{t("p.cutover.edit_criteria")}</button>
        {:else}
          <form novalidate onsubmit={(e) => { e.preventDefault(); void saveCriteria(d); }}>
            <label>{t("p.cutover.edit_criteria_label")} <textarea bind:value={editing[d.pid]} rows="5"></textarea></label>
            <button class="button" type="submit" disabled={busy}>{t("p.cutover.save_criteria")}</button>
            <button class="button" type="button" disabled={busy} onclick={() => { delete editing[d.pid]; editProblem[d.pid] = ""; }}>{t("p.cutover.cancel_edit")}</button>
          </form>
          <p class="small muted">{t("p.cutover.criteria_rules")}</p>
        {/if}
      {/if}

      <h3>{t("p.cutover.cosign_h3")}</h3>
      <p>{t("p.cutover.cosign_signed", { roles: list(d.cosignatures.signed.filter((s) => s.current === true).map((s) => s.role)) })} {t("p.cutover.cosign_missing", { roles: list(d.cosignatures.missing) })}</p>
      {#if d.cosignatures.signed.length > 0}
        <DataTable label={`${d.title}: ${t("p.cutover.sig_caption")}`} columns={signatureColumns} rows={signatureRows(d.cosignatures.signed)} rowId={(r) => `${d.pid}-sig-${r.id}`} />
      {/if}
      {#if d.cosignatures.signed.some((s) => s.current === false && d.cosignatures.missing.includes(s.role))}
        <p>{t("p.cutover.cosign_stale", { roles: list(d.cosignatures.missing.filter((r) => d.cosignatures.signed.some((s) => s.role === r))) })}</p>
      {/if}
      {#if d.status === "open"}
        <form onsubmit={(e) => { e.preventDefault(); const r = (role[d.pid] ?? "").trim(); if (r) void run(() => ppm.cosignCutover(pid, d.pid, r)); }}>
          <label>{t("p.cutover.cosign_role")} <input bind:value={role[d.pid]} maxlength="100" /></label>
          <button class="button" type="submit" disabled={busy}>{t("p.cutover.cosign")}</button>
        </form>
      {/if}

      {#if d.go_would_be_refused_because.length > 0}
        <h3>{t("p.cutover.refused_h3")}</h3>
        <ul>{#each d.go_would_be_refused_because as why (why)}<li>{why}</li>{/each}</ul>
      {/if}

      <div class="steps">
        {#if d.status === "draft"}
          <button class="button" type="button" disabled={busy} onclick={() => void run(() => ppm.cutoverStep(pid, d.pid, "publish"))}>{t("p.cutover.publish")}</button>
        {:else if d.status === "published"}
          <button class="button" type="button" disabled={busy} onclick={() => void run(() => ppm.cutoverStep(pid, d.pid, "open"))}>{t("p.cutover.open")}</button>
        {/if}
        {#if d.status === "published" || d.status === "open" || d.status === "decided"}
          <button class="button" type="button" disabled={busy} onclick={() => void run(() => ppm.cutoverStep(pid, d.pid, "new-version"))}>{t("p.cutover.new_version")}</button>
        {/if}
      </div>

      {#if d.status === "open"}
        <h3>{t("p.cutover.decide_h3")}</h3>
        <form onsubmit={(e) => { e.preventDefault(); const o = outcome[d.pid] ?? "go"; void run(() => ppm.decideCutover(pid, d.pid, o, (reason[d.pid] ?? "").trim())); }}>
          <label>{t("p.cutover.outcome")}
            <select bind:value={outcome[d.pid]}>{#each ["go", "no_go", "delay_for_safety"] as o (o)}<option value={o}>{outcomeWord(o)}</option>{/each}</select>
          </label>
          <label>{t("p.cutover.reason")} <input bind:value={reason[d.pid]} required maxlength="1000" /></label>
          <button class="button" type="submit" disabled={busy}>{t("p.cutover.decide")}</button>
        </form>
      {/if}
    </section>
  {/each}
{/if}

<style>
  form { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: end; margin-block: 0.5rem; }
  textarea { min-inline-size: 20rem; }
  .decision { border-block-start: 1px solid #ccc; margin-block-start: 1.5rem; padding-block-start: 0.5rem; }
  .steps { display: flex; gap: 0.5rem; flex-wrap: wrap; margin-block: 0.75rem; }
</style>

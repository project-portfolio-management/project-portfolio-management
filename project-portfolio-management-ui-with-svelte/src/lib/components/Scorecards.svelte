<!--
  Scorecards (`/deescalation`, EX-10, NC-1 slice 11): a scorecard is a named set of KPIs read by finished quarter. List
  them; add one, perhaps as the one the de-escalation tracker reads (at most one is); choose one and see its KPIs by
  quarter (met, not met, or nothing recorded, as a word and a symbol); choose its KPIs from the KPI list (at most 60;
  nothing is sent for no change); and add measures from the starter template, which has no targets: the reader sets each
  target and red line, the direction rule said first. A refusal is the catalogue's sentence, one for each of the two
  409s on a new scorecard (by code). A KPI made from the template is named from the catalogue by its `template_key`
  (NC-1 slice 12 part a).
-->
<script lang="ts">
  import { onMount } from "svelte";
  import type { DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import DataTable from "#lib/components/DataTable.svelte";
  import KpiQuarterTable from "#lib/components/KpiQuarterTable.svelte";
  import { errorText } from "#lib/error-text.js";
  import { t, tDynamic, tn } from "#lib/i18n.svelte.js";
  import { PpmClient, type ScorecardRow, type ScorecardView, type TemplateMeasure } from "#lib/api/ppm.js";
  import { rebased, rebasedChoices, rebasedForms } from "#lib/rebase.js";
  import { Openings } from "#lib/openings.js";
  import {
    SCORECARD_KPIS_MAX,
    SCORECARD_NAME_MAX,
    SCORECARD_NAME_MIN,
    STATE_MARK,
    TEMPLATE_KEYS,
    deescalationRefusalKey,
    kpiName,
    kpisBody,
    quarterName,
    quarterReasons,
    scorecardProblem,
    templateBody,
    type TemplatePick,
  } from "#lib/deescalation-view.js";

  let { onChanged }: { onChanged: () => Promise<void> } = $props();

  const ppm = PpmClient.withFetch();
  let busy = $state(false);
  let scorecards = $state<ScorecardRow[] | null>(null);
  let loadError = $state<string | null>(null);

  let name = $state("");
  let forTracker = $state(false);
  let createError = $state<string | null>(null);
  let createNotice = $state("");

  let chosen = $state("");
  let view = $state<ScorecardView | null>(null);
  let viewError = $state<string | null>(null);
  let allKpis = $state<Array<{ pid: string; name: string }> | null>(null);
  let members = $state<string[]>([]);
  /** What the KPI boxes were last filled with. */
  let filled: string[] = [];
  const openings = new Openings<{ members: string[] }>();
  let kpisError = $state<string | null>(null);
  let kpisNotice = $state("");

  let measures = $state<TemplateMeasure[] | null>(null);
  let picks = $state<Record<string, TemplatePick>>({});
  let templateError = $state<string | null>(null);
  let templateNotice = $state("");

  const qn = (q: string) => quarterName(q, t);
  const measureName = (key: string) =>
    (TEMPLATE_KEYS as readonly string[]).includes(key) ? tDynamic(`p.deescalation.measure_${key}`) : key;
  // A KPI made from the template is named from the catalogue by its key; any other keeps its stored name.
  const nameOf = (k: { name: string; template_key?: string | null }) => kpiName(k, measureName);
  const unitWord = (unit: string) =>
    unit === "percent" ? t("p.deescalation.unit_percent") : unit === "count" ? t("p.deescalation.unit_count") : unit;

  // Only the latest of overlapping reads may show (AU-181).
  let loadTurn = 0;
  async function load() {
    const mine = ++loadTurn;
    try {
      const answer = await ppm.scorecards();
      if (mine !== loadTurn) return;
      scorecards = answer.scorecards;
      loadError = null;
    } catch (err) {
      if (mine !== loadTurn) return;
      loadError = errorText(err, "p.deescalation.could_not_load_scorecards");
    }
  }
  onMount(() => void load());

  // The KPI checkboxes are filled from the scorecard and the KPI list, and the template's inputs from the template;
  // each stays disabled until its answer has come, so a late answer cannot overwrite the reader's choice.
  const membersReady = $derived(view !== null && allKpis !== null && view.scorecard.pid === chosen);

  let loadViewTurn = 0;
  async function loadView(pid: string) {
    const mine = ++loadViewTurn;
    try {
      const v = await ppm.scorecard(pid);
      if (mine !== loadViewTurn) return;
      if (pid !== chosen) return;
      view = v;
      const now = v.kpis.map((k) => k.kpi_pid);
      members = rebasedChoices(filled, members, now);
      filled = now;
      viewError = null;
    } catch (err) {
      if (mine !== loadViewTurn) return;
      viewError = errorText(err, "p.deescalation.could_not_load_scorecard");
    }
  }
  let loadKpisTurn = 0;
  async function loadKpis() {
    const mine = ++loadKpisTurn;
    try {
      const answer = await ppm.kpis();
      if (mine !== loadKpisTurn) return;
      allKpis = answer.kpis.map((k) => ({ pid: k.kpi.pid, name: nameOf(k.kpi) }));
    } catch (err) {
      if (mine !== loadKpisTurn) return;
      viewError = errorText(err, "p.deescalation.could_not_load_scorecard");
    }
  }
  let loadTemplateTurn = 0;
  async function loadTemplate() {
    if (measures) return;
    const mine = ++loadTemplateTurn;
    try {
      const m = (await ppm.scorecardTemplate()).measures;
      if (mine !== loadTemplateTurn) return;
      picks = Object.fromEntries(m.map((x) => [x.key, { key: x.key, chosen: false, target: "", red: "" }]));
      measures = m;
    } catch (err) {
      if (mine !== loadTemplateTurn) return;
      templateError = errorText(err, "p.deescalation.could_not_load_template");
    }
  }

  function choose() {
    view = null;
    members = filled = [];
    openings.open(chosen || null, { members });
    viewError = null;
    kpisError = null;
    kpisNotice = "";
    templateError = null;
    templateNotice = "";
    if (!chosen) return;
    void loadView(chosen);
    void loadKpis();
    void loadTemplate();
  }

  /** Every KPI that can be put on the card: the KPI list, and any on the card it does not hold. */
  const kpiOptions = $derived.by(() => {
    const out = [...(allKpis ?? [])];
    for (const k of view?.kpis ?? []) if (!out.some((x) => x.pid === k.kpi_pid)) out.push({ pid: k.kpi_pid, name: nameOf(k) });
    return out;
  });

  async function create(e: SubmitEvent) {
    e.preventDefault();
    createError = null;
    createNotice = "";
    const problem = scorecardProblem(name, forTracker, scorecards ?? []);
    if (problem) {
      createError = t(problem, {
        min: SCORECARD_NAME_MIN,
        max: SCORECARD_NAME_MAX,
        name: (scorecards ?? []).find((s) => s.for_deescalation)?.name ?? "",
      });
      return;
    }
    const sent = { name, forTracker };
    busy = true;
    try {
      const made = sent.name.trim();
      await ppm.createScorecard(sent.forTracker ? { name: made, for_deescalation: true } : { name: made });
      createNotice = t("p.deescalation.scorecard_added", { name: made });
      name = rebased(sent.name, name, "");
      forTracker = rebased(sent.forTracker, forTracker, false);
      await load();
      await onChanged();
    } catch (err) {
      const k = deescalationRefusalKey("create", err);
      createError = k ? t(k, { min: SCORECARD_NAME_MIN, max: SCORECARD_NAME_MAX }) : errorText(err, "p.deescalation.could_not_save");
    } finally {
      busy = false;
    }
  }

  async function saveKpis(e: SubmitEvent) {
    e.preventDefault();
    if (!view) return;
    kpisError = null;
    kpisNotice = "";
    const r = kpisBody(
      view.kpis.map((k) => k.kpi_pid),
      members,
    );
    if (r === null) {
      kpisNotice = t("p.deescalation.unchanged");
      return;
    }
    if ("problem" in r) {
      kpisError = t(r.problem, { max: SCORECARD_KPIS_MAX });
      return;
    }
    const about = view.scorecard.pid;
    const sent = [...members];
    const opening = openings.sent({ members });
    busy = true;
    try {
      await ppm.setScorecardKpis(about, r.body.kpi_pids);
      // Chosen again meanwhile, the boxes were filled with what was stored before: `filled` says so already.
      if (opening.still) filled = sent;
      kpisNotice = tn("p.deescalation.kpis_saved", r.body.kpi_pids.length, { n: r.body.kpi_pids.length });
      await loadView(about);
      await onChanged();
    } catch (err) {
      const k = deescalationRefusalKey("kpis", err);
      kpisError = k ? t(k) : errorText(err, "p.deescalation.could_not_save");
    } finally {
      busy = false;
    }
  }

  async function addMeasures(e: SubmitEvent) {
    e.preventDefault();
    if (!view || !measures) return;
    templateError = null;
    templateNotice = "";
    const r = templateBody(Object.values(picks), measures);
    if ("problem" in r) {
      templateError = t(r.problem, { measure: r.key ? measureName(r.key) : "" });
      return;
    }
    const about = view.scorecard.pid;
    const sent = $state.snapshot(picks);
    busy = true;
    try {
      await ppm.scorecardFromTemplate(about, r.body.measures);
      templateNotice = tn("p.deescalation.measures_added", r.body.measures.length, { n: r.body.measures.length });
      const empty: Record<string, TemplatePick> = Object.fromEntries(Object.entries(sent).map(([key, p]) => [key, { ...p, chosen: false, target: "", red: "" }]));
      picks = rebasedForms<TemplatePick>(sent, $state.snapshot(picks), empty);
      await Promise.all([loadView(about), loadKpis()]);
      await onChanged();
    } catch (err) {
      const k = deescalationRefusalKey("template", err);
      templateError = k ? t(k) : errorText(err, "p.deescalation.could_not_save");
    } finally {
      busy = false;
    }
  }

  const listColumns: DataGridColumn[] = $derived([
    { id: "name", header: t("p.deescalation.col_scorecard"), rowHeader: true },
    {
      id: "for_deescalation",
      header: t("p.deescalation.col_tracker"),
      format: (v) => (v ? t("p.deescalation.is_tracker") : t("p.deescalation.not_tracker")),
    },
  ]);

  function standing(quarter: string, state: "met" | "not_met" | "missing"): string {
    if (!view) return "";
    const r = quarterReasons(quarter, view.kpis, [], nameOf);
    const parts: string[] = [];
    if (r.nothing) parts.push(t("p.deescalation.reason_no_kpis"));
    if (r.notMet.length > 0) parts.push(t("p.deescalation.reason_not_met", { list: r.notMet.join("; ") }));
    if (r.missing.length > 0) parts.push(t("p.deescalation.reason_missing", { list: r.missing.join("; ") }));
    return t("p.deescalation.quarter_standing", {
      quarter: qn(quarter),
      state: t(STATE_MARK[state].key),
      reasons: parts.join(" "),
    }).trim();
  }
</script>

<section aria-labelledby="scorecards-h">
  <h2 id="scorecards-h">{t("p.deescalation.scorecards_heading")}</h2>
  <p class="small muted">{t("p.deescalation.scorecards_says")}</p>
  {#if loadError}<p class="banner error" role="alert">{loadError}</p>{/if}
  {#if scorecards}
    {#if scorecards.length === 0}
      <p class="muted">{t("p.deescalation.scorecards_none")}</p>
    {:else}
      <DataTable label={t("p.deescalation.scorecards_heading")} columns={listColumns} rows={scorecards} rowId={(r) => String(r.pid)} exportable={false} />
    {/if}
  {/if}

  <h3>{t("p.deescalation.add_scorecard_heading")}</h3>
  <p class="small muted">{t("p.deescalation.add_scorecard_says", { min: SCORECARD_NAME_MIN, max: SCORECARD_NAME_MAX })}</p>
  {#if createError}<p class="banner error" role="alert">{createError}</p>{/if}
  <p class="small" role="status">{createNotice}</p>
  <form class="stack" novalidate onsubmit={create}>
    <label>{t("p.deescalation.f_name")}<input type="text" bind:value={name} maxlength={SCORECARD_NAME_MAX} /></label>
    <label class="check"><input type="checkbox" bind:checked={forTracker} disabled={!scorecards} />{t("p.deescalation.f_for_tracker")}</label>
    <div class="row"><button class="button" type="submit" disabled={busy || !scorecards}>{t("p.deescalation.add_scorecard")}</button></div>
  </form>
</section>

<section aria-labelledby="scorecard-h">
  <h2 id="scorecard-h">{t("p.deescalation.scorecard_heading")}</h2>
  <label>
    {t("p.deescalation.f_scorecard")}
    <select bind:value={chosen} onchange={choose} disabled={!scorecards}>
      <option value="">{t("p.deescalation.choose_scorecard")}</option>
      {#each scorecards ?? [] as s (s.pid)}<option value={s.pid}>{s.name}</option>{/each}
    </select>
  </label>
  {#if viewError}<p class="banner error" role="alert">{viewError}</p>{/if}
  {#if chosen && view}
    <p class="small muted">{t("p.deescalation.scorecard_says")}</p>
    {#if view.kpis_you_may_not_read > 0}
      <p class="small">{tn("p.deescalation.hidden_kpis", view.kpis_you_may_not_read, { n: view.kpis_you_may_not_read })}</p>
    {/if}
    <KpiQuarterTable label={t("p.deescalation.scorecard_kpis_label", { name: view.scorecard.name })} kpis={view.kpis} quarters={view.quarters} />
    <ul class="small" aria-label={t("p.deescalation.scorecard_quarters_label")}>
      {#each view.by_quarter as b (b.quarter)}
        <li><span aria-hidden="true">{STATE_MARK[b.state.state].symbol}</span> {standing(b.quarter, b.state.state)}</li>
      {/each}
    </ul>

    <h3>{t("p.deescalation.kpis_heading")}</h3>
    <p class="small muted">{t("p.deescalation.kpis_says", { max: SCORECARD_KPIS_MAX })}</p>
    {#if kpisError}<p class="banner error" role="alert">{kpisError}</p>{/if}
    <p class="small" role="status">{kpisNotice}</p>
    <form class="stack" novalidate onsubmit={saveKpis}>
      <fieldset disabled={!membersReady}>
        <legend>{t("p.deescalation.f_kpis")}</legend>
        {#if kpiOptions.length === 0}<p class="muted">{t("p.deescalation.kpis_none")}</p>{/if}
        {#each kpiOptions as k (k.pid)}
          <label class="check"><input type="checkbox" value={k.pid} bind:group={members} />{k.name}</label>
        {/each}
      </fieldset>
      <div class="row"><button class="button" type="submit" disabled={busy || !membersReady}>{t("p.deescalation.save_kpis")}</button></div>
    </form>

    <h3>{t("p.deescalation.template_heading")}</h3>
    <p class="small muted">{t("p.deescalation.template_says")}</p>
    <p class="small">{t("p.deescalation.template_rule")}</p>
    {#if templateError}<p class="banner error" role="alert">{templateError}</p>{/if}
    <p class="small" role="status">{templateNotice}</p>
    {#if measures}
      <form class="stack" novalidate onsubmit={addMeasures}>
        {#each measures as m (m.key)}
          {@const p = picks[m.key]}
          {#if p}
            <fieldset class="measure">
              <legend>{measureName(m.key)}</legend>
              <p class="small">
                {m.direction === "lower_better" ? t("p.deescalation.lower_better") : t("p.deescalation.higher_better")} ·
                {t("p.deescalation.unit", { unit: unitWord(m.unit) })}
              </p>
              <label class="check"><input type="checkbox" bind:checked={p.chosen} />{t("p.deescalation.f_pick", { measure: measureName(m.key) })}</label>
              <label>{t("p.deescalation.f_target")}<input type="number" step="1" inputmode="numeric" bind:value={p.target} /></label>
              <label>{t("p.deescalation.f_red")}<input type="number" step="1" inputmode="numeric" bind:value={p.red} /></label>
            </fieldset>
          {/if}
        {/each}
        <div class="row"><button class="button" type="submit" disabled={busy}>{t("p.deescalation.add_measures")}</button></div>
      </form>
    {:else if !templateError}
      <p class="muted">{t("p.deescalation.loading")}</p>
    {/if}
  {/if}
</section>

<style>
  section {
    margin-block-start: 2rem;
  }
  form {
    max-width: 40rem;
  }
  h3 {
    font-size: 1rem;
    margin-block: 1rem 0.25rem;
  }
  fieldset {
    border: 0;
    padding: 0;
    margin: 0;
    display: grid;
    gap: 0.35rem;
  }
  .measure {
    margin-block-start: 0.75rem;
  }
  .measure legend {
    font-weight: 600;
  }
  .check {
    display: inline-flex;
    gap: 0.35rem;
    align-items: center;
  }
</style>

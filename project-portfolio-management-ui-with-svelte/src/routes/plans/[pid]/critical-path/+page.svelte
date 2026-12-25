<!--
  Critical path (`/plans/[pid]/critical-path`, SC-1 / SC-2 / PJ-12): the plan's
  tasks with their float. Three views of one result — a Gantt with the float
  drawn as a tail, a precedence network, and a table — plus the critical chains,
  what could not be scheduled (and why), and an editor for a task's start,
  duration, constraint and deadline that answers with **what moved**. NC-1 slice
  12 part i adds the tasks of linked plans drawn (`ExternalTasks.svelte`), the
  hammocks (`Hammocks.svelte`) and the plan's readings on asking
  (`PlanReadings.svelte`).
  English-first, like the other recent views.
-->
<script lang="ts">
  import ServiceText from "#lib/components/ServiceText.svelte";
  import { errorText } from "#lib/error-text.js";
  import { numberIn, numberOrLeftOut, type NumberBox } from "#lib/number-box.js";
  import { taskEstimateProblems, taskRangeText } from "#lib/simulation-inputs.js";
  import { t, localeHref } from "#lib/i18n.svelte.js";
  import { formatDate } from "#lib/locale-format.js";
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { ApiError } from "#lib/api/client.js";
  import {
    PpmClient,
    type Cpm,
    type CpmNode,
    type ScheduleBaseline,
    type ScheduleMoved,
    type ScheduleVariance,
  } from "#lib/api/ppm.js";
  import CpmGantt from "#lib/components/CpmGantt.svelte";
  import CpmTable from "#lib/components/CpmTable.svelte";
  import NetworkDiagram from "#lib/components/NetworkDiagram.svelte";
  import VarianceTable from "#lib/components/VarianceTable.svelte";
  import ExternalTasks from "#lib/components/ExternalTasks.svelte";
  import Hammocks from "#lib/components/Hammocks.svelte";
  import PlanReadings from "#lib/components/PlanReadings.svelte";
  import { cpmTask, diagramFits, floatLabel, restrictedText, unscheduledReason, whyLocked } from "#lib/cpm-view.js";
  import { rebased } from "#lib/rebase.js";
  import { Openings } from "#lib/openings.js";

  const ppm = PpmClient.withFetch();
  const pid = $derived(page.params.pid ?? "");

  let cpm = $state<Cpm | null>(null);
  /** The full answer was refused as too large (413): offer the critical part, which is always allowed. */
  let tooLarge = $state(false);
  let onlyCritical = $state(false);
  let error = $state<string | null>(null);
  let view = $state<"gantt" | "network" | "table">("gantt");
  let near = $state<NumberBox>(5);
  let selected = $state<string | null>(null);
  let result = $state<ScheduleMoved | null>(null);
  // One save at a time, of either form, until the schedule was read again: until then a task chosen again shows what was stored before (AU-180).
  let saving = $state<"schedule" | "range" | null>(null);

  // Baselines (SC-3): append-only; variance is against a chosen version.
  let baselines = $state<ScheduleBaseline[]>([]);
  let chosen = $state<number | null>(null);
  let variance = $state<ScheduleVariance | null>(null);
  let baselineReason = $state("");
  let showBaseline = $state(true);

  // The editor's fields (an absent field clears it, so the form is always complete).
  let start = $state("");
  let duration = $state<NumberBox>(null);
  let optimistic = $state<NumberBox>(null);
  let pessimistic = $state<NumberBox>(null);
  let estimateProblem = $state<string[]>([]);
  let estimateSaved = $state(false);
  let ckind = $state("");
  let cdate = $state("");
  let deadline = $state("");
  let reason = $state("");

  // Only the latest of overlapping reads may show (AU-181).
  let loadBaselinesTurn = 0;
  async function loadBaselines() {
    const mine = ++loadBaselinesTurn;
    try {
      const answer = await ppm.scheduleBaselines(pid);
      if (mine !== loadBaselinesTurn) return;
      baselines = answer;
      const answer2 = await ppm.scheduleVariance(pid, chosen ?? undefined);
      if (mine !== loadBaselinesTurn) return;
      variance = answer2;
      chosen = variance.baseline?.version ?? null;
    } catch (err) {
      if (mine !== loadBaselinesTurn) return;
      error = errorText(err, "p.plans.pid.critical_path.could_not_load_the_baselines");
    }
  }

  async function takeBaseline(event: SubmitEvent) {
    event.preventDefault();
    error = null;
    const sent = { baselineReason, chosen };
    try {
      await ppm.takeScheduleBaseline(pid, baselineReason);
      baselineReason = rebased(sent.baselineReason, baselineReason, "");
      chosen = rebased(sent.chosen, chosen, null);
      await loadBaselines();
    } catch (err) {
      error = errorText(err, "p.plans.pid.critical_path.could_not_take_the_baseline");
    }
  }

  let loadTurn = 0;
  async function load() {
    const mine = ++loadTurn;
    try {
      const answer = await ppm.planCpm(pid, numberOrLeftOut(near), onlyCritical ? "critical" : undefined);
      if (mine !== loadTurn) return;
      cpm = answer;
      error = null;
      tooLarge = false;
      await loadBaselines();
    } catch (err) {
      if (mine !== loadTurn) return;
      if (err instanceof ApiError && err.status === 413 && !onlyCritical) {
        tooLarge = true;
        error = null;
        return;
      }
      error = errorText(err, "p.plans.pid.critical_path.could_not_load_the_schedule");
    }
  }
  onMount(() => void load());

  async function showCriticalOnly() {
    onlyCritical = true;
    await load();
  }

  // Where each task was baselined to sit, for the outline under its Gantt bar.
  const ghosts = $derived(
    new Map(
      (showBaseline ? (variance?.variance?.rows ?? []) : [])
        .filter((r) => r.baseline_start && r.baseline_finish)
        .map((r) => [r.task_pid, { start: r.baseline_start, finish: r.baseline_finish }] as const),
    ),
  );

  const titleOf = $derived(new Map((cpm?.nodes ?? []).map((n) => [n.pid, n.title ?? t("c.CpmTable.untitled")])));
  const node = $derived<CpmNode | null>(cpm?.nodes.find((n) => n.pid === selected) ?? null);
  // The selected task as stored, scheduled or not (AU-162).
  const stored = $derived(cpmTask(cpm, selected));
  /** Why both forms are off, as read when the task was chosen: it is another plan's, or what is stored was not sent. */
  let locked = $state<ReturnType<typeof whyLocked>>(null);

  // Both forms send all their fields, so a task left and chosen again before its save is answered must not keep the old ones (AU-180).
  const schedule = () => ({ start, duration, ckind, cdate, deadline });
  const estimate = () => ({ optimistic, pessimistic });
  const schedules = new Openings<ReturnType<typeof schedule>>();
  const estimates = new Openings<ReturnType<typeof estimate>>();

  function select(p: string) {
    selected = p;
    result = null;
    const n = cpmTask(cpm, p);
    locked = whyLocked(n);
    start = n?.planned_start ?? "";
    duration = n?.duration_days;
    optimistic = n?.duration_optimistic_days;
    pessimistic = n?.duration_pessimistic_days;
    estimateProblem = [];
    estimateSaved = false;
    ckind = n?.constraint ?? "";
    cdate = n?.constraint_date ?? "";
    deadline = n?.deadline ?? "";
    reason = "";
    schedules.open(p, schedule());
    estimates.open(p, estimate());
  }

  const hard = $derived(ckind === "mso" || ckind === "mfo");

  async function saveEstimate(event: SubmitEvent) {
    event.preventDefault();
    if (!selected || locked) return;
    estimateSaved = false;
    estimateProblem = taskEstimateProblems(optimistic, pessimistic, stored?.duration_days ?? null);
    if (estimateProblem.length > 0) return;
    const opening = estimates.sent(estimate());
    saving = "range";
    try {
      await ppm.setTaskEstimate(pid, selected, {
        optimistic_days: numberIn(optimistic),
        pessimistic_days: numberIn(pessimistic),
      });
      estimateSaved = opening.here;
      ({ optimistic, pessimistic } = opening.refill(estimate()));
      await load();
      // It may have been chosen again from the old figures while the page was read again.
      ({ optimistic, pessimistic } = opening.refill(estimate()));
    } catch (err) {
      error = errorText(err, "p.plans.pid.critical_path.could_not_save_the_estimate");
    } finally {
      saving = null;
    }
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (!selected || locked) return;
    saving = "schedule";
    error = null;
    const opening = schedules.sent(schedule());
    try {
      const answer = await ppm.setTaskSchedule(pid, selected, {
        start_date: start || null,
        duration_days: numberIn(duration),
        constraint_kind: ckind || null,
        constraint_date: ckind ? cdate || null : null,
        deadline: deadline || null,
        reason: hard ? reason : null,
      });
      if (opening.here) result = answer;
      ({ start, duration, ckind, cdate, deadline } = opening.refill(schedule()));
      await load();
      ({ start, duration, ckind, cdate, deadline } = opening.refill(schedule()));
    } catch (err) {
      error = errorText(err, "p.plans.pid.critical_path.could_not_save");
    } finally {
      saving = null;
    }
  }
</script>

<svelte:head><title>{t("p.plans.pid.critical_path.critical_path_ppm")}</title></svelte:head>

<p class="small"><a href={localeHref(`/plans/${pid}`)}>{t("p.plans.pid.critical_path.plan")}</a> · <a href={localeHref(`/plans/${pid}/calendar`)}>{t("p.plans.pid.critical_path.working_calendar")}</a></p>
<h1>{t("p.plans.pid.critical_path.critical_path")}</h1>
<p class="lede">{t("p.plans.pid.critical_path.the_longest_chain_of_tasks")}</p>
{#if error}<p class="banner" role="alert">{error}</p>{/if}
{#if tooLarge}
  <p class="banner" role="alert" data-testid="cpm-too-large">
    {t("p.plans.pid.critical_path.too_large")}
    <button type="button" class="button" onclick={showCriticalOnly}>{t("p.plans.pid.critical_path.show_critical_only")}</button>
  </p>
{:else if onlyCritical}
  <p class="banner" role="note" data-testid="cpm-critical-only">{t("p.plans.pid.critical_path.critical_only_notice")}</p>
{/if}

{#if cpm}
  <p class="small muted">
    {cpm.project_finish ? t("p.plans.pid.critical_path.finishes", { date: formatDate(cpm.project_finish) }) : t("p.plans.pid.critical_path.nothing_scheduled")}
    {t("p.plans.pid.critical_path.calendar_label", { calendar: cpm.calendar === "plan" ? t("p.plans.pid.critical_path.calendar_plan") : t("p.plans.pid.critical_path.calendar_default") })}
    {#if cpm.critical_chains.length > 1}
      {t("p.plans.pid.critical_path.critical_chains", { count: cpm.critical_chains.length, more: cpm.chains_truncated ? t("p.plans.pid.critical_path.more_not_shown") : "" })}
    {/if}
  </p>
  {#if (cpm.restricted_edges ?? []).length > 0}
    <p class="banner" role="note">{restrictedText(cpm.restricted_edges?.length ?? 0)}</p>
  {/if}
  {#if cpm.calendar_conflicts.length > 0}
    <p class="banner" role="alert">
      {t("p.plans.pid.critical_path.these_assignees_share_no_business", { join: cpm.calendar_conflicts.join(", ") })}
    </p>
  {/if}

  <div class="toolbar">
    <div role="group" aria-label={t("p.plans.pid.critical_path.view")}>
      <button type="button" aria-pressed={view === "gantt"} onclick={() => (view = "gantt")}>{t("p.plans.pid.critical_path.gantt")}</button>
      <button type="button" aria-pressed={view === "network"} onclick={() => (view = "network")}>{t("p.plans.pid.critical_path.network")}</button>
      <button type="button" aria-pressed={view === "table"} onclick={() => (view = "table")}>{t("p.plans.pid.critical_path.table")}</button>
    </div>
    <label>
      {t("p.plans.pid.critical_path.near_critical_within")}
      <input type="number" min="0" max="3650" bind:value={near} onchange={() => void load()} class="short" />
      {t("p.plans.pid.critical_path.business_days")}
    </label>
  </div>

  {#if view === "gantt"}
    <CpmGantt nodes={cpm.nodes} baseline={ghosts} {selected} onselect={select} />
  {:else if view === "network" && !diagramFits(cpm.nodes.length)}
    <p class="banner" role="note">{t("p.plans.pid.critical_path.this_network_has_tasks_too", { length: cpm.nodes.length })}</p>
    <CpmTable nodes={cpm.nodes} />
  {:else if view === "network"}
    <NetworkDiagram nodes={cpm.nodes} edges={cpm.edges} chains={cpm.critical_chains} {selected} onselect={select} />
  {:else}
    <CpmTable nodes={cpm.nodes} />
  {/if}

  <section aria-labelledby="bl-h" class="stack">
    <h2 id="bl-h">{t("p.plans.pid.critical_path.baselines")}</h2>
    <p class="small muted">
      {t("p.plans.pid.critical_path.a_baseline_is_a_numbered")}
    </p>
    <form onsubmit={takeBaseline} class="row">
      <label>{t("p.plans.pid.critical_path.why_a_baseline_now")} <input type="text" bind:value={baselineReason} required maxlength="500" /></label>
      <button type="submit">{t("p.plans.pid.critical_path.take_baseline")}</button>
    </form>
    {#if baselines.length > 0}
      <label>
        {t("p.plans.pid.critical_path.compare_with")}
        <select bind:value={chosen} onchange={() => void loadBaselines()}>
          {#each baselines as b (b.pid)}
            <option value={b.version}>{t("p.plans.pid.critical_path.version", { version: b.version, reason: b.reason, slice: formatDate(b.created_at) })}</option>
          {/each}
        </select>
      </label>
      <label><input type="checkbox" bind:checked={showBaseline} /> {t("p.plans.pid.critical_path.show_the_baseline_under_each")}</label>
    {/if}
    {#if variance?.variance}
      <VarianceTable variance={variance.variance} />
    {:else if variance}
      <p class="muted">{t("p.plans.pid.critical_path.no_baseline_yet_so_nothing")}</p>
    {/if}
  </section>

  {#if cpm.critical_chains.length > 0}
    <h2>{t("p.plans.pid.critical_path.chains_heading")}</h2>
    <ol class="small">
      {#each cpm.critical_chains as chain, i (i)}
        <li>{chain.map((p) => titleOf.get(p) ?? "?").join(" → ")}</li>
      {/each}
    </ol>
  {/if}

  {#if cpm.unscheduled.length > 0}
    <h2>{t("p.plans.pid.critical_path.not_scheduled")}</h2>
    <ul class="small">
      {#each cpm.unscheduled as u (u.pid)}
        <li>
          <button type="button" class="link" onclick={() => select(u.pid)}>{u.title ?? t("p.plans.pid.critical_path.untitled")}</button>
          {unscheduledReason(u.reason)}
        </li>
      {/each}
    </ul>
  {/if}

  <ExternalTasks {cpm} />
  <Hammocks {pid} {cpm} onchanged={() => void load()} />
  <PlanReadings {pid} titles={titleOf} />

  {#if selected}
    <section class="surface stack" aria-labelledby="edit-h">
      <h2 id="edit-h">{stored?.title ?? t("p.plans.pid.critical_path.task")}</h2>
      {#if node}<p>{floatLabel(node)}.{node.pushed_days > 0 ? " " + t("p.plans.pid.critical_path.pushed_later", { days: node.pushed_days }) : ""}</p>{/if}
      {#if locked}
        <p class="banner" role="note" data-testid={locked === "external" ? "external-task" : "fields-unknown"}>
          {locked === "external" ? t("p.plans.pid.critical_path.external_task") : t("p.plans.pid.critical_path.fields_unknown")}
        </p>
      {/if}
      <form onsubmit={save} class="stack">
        <fieldset class="stack plain" disabled={locked !== null} aria-labelledby="edit-h">
        <label>{t("p.plans.pid.critical_path.planned_start")} <input type="date" bind:value={start} /></label>
        <label>{t("p.plans.pid.critical_path.duration_business_days_0_is")} <input type="number" min="0" max="3650" bind:value={duration} /></label>
        <label>
          {t("p.plans.pid.critical_path.constraint")}
          <select bind:value={ckind}>
            <option value="">{t("p.plans.pid.critical_path.none_as_soon_as_possible")}</option>
            <option value="snet">{t("p.plans.pid.critical_path.start_no_earlier_than")}</option>
            <option value="snlt">{t("p.plans.pid.critical_path.start_no_later_than")}</option>
            <option value="fnet">{t("p.plans.pid.critical_path.finish_no_earlier_than")}</option>
            <option value="fnlt">{t("p.plans.pid.critical_path.finish_no_later_than")}</option>
            <option value="mso">{t("p.plans.pid.critical_path.must_start_on_overrides_logic")}</option>
            <option value="mfo">{t("p.plans.pid.critical_path.must_finish_on_overrides_logic")}</option>
          </select>
        </label>
        {#if ckind}<label>{t("p.plans.pid.critical_path.constraint_date")} <input type="date" bind:value={cdate} required /></label>{/if}
        {#if hard}
          <label>
            {t("p.plans.pid.critical_path.reason_required_this_overrides_the")}
            <input type="text" bind:value={reason} required />
          </label>
        {/if}
        <label>{t("p.plans.pid.critical_path.deadline_a_goal_it_shows")} <input type="date" bind:value={deadline} /></label>
        <button class="button primary" type="submit" disabled={saving !== null}>{saving === "schedule" ? t("p.plans.pid.critical_path.saving") : t("p.plans.pid.critical_path.save_schedule")}</button>
        </fieldset>
      </form>
      <form onsubmit={saveEstimate} class="stack" aria-labelledby="est-h">
        <h3 id="est-h">{t("p.plans.pid.critical_path.range_for_schedule_risk")}</h3>
        <p class="small muted">{t("p.plans.pid.critical_path.the_duration_above_is_the", { taskRangeText: taskRangeText(stored?.duration_optimistic_days, stored?.duration_days ?? null, stored?.duration_pessimistic_days) })}</p>
        <fieldset class="stack plain" disabled={locked !== null} aria-labelledby="est-h">
        <label>{t("p.plans.pid.critical_path.optimistic_business_days")} <input type="number" min="0" max="3650" step="1" bind:value={optimistic} /></label>
        <label>{t("p.plans.pid.critical_path.pessimistic_business_days")} <input type="number" min="0" max="3650" step="1" bind:value={pessimistic} /></label>
        <button type="submit" disabled={saving !== null}>{t("p.plans.pid.critical_path.save_range")}</button>
        </fieldset>
        {#each estimateProblem as p (p)}<p class="banner" role="alert">{p}</p>{/each}
        {#if estimateSaved}<p role="status" class="small">{t("p.plans.pid.critical_path.range_saved")}</p>{/if}
      </form>
      {#if result}
        <div role="status" data-testid="moved">
          {#if result.moved === null}
            <p><ServiceText text={result.note} /></p>
          {:else if result.moved.length === 0}
            <p>{t("p.plans.pid.critical_path.saved_nothing_else_moved")}</p>
          {:else}
            <p>{t("p.plans.pid.critical_path.saved_moved")}</p>
            <ul>
              {#each result.moved as m (m.pid)}
                <li>
                  {t("p.plans.pid.critical_path.moved_line", {
                    title: titleOf.get(m.pid) ?? "?",
                    moved: m.moved === "both" ? t("p.plans.pid.critical_path.moved_both") : m.moved === "start" ? t("p.plans.pid.critical_path.moved_start") : t("p.plans.pid.critical_path.moved_finish"),
                    finish: m.finish_days !== 0 ? t("p.plans.pid.critical_path.moved_finish_by", { days: (m.finish_days > 0 ? "+" : "") + m.finish_days }) : "",
                    start: m.start_days !== 0 ? t("p.plans.pid.critical_path.moved_start_by", { days: (m.start_days > 0 ? "+" : "") + m.start_days }) : "",
                  })}
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      {/if}
    </section>
  {/if}
{:else if !error}
  <p>{t("p.plans.pid.critical_path.loading")}</p>
{/if}

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem 1rem;
    align-items: end;
  }
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem 1.5rem;
    align-items: center;
    margin-block: 0.75rem;
  }
  .toolbar button[aria-pressed="true"] {
    font-weight: 700;
    text-decoration: underline;
  }
  .short {
    width: 4.5rem;
  }
  .link {
    background: none;
    border: 0;
    padding: 0;
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
    color: inherit;
  }
  .plain {
    border: 0;
    margin: 0;
    padding: 0;
    min-inline-size: 0;
  }
  form label {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    max-width: 28rem;
  }
</style>

<!--
  Approval processes (`/approval-processes`, PL-2; `/processes` is the plan-kind collection): define a process (an ordered list of approve, to-do and notify
  steps), change one (a new version; runs already going keep theirs; nothing is sent when nothing changed), read its
  versions, retire one after a question, start a run of one on a plan, task or other subject, and follow your own runs: which step each is
  on, what happened, and the buttons for the step that is yours (mark a to-do done), cancelling, and checking
  an approval again. The service decides who may do what; a refusal is shown as a message.
-->
<script lang="ts">
  import { latestRequest } from "#lib/resource.svelte.js";
  import { enumLabel } from "#lib/enum-labels.js";
  import { errorReason, errorText } from "#lib/error-text.js";
  import { t } from "#lib/i18n.svelte.js";
  import { onMount } from "svelte";
  import { askConfirm } from "#lib/confirm.svelte.js";
  import { formatDateTime } from "#lib/locale-format.js";
  import { ApiError } from "#lib/api/client.js";
  import { PpmClient, type ProcessDefinition, type ProcessDetail, type ProcessRun } from "#lib/api/ppm.js";
  import { rebased } from "#lib/rebase.js";
  import { Openings } from "#lib/openings.js";
  import {
    MAX_STEPS,
    STEP_KINDS,
    blankStep,
    definitionProblems,
    draftsOf,
    editBody,
    isRunning,
    kindLabel,
    runStatusLabel,
    stepStateLabel,
    type StepDraft,
  } from "#lib/processes-view.js";

  const ppm = PpmClient.withFetch();
  /** What a run can be about (the service's subject kinds that a person can name by id). */
  const SUBJECT_KINDS = ["plan", "task", "risk", "proposal", "idea", "canvas_item", "budget_line", "scenario", "document_version"] as const;

  /** One line of a run's log in words: which step, or the process as a whole, and what became of it. */
  const happened = (entry: { step: number | null; event: string }) =>
    entry.step === null
      ? t("p.processes.log_run", { what: enumLabel("process_event", entry.event) })
      : t("p.processes.log_step", { n: entry.step + 1, what: enumLabel("process_event", entry.event) });

  let processes = $state<ProcessDefinition[] | null>(null);
  let runs = $state<ProcessRun[] | null>(null);
  let error = $state<string | null>(null);
  let notice = $state("");

  let name = $state("");
  let steps = $state<StepDraft[]>([blankStep()]);
  let problems = $state<string[]>([]);

  let startFor = $state<ProcessDefinition | null>(null);
  let subjectKind = $state<string>("plan");
  let subjectPid = $state("");
  const starts = new Openings<{ subjectKind: string; subjectPid: string }>();
  function openStart(p: ProcessDefinition) {
    startFor = p;
    starts.open(p.pid, { subjectKind, subjectPid });
  }

  let shown = $state<Record<string, ProcessRun>>({});

  let editing = $state<ProcessDetail | null>(null);
  let editName = $state("");
  let editSteps = $state<StepDraft[]>([]);
  let editProblems = $state<string[]>([]);
  // Steps are one list, so a process opened again before its save is answered could not take both: it cannot be opened then.
  let savingEdit = $state(false);
  const edits = new Openings<{ editName: string; editSteps: StepDraft[] }>();

  /** A refusal for want of the right says so in the page's words; any other gives the service's reason. */
  const refusal = (err: unknown) =>
    err instanceof ApiError && err.status === 403
      ? t("p.processes.not_yours")
      : t("p.processes.could_not", { reason: errorReason(err) });

  const startEditTurn = latestRequest();
  async function startEdit(p: ProcessDefinition) {
    const mine = startEditTurn.begin();
    try {
      const answer = await ppm.processDetail(p.pid);
      if (!mine()) return;
      editing = answer;
      editName = editing.name;
      editSteps = draftsOf(editing.steps);
      edits.open(p.pid, { editName, editSteps });
      editProblems = [];
      startFor = null;
    } catch (err) {
      if (!mine()) return;
      notice = t("p.processes.could_not", { reason: errorReason(err) });
    }
  }

  async function saveEdit(e: SubmitEvent) {
    e.preventDefault();
    const was = editing;
    if (!was) return;
    editProblems = definitionProblems(editName, editSteps);
    if (editProblems.length > 0) return;
    const body = editBody(editName, editSteps, was);
    if (!body) {
      editing = null; // nothing changed: nothing sent, and no version made
      notice = t("p.processes.unchanged");
      return;
    }
    const opening = edits.sent({ editName, editSteps });
    startEditTurn.cancel(); // a process still being read does not fill the form that is being saved
    savingEdit = true;
    try {
      const stored = await ppm.updateProcess(was.pid, body);
      notice = t("p.processes.changed", { name: body.name ?? was.name, v: was.current_version + 1 });
      // More was typed meanwhile: the form stays, on the version just made.
      if (opening.done({ editName, editSteps })) editing = null;
      else if (editing && opening.here) editing = stored;
    } catch (err) {
      notice = refusal(err);
    } finally {
      savingEdit = false;
    }
    await load();
  }

  async function retire(p: ProcessDefinition) {
    if (!(await askConfirm(t("p.processes.retire_ask", { name: p.name })))) return;
    try {
      await ppm.retireProcess(p.pid);
      notice = t("p.processes.retired", { name: p.name });
      if (editing?.pid === p.pid) editing = null;
      if (startFor?.pid === p.pid) startFor = null;
    } catch (err) {
      notice = refusal(err);
    }
    await load();
  }

  const loadTurn = latestRequest();
  async function load() {
    const mine = loadTurn.begin();
    try {
      const answer = await Promise.all([ppm.listProcesses(), ppm.listProcessRuns()]);
      if (!mine()) return;
      [processes, runs] = answer;
      error = null;
    } catch (err) {
      if (!mine()) return;
      error = errorText(err, "p.processes.could_not_load");
    }
  }
  onMount(load);

  /** Run a request, then reload; any refusal is shown, not thrown. */
  async function attempt(work: () => Promise<unknown>, done: string) {
    try {
      await work();
      notice = done;
    } catch (err) {
      notice = t("p.processes.could_not", { reason: errorReason(err) });
    }
    await load();
  }

  function create(e: SubmitEvent) {
    e.preventDefault();
    problems = definitionProblems(name, steps);
    if (problems.length > 0) return;
    const body = { name: name.trim(), steps: steps.map((s) => ({ ...s, person_ref: s.person_ref.trim(), title: s.title.trim() })) };
    const sent = { name, steps: $state.snapshot(steps) };
    void attempt(async () => {
      await ppm.createProcess(body);
      name = rebased(sent.name, name, "");
      steps = rebased(sent.steps, steps, [blankStep()]);
    }, t("p.processes.defined", { name: body.name }));
  }

  function start(e: SubmitEvent) {
    e.preventDefault();
    const process = startFor;
    if (!process) return;
    const sent = { subjectKind, subjectPid };
    const opening = starts.sent(sent);
    void attempt(async () => {
      await ppm.startProcess(process.pid, { subject_kind: subjectKind, subject_pid: subjectPid.trim() });
      if (opening.done({ subjectKind, subjectPid })) startFor = null;
      subjectPid = rebased(sent.subjectPid, subjectPid, "");
    }, t("p.processes.started", { name: process.name }));
  }

  async function toggle(run: ProcessRun) {
    if (shown[run.pid]) {
      const { [run.pid]: _gone, ...rest } = shown;
      shown = rest;
      return;
    }
    try {
      const answer = await ppm.processRun(run.pid);
      shown = { ...shown, [run.pid]: answer };
    } catch (err) {
      notice = t("p.processes.could_not", { reason: errorReason(err) });
    }
  }

  /** Do something to a run, then show its fresh detail. */
  async function act(run: ProcessRun, work: () => Promise<unknown>) {
    await attempt(work, t("p.processes.done"));
    if (!shown[run.pid]) return;
    const answer = await ppm.processRun(run.pid).catch(() => null);
    if (answer) shown = { ...shown, [run.pid]: answer };
  }
</script>

<svelte:head><title>{t("p.processes.processes_ppm")}</title></svelte:head>

<h1>{t("p.processes.processes")}</h1>
<p class="small muted">{t("p.processes.intro")}</p>
{#if error}<p class="banner" role="alert">{error}</p>{/if}
<p class="small" role="status">{notice}</p>

<section aria-labelledby="defs-h">
  <h2 id="defs-h">{t("p.processes.definitions")}</h2>
  {#if processes === null}
    <p class="muted">…</p>
  {:else if processes.length === 0}
    <p>{t("p.processes.none_defined")}</p>
  {:else}
    <ul>
      {#each processes as p (p.pid)}
        <li>
          <strong>{p.name}</strong>
          <span class="small muted">({t("p.processes.version", { v: p.current_version })})</span>
          <button type="button" onclick={() => openStart(p)}>{t("p.processes.start_heading", { name: p.name })}</button>
          <button type="button" disabled={savingEdit} onclick={() => startEdit(p)}>{t("p.processes.edit", { name: p.name })}</button>
          <button type="button" class="danger" onclick={() => retire(p)}>{t("p.processes.retire", { name: p.name })}</button>
        </li>
      {/each}
    </ul>
  {/if}

  {#if startFor}
    <form onsubmit={start} aria-label={t("p.processes.start_heading", { name: startFor.name })}>
      <label>{t("p.processes.subject_kind")}
        <select bind:value={subjectKind}>{#each SUBJECT_KINDS as k (k)}<option value={k}>{enumLabel("subject", k)}</option>{/each}</select>
      </label>
      <label>{t("p.processes.subject_pid")} <input bind:value={subjectPid} required /></label>
      <button type="submit">{t("p.processes.start")}</button>
    </form>
  {/if}
</section>

{#if editing}
  <section aria-labelledby="edit-h">
    <h2 id="edit-h">{t("p.processes.edit_heading", { name: editing.name, v: editing.current_version })}</h2>
    <p class="small muted">{t("p.processes.edit_note")}</p>
    <form onsubmit={saveEdit} aria-labelledby="edit-h">
      <label>{t("p.processes.name")} <input bind:value={editName} maxlength="120" /></label>
      {#each editSteps as s, i (i)}
        <fieldset>
          <legend>{t("p.processes.step_n", { n: i + 1 })}</legend>
          <label>{t("p.processes.kind")}
            <select bind:value={s.kind}>{#each STEP_KINDS as k (k)}<option value={k}>{kindLabel(k)}</option>{/each}</select>
          </label>
          <label>{t("p.processes.person")} <input bind:value={s.person_ref} /></label>
          <label>{t("p.processes.step_title")} <input bind:value={s.title} maxlength="200" /></label>
          {#if editSteps.length > 1}
            <button type="button" onclick={() => (editSteps = editSteps.filter((_, j) => j !== i))}>{t("p.processes.remove_step", { n: i + 1 })}</button>
          {/if}
        </fieldset>
      {/each}
      {#if editSteps.length < MAX_STEPS}
        <button type="button" onclick={() => (editSteps = [...editSteps, blankStep()])}>{t("p.processes.add_step")}</button>
      {/if}
      {#if editProblems.length > 0}
        <ul class="banner" role="alert">{#each editProblems as m (m)}<li>{m}</li>{/each}</ul>
      {/if}
      <span class="actions">
        <button type="submit">{t("p.processes.save_version")}</button>
        <button type="button" onclick={() => (editing = null)}>{t("p.processes.cancel_edit")}</button>
      </span>
    </form>
    <h3>{t("p.processes.versions")}</h3>
    <ol class="versions" data-testid="process-versions">
      {#each [...editing.versions].reverse() as v (v.version)}
        <li>
          <details>
            <summary>
              {t("p.processes.version", { v: v.version })} · {formatDateTime(v.created_at)}{#if v.created_by} · {v.created_by}{/if}
              {#if v.version === editing.current_version} · <strong>{t("p.processes.current")}</strong>{/if}
            </summary>
            <ol>{#each v.steps as s, i (i)}<li>{kindLabel(s.kind)}: {s.title} ({s.person_ref})</li>{/each}</ol>
          </details>
        </li>
      {/each}
    </ol>
  </section>
{/if}

<section aria-labelledby="new-h">
  <h2 id="new-h">{t("p.processes.new_process")}</h2>
  <form onsubmit={create} aria-labelledby="new-h">
    <label>{t("p.processes.name")} <input bind:value={name} maxlength="120" /></label>
    {#each steps as s, i (i)}
      <fieldset>
        <legend>{t("p.processes.step_n", { n: i + 1 })}</legend>
        <label>{t("p.processes.kind")}
          <select bind:value={s.kind}>{#each STEP_KINDS as k (k)}<option value={k}>{kindLabel(k)}</option>{/each}</select>
        </label>
        <label>{t("p.processes.person")} <input bind:value={s.person_ref} /></label>
        <label>{t("p.processes.step_title")} <input bind:value={s.title} maxlength="200" /></label>
        {#if steps.length > 1}
          <button type="button" onclick={() => (steps = steps.filter((_, j) => j !== i))}>{t("p.processes.remove_step", { n: i + 1 })}</button>
        {/if}
      </fieldset>
    {/each}
    {#if steps.length < MAX_STEPS}
      <button type="button" onclick={() => (steps = [...steps, blankStep()])}>{t("p.processes.add_step")}</button>
    {/if}
    {#if problems.length > 0}
      <ul class="banner" role="alert">{#each problems as m (m)}<li>{m}</li>{/each}</ul>
    {/if}
    <button type="submit">{t("p.processes.create")}</button>
  </form>
</section>

<section aria-labelledby="runs-h">
  <h2 id="runs-h">{t("p.processes.runs")}</h2>
  {#if runs === null}
    <p class="muted">…</p>
  {:else if runs.length === 0}
    <p>{t("p.processes.none_runs")}</p>
  {:else}
    <ul>
      {#each runs as run (run.pid)}
        {@const label = processes?.find((p) => p.pid === run.process_pid)?.name ?? run.process_pid}
        {@const detail = shown[run.pid]}
        <li>
          {t("p.processes.run_of", { name: label, kind: enumLabel("subject", run.subject_kind), pid: run.subject_pid })}
          — {t("p.processes.status")}: <strong>{runStatusLabel(run.status)}</strong>
          <button type="button" aria-expanded={detail !== undefined} onclick={() => toggle(run)}>{detail ? t("p.processes.hide_run", { name: label }) : t("p.processes.show_run", { name: label })}</button>
          {#if detail}
            <div role="region" aria-label={t("p.processes.show_run", { name: label })}>
              <h3>{t("p.processes.steps")}</h3>
              <ol>
                {#each detail.steps ?? [] as step (step.index)}
                  <li>
                    {kindLabel(step.kind)}: {step.title} ({step.person_ref}) — {stepStateLabel(step.state)}
                    {#if step.kind === "todo" && step.state === "waiting"}
                      <button type="button" onclick={() => act(run, () => ppm.completeProcessStep(run.pid, step.index))}>{t("p.processes.complete_step", { n: step.index + 1 })}</button>
                    {/if}
                  </li>
                {/each}
              </ol>
              {#if isRunning(detail.status)}
                <button type="button" onclick={() => act(run, () => ppm.cancelProcessRun(run.pid))}>{t("p.processes.cancel")}</button>
                <button type="button" onclick={() => act(run, () => ppm.resumeProcessRun(run.pid))}>{t("p.processes.resume")}</button>
              {/if}
              <h3>{t("p.processes.log")}</h3>
              <ul>{#each detail.log ?? [] as entry, i (i)}<li class="small">{formatDateTime(entry.at)} — {happened(entry)}{entry.actor ? ` (${entry.actor})` : ""}{entry.note ? `: ${entry.note}` : ""}</li>{/each}</ul>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  form { display: grid; gap: 0.5rem; max-inline-size: 32rem; margin-block: 1rem; }
  fieldset { display: grid; gap: 0.5rem; }
  label { display: grid; gap: 0.25rem; }
</style>

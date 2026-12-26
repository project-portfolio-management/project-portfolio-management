<!--
  Per-item task board (`/{collection}/{pid}/board`) — the spec-§13
  operational Kanban on Lily's KanbanBoard: one column for each state of the plan's workflow (`GET
  /api/plans/{pid}/workflow`, `src/lib/task-board-view.ts`), with its limit; a card
  moves by drag or by its "Move to" menu (the PATCH board move; the service
  stamps status_changed_at / first done_at, so flow data stays true), each
  card shows its assignee and points as typed fields and a blocked task says
  so in words, plus sprint create/select with the honest burndown
  (real completions only — said in the catalogue's words) and
  the last-24h standup digest. A card's title links to the task's page, where it is edited and linked to other
  tasks (NC-1 slice 3). NC-1 slice 12 part j: many tasks at once (`BoardBulk.svelte`), the chosen sprint's ceremonies
  and commitment (`SprintCeremonies.svelte`) and, on asking, following the board's changes as they happen (`GET
  /api/plans/{pid}/live`, `src/lib/live-board-view.ts`). The burndown's and velocity's notes are the service's English
  and are not shown; the catalogue says what they are.
-->
<script lang="ts">
  import { enumLabel } from "#lib/enum-labels.js";
  import { rowOf } from "#lib/row-of.js";
  import { errorText } from "#lib/error-text.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import { page } from "$app/state";
  import KanbanBoard from "@lilydesignsystem/svelte-kanban-board";
  import type { KanbanCard, KanbanColumn, KanbanField } from "@lilydesignsystem/svelte-kanban-board";
  import {
    PpmClient,
    type Burndown,
    type CreateTaskBody,
    type PlanWorkflow,
    type Sprint,
    type SprintNote,
    type Standup,
    type Task,
    type Velocity,
  } from "#lib/api/ppm.js";
  import { i18n, t, tn, localeHref } from "#lib/i18n.svelte.js";
  import { stateName } from "#lib/plan-readings-view.js";
  import { boardColumns, columnOf, mayMove, type BoardPlan } from "#lib/task-board-view.js";
  import type { TaskState } from "#lib/task-state.js";
  import PasteTasks from "#lib/components/PasteTasks.svelte";
  import BoardBulk from "#lib/components/BoardBulk.svelte";
  import SprintCeremonies from "#lib/components/SprintCeremonies.svelte";
  import { LIVE_EVENTS, LIVE_STATE_KEY, liveEventKey, stateAfterError, type LiveState } from "#lib/live-board-view.js";
  import { formatInteger, formatTime } from "#lib/locale-format.js";
  import { onDestroy } from "svelte";
  import { exportLabels, searchAnnouncement } from "#lib/table-labels.js";
  // Reactive, so the page follows the URL to another plan (CQ-18); the load effect reads it.
  const pid = $derived(page.params.pid ?? "");
  const ppm = PpmClient.withFetch();

  let tasks = $state<Task[] | null>(null);
  /** The plan's workflow; null when it could not be read, and the page says so. */
  let workflow = $state<PlanWorkflow | null>(null);
  let sprints = $state<Sprint[]>([]);
  let selectedSprint = $state("");
  let burndown = $state<Burndown | null>(null);
  let standup = $state<Standup | null>(null);
  let velocity = $state<Velocity | null>(null);
  let notes = $state<SprintNote[]>([]);
  let noteBody = $state("");
  let noteCategory = $state("action");
  let points = $state("");
  let error = $state<string | null>(null);
  let title = $state("");
  let sprintName = $state("");
  let sprintStart = $state("");
  let sprintEnd = $state("");

  /** Set when the plan has more tasks than one answer carries (a very large plan). */
  let shownOf = $state<{ shown: number; total: number } | null>(null);

  // Only the latest of overlapping reads may show (AU-181).
  let loadTurn = 0;
  async function load() {
    const mine = ++loadTurn;
    try {
      // Independent reads in parallel, not one after another (CQ-17).
      const [listed, flow, sprintList, standupNow, velocityNow] = await Promise.all([
        ppm.listTasks(pid),
        ppm.planWorkflow(pid).catch(() => null),
        ppm.listSprints(pid),
        ppm.standup(pid),
        ppm.velocity(pid),
      ]);
      if (mine !== loadTurn) return;
      tasks = listed.tasks;
      workflow = flow;
      shownOf = listed.truncated ? { shown: listed.tasks.length, total: listed.total ?? listed.tasks.length } : null;
      sprints = sprintList;
      standup = standupNow;
      velocity = velocityNow;
      // Default to the latest sprint so the burndown shows up unprompted.
      if (!selectedSprint && sprints.length > 0) {
        selectedSprint = sprints[0]?.pid ?? "";
      }
      if (selectedSprint) await loadSprint(selectedSprint);
    } catch (err) {
      if (mine !== loadTurn) return;
      error = errorText(err, "ppm.common.loadFailed");
    }
  }
  let loadSprintTurn = 0;
  /** The burndown and the notes of one sprint: both change with the choice (AU-140). */
  async function loadSprint(sprint: string) {
    const mine = ++loadSprintTurn;
    try {
      const answer = await Promise.all([ppm.burndown(pid, sprint), ppm.listNotes(pid, sprint)]);
      if (mine !== loadSprintTurn) return;
      [burndown, notes] = answer;
    } catch (err) {
      if (mine !== loadSprintTurn) return;
      error = errorText(err, "ppm.common.loadFailed");
    }
  }
  // Following the board's changes as they happen (PL-3), only on asking; any event reads the board again.
  let live = $state<LiveState>("off");
  let lastChange = $state<{ kind: string; at: string } | null>(null);
  let source: EventSource | null = null;
  let reloadTimer: ReturnType<typeof setTimeout> | null = null;
  function stopFollowing(state: LiveState = "off") {
    source?.close();
    source = null;
    live = state;
  }
  function follow() {
    stopFollowing("connecting");
    const es = new EventSource(ppm.liveUrl(pid));
    source = es;
    es.onopen = () => (live = "on");
    es.onerror = () => {
      live = stateAfterError(es.readyState);
      if (live === "stopped") stopFollowing("stopped");
    };
    for (const kind of LIVE_EVENTS)
      es.addEventListener(kind, () => {
        live = "on";
        lastChange = { kind, at: new Date().toISOString() };
        if (reloadTimer) clearTimeout(reloadTimer);
        reloadTimer = setTimeout(() => void load(), 300);
      });
  }
  onDestroy(() => {
    stopFollowing();
    if (reloadTimer) clearTimeout(reloadTimer);
  });

  // A different plan in the URL starts over: its sprints are not the last plan's (CQ-18).
  let loadedFor = "";
  $effect(() => {
    if (pid !== loadedFor) {
      loadedFor = pid;
      selectedSprint = "";
      burndown = null;
      notes = [];
      stopFollowing();
      lastChange = null;
    }
    void load();
  });

  /** Do `action` and read again. A form empties itself first, so that it is not sent twice; `refused` puts its text back (AU-141). */
  async function act(action: () => Promise<unknown>, refused?: () => void) {
    error = null;
    try {
      await action();
    } catch (err) {
      error = errorText(err, "ppm.common.actionFailed");
      refused?.();
      return;
    }
    await load();
  }

  // The columns are the states of the plan's workflow, in its order (AU-189).
  const nameOf = (state: TaskState) => stateName(state, i18n.locale, t);
  const plan = $derived<BoardPlan>({ pid, name: "", workflow });
  const states = $derived(boardColumns([plan], (tasks ?? []).map((x) => ({ plan_pid: pid, status: x.status })), nameOf));
  const columns = $derived<KanbanColumn[]>(
    states.map((c) => ({
      id: c.id,
      title: c.title,
      wipLimit: c.state.wip_limit ?? undefined,
      // The service refuses a move into a state that holds its limit already, so the board does not offer it.
      strictLimit: true,
      flag:
        c.plans.length === 0
          ? t("p.taskboard.not_in_workflow")
          : c.state.wip_limit != null
            ? t("p.taskboard.at_most", { n: c.state.wip_limit })
            : undefined,
    })),
  );
  function canMove(card: KanbanCard, to: KanbanColumn): boolean {
    const task = tasks?.find((x) => x.pid === card.id);
    const column = states.find((c) => c.id === to.id);
    return !!task && !!column && mayMove(plan, task.status, column);
  }
  const fields = $derived<KanbanField[]>([
    { id: "assignee", header: t("p.plans.pid.board.assignee"), type: "text" },
    { id: "points", header: t("p.plans.pid.board.story_points"), type: "number" },
  ]);

  const cards = $derived<KanbanCard[]>(
    (tasks ?? []).map((task) => ({
      id: task.pid,
      columnId: columnOf(plan, task.status, nameOf),
      title: task.title,
      // The title opens the task's page, where it is edited and linked to other tasks (NC-1 slice 3).
      href: localeHref(`/plans/${pid}/tasks/${task.pid}`),
      // A non-colour status: said in words, and announced with the card.
      flag:
        task.blocked_days !== null
          ? tn("p.plans.pid.board.blocked_calendar_day", task.blocked_days, { blocked_days: task.blocked_days })
          : undefined,
      values: { assignee: task.assignee_ref ?? t("p.plans.pid.board.unassigned"), points: task.points ?? null },
    })),
  );

  // A move is the PATCH board move; the board shows the card as pending, and if the service refuses it puts the card back
  // (and `onMoveError` says so). The reload then restores the stored truth either way.
  async function move(cardId: string, toColumn: string) {
    const to = states.find((c) => c.id === toColumn);
    if (!to) return;
    await ppm.moveTask(pid, cardId, to.state.key);
    void load();
  }

  const boardLabels = $derived({
    cardCount: (n: number) => t("p.kanban.card_count", { n }),
    moveButton: (card: KanbanCard) => t("p.kanban.move_button", { title: card.title }),
    moveMenuLabel: t("p.kanban.move_menu"),
    moveAnnouncement: (title: string, column: string) => t("p.kanban.moved", { title, column }),
    moveBlocked: (title: string, column: string) => t("p.taskboard.move_refused", { title, column }),
    overLimit: (n: number, limit: number) => t("p.taskboard.over_limit", { n, limit }),
    movePending: (title: string, column: string) => t("p.plans.pid.board.moving", { title, column }),
    moveFailed: (title: string, column: string) => t("p.plans.pid.board.move_failed", { title, column }),
    emptyColumn: () => t("p.plans.pid.board.empty_column"),
    search: t("p.plans.pid.board.search"),
    ...exportLabels(),
    searchAnnouncement,
    exportHeaders: { title: t("p.plans.pid.board.task"), column: t("p.plans.pid.board.status"), flag: t("p.plans.pid.flow.blocked") },
  });

  // A note or a task goes to the chosen sprint. Refused text comes back when that sprint is on the screen, never under another.
  const place = () => `${pid}/${selectedSprint}`;
  const refusedAt: Record<string, Array<() => void>> = {};
  function giveBack(at: string, restore: () => void) {
    if (at === place()) restore();
    else (refusedAt[at] ??= []).push(restore);
  }
  async function selectSprint(value: string) {
    selectedSprint = value;
    for (const restore of refusedAt[place()] ?? []) restore();
    delete refusedAt[place()];
    burndown = null;
    notes = [];
    if (value) await loadSprint(value);
    else loadSprintTurn += 1;
  }

  const burndownColumns = (total: number): DataGridColumn[] => [
    { id: "date", header: t("p.plans.pid.board.date"), rowHeader: true },
    { id: "remaining", header: t("p.plans.pid.board.remaining_of", { total_tasks: total }), align: "end" },
  ];
  type VRow = Velocity["sprints"][number];
  const velocityColumns: DataGridColumn[] = $derived([
    { id: "sprint", header: t("p.plans.pid.board.sprint"), rowHeader: true, accessor: (r) => rowOf<VRow>(r).sprint.name },
    { id: "tasks_done", header: t("p.plans.pid.board.tasks_done"), align: "end" },
    { id: "points_done", header: t("p.plans.pid.board.points_done"), align: "end" },
    { id: "unpointed_done", header: t("p.plans.pid.board.unpointed"), align: "end" },
  ]);
</script>

<svelte:head><title>{t("p.plans.pid.board.ppm", { t: t("ppm.common.board") })}</title></svelte:head>

<h1>{t("ppm.common.board")}</h1>
{#if error}<p class="banner" role="alert">{error}</p>{/if}
{#if shownOf}<p class="banner" role="status">{t("p.plans.pid.board.only_first_tasks", { shown: shownOf.shown, total: shownOf.total })}</p>{/if}

<form
  class="row"
  onsubmit={(event) => {
    event.preventDefault();
    if (!title.trim()) return;
    const body: CreateTaskBody = { title: title.trim() };
    if (selectedSprint) body.sprint_pid = selectedSprint;
    const parsedPoints = Number.parseInt(points, 10);
    if (!Number.isNaN(parsedPoints)) body.points = parsedPoints;
    const typed = { title, points };
    const at = place();
    title = "";
    points = "";
    void act(
      () => ppm.createTask(pid, body),
      () =>
        giveBack(at, () => {
          if (title === "" && points === "") ({ title, points } = typed);
        }),
    );
  }}
>
  <input bind:value={title} placeholder={t("p.plans.pid.board.new_task_title")} aria-label={t("p.plans.pid.board.new_task_title")} />
  <input
    bind:value={points}
    placeholder={t("p.plans.pid.board.pts")}
    aria-label={t("p.plans.pid.board.story_points")}
    class="points"
    inputmode="numeric"
  />
  <button class="button primary" type="submit">{t("p.plans.pid.board.add_task")}</button>
  <label>
    {t("p.plans.pid.board.sprint")}
    <select
      value={selectedSprint}
      onchange={(event) => void selectSprint(event.currentTarget.value)}
    >
      <option value="">{t("p.plans.pid.board.none")}</option>
      {#each sprints as sprint (sprint.pid)}
        <option value={sprint.pid}>{sprint.name}</option>
      {/each}
    </select>
  </label>
</form>

<PasteTasks {pid} onDone={() => void load()} />

<section class="live" aria-labelledby="live-h" data-testid="board-live">
  <h2 id="live-h">{t("p.live.heading")}</h2>
  <p class="small muted">{t("p.live.says")}</p>
  <p role="status">
    {t(LIVE_STATE_KEY[live])}{#if lastChange}{` ${t("p.live.last_change", { change: t(liveEventKey(lastChange.kind)), time: formatTime(lastChange.at) })}`}{/if}
  </p>
  {#if live === "off" || live === "stopped"}
    <button class="button" type="button" onclick={follow}>{t("p.live.follow")}</button>
  {:else}
    <button class="button" type="button" onclick={() => stopFollowing()}>{t("p.live.stop")}</button>
  {/if}
</section>

{#if tasks !== null}<BoardBulk {pid} {tasks} onchanged={() => void load()} />{/if}

{#if tasks !== null}
  {#if workflow === null}<p class="muted" data-testid="states-unread">{t("p.taskboard.states_unread")}</p>{/if}
  <div class="board-wrap" data-testid="task-board">
    <KanbanBoard
      label={t("ppm.common.board")}
      {columns}
      {cards}
      {fields}
      messages={boardLabels}
      exportFilename="tasks"
      showSearchLabel
      fieldLayout="compact"
      {canMove}
      onMove={move}
      onMoveError={() => (error = t("p.kanban.could_not_move"))}
    />
  </div>
{/if}

<h2>{t("p.plans.pid.board.sprints")}</h2>
<form
  class="row"
  onsubmit={(event) => {
    event.preventDefault();
    if (!sprintName.trim() || !sprintStart || !sprintEnd) return;
    const body = { name: sprintName.trim(), starts_on: sprintStart, ends_on: sprintEnd };
    const typed = sprintName;
    sprintName = "";
    void act(
      () => ppm.createSprint(pid, body),
      () => (sprintName ||= typed),
    );
  }}
>
  <input bind:value={sprintName} placeholder={t("p.plans.pid.board.sprint_name")} aria-label={t("p.plans.pid.board.sprint_name")} />
  <input type="date" bind:value={sprintStart} aria-label={t("p.plans.pid.board.sprint_start")} />
  <input type="date" bind:value={sprintEnd} aria-label={t("p.plans.pid.board.sprint_end")} />
  <button type="submit">{t("p.plans.pid.board.add_sprint")}</button>
</form>

{#if burndown}
  <h2>{t("p.plans.pid.board.burndown", { name: burndown.sprint.name })}</h2>
  <p class="muted">{t("p.live.burndown_says")}</p>
  <DataTable label={t("p.plans.pid.board.remaining_of", { total_tasks: burndown.total_tasks })} columns={burndownColumns(burndown.total_tasks)} rows={burndown.points} rowId={(r) => String(r.date)} sortable={false} testid="burndown" />
{/if}

{#if standup}
  <h2>{t("p.plans.pid.board.standup_last_24h")}</h2>
  <div data-testid="standup">
    <p>
      {t("p.plans.pid.board.created_moves_blocked_now", { length: standup.tasks_created.length, length2: standup.tasks_moved.length, length3: standup.blocked_now.length })}
    </p>
    {#if standup.truncated}
      <p class="small" role="note">{t("p.plans.pid.board.standup_cut", { n: formatInteger(standup.tasks_created.length + standup.tasks_moved.length) })}</p>
    {/if}
    {#if standup.blocked_now.length > 0}
      <ul>
        {#each standup.blocked_now as task (task.pid)}
          <li>{task.title} <span class="muted">{tn("p.plans.pid.board.blocked_calendar_day", task.blocked_days ?? 0, { blocked_days: task.blocked_days })}</span></li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}

{#if selectedSprint && tasks !== null}
  <SprintCeremonies sprintPid={selectedSprint} sprintName={sprints.find((s) => s.pid === selectedSprint)?.name ?? ""} {tasks} />
{/if}

{#if selectedSprint}
  <h2>{t("p.plans.pid.board.retro_feedback_notes")}</h2>
  <form
    class="row"
    onsubmit={(event) => {
      event.preventDefault();
      if (!noteBody.trim()) return;
      const body = { category: noteCategory, body: noteBody.trim() };
      const typed = { noteBody, noteCategory };
      const at = place();
      noteBody = "";
      void act(
        () => ppm.createNote(pid, selectedSprint, body),
        () =>
          giveBack(at, () => {
            if (noteBody === "") ({ noteBody, noteCategory } = typed);
          }),
      );
    }}
  >
    <select bind:value={noteCategory} aria-label={t("p.plans.pid.board.note_category")}>
      <option value="went_well">{t("p.plans.pid.board.went_well")}</option>
      <option value="improve">{t("p.plans.pid.board.improve")}</option>
      <option value="action">{t("p.plans.pid.board.action")}</option>
      <option value="feedback">{t("p.plans.pid.board.feedback")}</option>
    </select>
    <input bind:value={noteBody} placeholder={t("p.plans.pid.board.note")} aria-label={t("p.plans.pid.board.note_body")} />
    <button type="submit">{t("p.plans.pid.board.add_note")}</button>
  </form>
  <ul data-testid="sprint-notes">
    {#each notes as note (note.pid)}
      <li>
        <strong>{enumLabel("note_category", note.category)}</strong>: {note.body}
        {#if note.task_pid}
          <span class="muted">{t("p.plans.pid.board.task_created")}</span>
        {:else if note.category === "action" || note.category === "feedback"}
          <button
            onclick={() =>
              void act(() => ppm.convertNote(pid, selectedSprint, note.pid))}
          >
            {t("p.plans.pid.board.convert_to_task")}
          </button>
        {/if}
      </li>
    {:else}
      <li class="muted">{t("p.plans.pid.board.no_notes_for_this_sprint")}</li>
    {/each}
  </ul>
{/if}

{#if velocity && velocity.sprints.length > 0}
  <h2>{t("p.plans.pid.board.velocity")}</h2>
  <p class="muted">{t("p.live.velocity_says")}</p>
  <DataTable label={t("p.plans.pid.board.sprint")} columns={velocityColumns} rows={velocity.sprints} rowId={(r) => String(rowOf<{ sprint: { pid: string } }>(r).sprint.pid)} testid="velocity" />
{/if}

<style>
  .row { display: flex; gap: 0.75rem; align-items: end; flex-wrap: wrap; margin-bottom: 1rem; }
  .board-wrap { overflow-x: auto; margin-block: 1rem; }
  input.points { width: 4rem; }
</style>

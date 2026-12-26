<!--
  My kanban board (`/kanban`): the signed-in person's open tasks across every plan, on Lily's KanbanBoard, in one
  column for each state of the plans' own workflows (`src/lib/task-board-view.ts`). Plans that share a state share its
  column; where they differ, a column names its plans and a task moves only to a state of its own plan. A card moves by
  drag or by the card's "Move to" menu (never drag-only); a move PATCHes the task's status on its own plan. Open tasks only, so a task that is finished stays on the board for this visit and is
  gone on the next load.
-->
<script lang="ts">
  import ListStops from "#lib/components/ListStops.svelte";
  import { errorText } from "#lib/error-text.js";
  import { ApiError } from "#lib/api/client.js";
  import KanbanBoard from "@lilydesignsystem/svelte-kanban-board";
  import type { KanbanCard, KanbanColumn } from "@lilydesignsystem/svelte-kanban-board";
  import { i18n, t } from "#lib/i18n.svelte.js";
  import { stateName } from "#lib/plan-readings-view.js";
  import { boardColumns, byMeaning, columnOf, mayMove, statesDiffer, type BoardColumn, type BoardPlan } from "#lib/task-board-view.js";
  import type { TaskState } from "#lib/task-state.js";
  import { formatDate } from "#lib/locale-format.js";
  import { onMount } from "svelte";
  import { PpmClient, MY_WORK_BUCKETS, type MyTask } from "#lib/api/ppm.js";

  const ppm = PpmClient.withFetch();

  let tasks = $state<MyTask[] | null>(null);
  let plans = $state<BoardPlan[]>([]);
  let omitted = $state(0);
  let cut = $state(false);
  let error = $state<string | null>(null);
  let notice = $state<string | null>(null);

  async function load() {
    try {
      const tz = Intl.DateTimeFormat().resolvedOptions().timeZone || "UTC";
      const work = await ppm.myTasks(tz);
      const mine = MY_WORK_BUCKETS.flatMap((b) => work.buckets[b] ?? []).filter((x, i, all) => all.findIndex((y) => y.pid === x.pid) === i);
      const names = new Map(mine.map((x) => [x.plan_pid, x.plan_name]));
      plans = await Promise.all(
        [...names].map(async ([pid, name]) => ({ pid, name, workflow: await ppm.planWorkflow(pid).catch(() => null) })),
      );
      tasks = mine;
      omitted = work.omitted_unreadable;
      cut = work.truncated;
      error = null;
    } catch (err) {
      error = err instanceof ApiError && err.status === 401 ? t("p.kanban.sign_in") : errorText(err, "p.kanban.could_not_load");
    }
  }
  onMount(() => void load());

  const nameOf = (state: TaskState) => stateName(state, i18n.locale, t);
  const planOf = (task: MyTask): BoardPlan => plans.find((p) => p.pid === task.plan_pid) ?? { pid: task.plan_pid, name: task.plan_name, workflow: null };
  const states = $derived(byMeaning(boardColumns(plans, tasks ?? [], nameOf)));
  const differ = $derived(statesDiffer(plans, states));
  /** Which plans have the state, when not all of them do; or that none of them has it. */
  function flagOf({ plans: having }: BoardColumn): string | undefined {
    if (having.length === 0) return plans.length > 0 ? t("p.taskboard.not_in_workflow") : undefined;
    if (having.length === plans.length) return undefined;
    return having.length <= 3 ? having.map((p) => p.name).join(" · ") : t("p.kanban.in_plans", { n: having.length });
  }
  const columns = $derived<KanbanColumn[]>(states.map((c) => ({ id: c.id, title: c.title, flag: flagOf(c) })));
  const cards = $derived<KanbanCard[]>(
    (tasks ?? []).map((x) => ({
      id: x.pid,
      columnId: columnOf(planOf(x), x.status, nameOf),
      title: [x.title, x.plan_name, x.due_date ? t("p.kanban.due", { date: formatDate(x.due_date) }) : null, x.points != null ? t("p.kanban.points", { n: x.points }) : null]
        .filter(Boolean)
        .join(" · "),
    })),
  );

  function canMove(card: KanbanCard, to: KanbanColumn): boolean {
    const task = tasks?.find((x) => x.pid === card.id);
    const column = states.find((c) => c.id === to.id);
    return !!task && !!column && mayMove(planOf(task), task.status, column);
  }

  async function move(cardId: string, toColumn: string) {
    const task = tasks?.find((x) => x.pid === cardId);
    const to = states.find((c) => c.id === toColumn)?.state.key;
    if (!task || !to || task.status === to) return;
    const before = task.status;
    task.status = to;
    notice = null;
    try {
      await ppm.moveTask(task.plan_pid, task.pid, to);
    } catch {
      task.status = before;
      notice = t("p.kanban.could_not_move");
    }
  }
</script>

<svelte:head><title>{t("p.kanban.title")}</title></svelte:head>

<h1>{t("p.kanban.h1")}</h1>
<p class="lede">{t("p.kanban.lede")}</p>
{#if error}<p class="banner error" role="alert">{error}</p>{/if}
{#if notice}<p class="banner error" role="alert">{notice}</p>{/if}
{#if !tasks && !error}<p class="muted">{t("p.kanban.loading")}</p>{/if}

{#if tasks}
  {#if omitted > 0}<p class="muted">{t("p.kanban.hidden", { n: omitted })}</p>{/if}
  {#if tasks.length === 0}<p>{t("p.kanban.none")}</p>{/if}
  {#if cut}<ListStops at={tasks.length} />{/if}
  {#if plans.some((p) => p.workflow === null)}<p class="muted" data-testid="states-unread">{t("p.taskboard.states_unread")}</p>{/if}
  {#if differ}<p class="muted" data-testid="states-differ">{t("p.kanban.states_differ")}</p>{/if}
  <div class="board">
    <KanbanBoard
      label={t("p.kanban.board_label")}
      {columns}
      {cards}
      {canMove}
      onMove={(id: string, to: string) => void move(id, to)}
      messages={{
        cardCount: (n: number) => t("p.kanban.card_count", { n }),
        moveButton: (card: KanbanCard) => t("p.kanban.move_button", { title: card.title }),
        moveMenuLabel: t("p.kanban.move_menu"),
        moveBlocked: (title: string, column: string) => t("p.taskboard.move_refused", { title, column }),
        moveAnnouncement: (title: string, column: string) => t("p.kanban.moved", { title, column }),
      }}
    />
  </div>
{/if}

<style>
  .board { overflow-x: auto; margin-block: 1rem; }
</style>

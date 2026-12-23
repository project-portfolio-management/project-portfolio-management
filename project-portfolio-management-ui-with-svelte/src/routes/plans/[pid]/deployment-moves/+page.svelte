<!--
  Deployment moves (`/plans/[pid]/deployment-moves`, EX-5): requests to move a task's start, the knock-on on
  other tasks and, for a reader with finance access, its labour cost, and the approver's decision. Nothing moves until it is approved.
-->
<script lang="ts">
  import { labourUnknown, leftOutTexts } from "#lib/whatif-view.js";
  import ListStops from "#lib/components/ListStops.svelte";
  import { tasksStopAt } from "#lib/list-stops.js";
  import { rowOf } from "#lib/row-of.js";
  import { errorText } from "#lib/error-text.js";
  import { t, tDynamic } from "#lib/i18n.svelte.js";
  import { arrow, formatDate } from "#lib/locale-format.js";
  import { signedMoney } from "#lib/money.js";
  import { isFinished } from "#lib/task-state.js";
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { PpmClient, type DeploymentMoves, type DeploymentMove, type Task } from "#lib/api/ppm.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridCellContext, DataGridColumn } from "@lilydesignsystem/svelte-data-grid";

  const ppm = PpmClient.withFetch();
  const pid = $derived(page.params.pid ?? "");
  let data = $state<DeploymentMoves | null>(null);
  let tasks = $state<Task[]>([]);
  let tasksCut = $state<number | null>(null);
  let error = $state<string | null>(null);
  let busy = $state(false);
  let form = $state({ task_pid: "", new_start: "", reason: "", approver_ref: "" });
  let why = $state<Record<string, string>>({});

  // Only the latest of overlapping reads may show (AU-181).
  let loadTurn = 0;
  async function load() {
    const mine = ++loadTurn;
    try {
      const answer = await ppm.deploymentMoves(pid);
      if (mine !== loadTurn) return;
      data = answer;
      // Finished is what the plan's own states say it is; without them, the built-in ones.
      const [answer2, workflow] = await Promise.all([ppm.listTasks(pid), ppm.planWorkflow(pid).catch(() => null)]);
      if (mine !== loadTurn) return;
      tasks = answer2.tasks.filter((x) => !isFinished(workflow, x.status));
      tasksCut = tasksStopAt(answer2);
      if (!form.task_pid && tasks[0]) form.task_pid = tasks[0].pid;
      error = null;
    } catch (err) {
      if (mine !== loadTurn) return;
      error = errorText(err, "p.moves.could_not_load");
    }
  }
  onMount(() => void load());

  async function run(job: () => Promise<unknown>) {
    busy = true;
    try {
      await job();
      await load();
    } catch (err) {
      error = errorText(err, "p.moves.could_not_save");
    } finally {
      busy = false;
    }
  }
  const request = () =>
    run(() => ppm.requestDeploymentMove(pid, {
      task_pid: form.task_pid, new_start: form.new_start, reason: form.reason.trim(),
      ...(form.approver_ref.trim() ? { approver_ref: form.approver_ref.trim() } : {}),
    }));
  const decide = (mp: string, d: "approve" | "refuse") => run(() => ppm.decideDeploymentMove(pid, mp, d, (why[mp] ?? "").trim()));
  const cost = (c: { currency: string; delta_minor: number }[] | undefined) =>
    c && c.length ? c.map((x) => signedMoney(x.delta_minor, x.currency)).join(", ") : t("p.moves.no_cost");
  /** What else moves, and what that costs for a reader who may see costs (SA-5). Work nobody could price is said, never "no change". */
  const knockOn = (m: DeploymentMove) => {
    const n = m.knock_on.length;
    if (data?.cost_available === false) return t("p.moves.knock_only", { n });
    const said = labourUnknown(m.knock_on_cost) ? t("p.moves.cost_unknown") : cost(m.knock_on_cost.labour);
    return [t("p.moves.knock", { n, cost: said }), ...leftOutTexts(m.knock_on_cost)].join(" ");
  };
  /** What one person's requests cost together. The service adds only what could be priced, so the moves say whether that is all. */
  const requesterRow = (r: DeploymentMoves["cost_by_requester"][number]) => {
    const partial = (data?.moves ?? []).some((m) => (m.requested_by ?? "") === r.requested_by && leftOutTexts(m.knock_on_cost).length > 0);
    const row = (said: string) => t("p.moves.requester_row", { who: r.requested_by, n: r.requests, cost: said });
    if (!partial) return row(cost(r.knock_on_labour));
    return r.knock_on_labour.every((l) => !l.delta_minor)
      ? row(t("p.moves.cost_unknown"))
      : `${row(cost(r.knock_on_labour))} ${t("p.moves.requester_partial")}`;
  };
  const title = (taskPid: string) => tasks.find((x) => x.pid === taskPid)?.title ?? taskPid;
  const columns: DataGridColumn[] = $derived([
    { id: "task_pid", header: t("p.moves.col_task"), rowHeader: true, format: (v) => title(String(v)) },
    { id: "to_start", header: t("p.moves.col_dates"), format: (v, r) => `${formatDate(String(r.from_start))} ${arrow()} ${formatDate(String(v))}` },
    { id: "reason", header: t("p.moves.col_reason") },
    { id: "requested_by", header: t("p.moves.col_by"), format: (v) => (v ? String(v) : "") },
    { id: "approver_ref", header: t("p.moves.col_approver") },
    { id: "status", header: t("p.moves.col_status"), format: (v) => tDynamic(`p.moves.status_${v}`), cell: statusCell, cellClass: (c) => ({ approved: "cell-green", refused: "cell-red", requested: "cell-amber" })[String(c.value)] ?? "" },
    { id: "knock_on", header: t("p.moves.col_knock"), sortable: false, format: (_v, r) => knockOn(rowOf<DeploymentMove>(r)) },
    { id: "pid", header: t("p.moves.col_act"), sortable: false, cell: decideCell },
  ]);
</script>

{#snippet statusCell({ value, formatted, row }: DataGridCellContext)}
  {@const m = rowOf<DeploymentMove>(row)}
  <span aria-hidden="true">{value === "approved" ? "●" : value === "refused" ? "✖" : "◆"}</span> {formatted}
  {#if m.decided_on}<br /><small>{t("p.moves.decided", { by: m.decided_by ?? "", on: formatDate(m.decided_on), why: m.decision_reason ?? "" })}</small>{/if}
{/snippet}

{#snippet decideCell({ row }: DataGridCellContext)}
  {@const m = rowOf<DeploymentMove>(row)}
  {#if m.status === "requested"}
    <label>{t("p.moves.decision_reason")} <input bind:value={why[m.pid]} maxlength="500" /></label>
    <button class="button" type="button" disabled={busy} aria-label={t("p.moves.approve_for", { name: title(m.task_pid) })} onclick={() => void decide(m.pid, "approve")}>{t("p.moves.approve")}</button>
    <button class="button" type="button" disabled={busy} aria-label={t("p.moves.refuse_for", { name: title(m.task_pid) })} onclick={() => void decide(m.pid, "refuse")}>{t("p.moves.refuse")}</button>
  {/if}
{/snippet}

<svelte:head><title>{t("p.moves.title")}</title></svelte:head>

<h1>{t("p.moves.h1")}</h1>
<p class="lede">{t("p.moves.lede")}</p>
{#if error}<p class="banner error" role="alert">{error}</p>{/if}
{#if !data && !error}<p class="muted">{t("p.moves.loading")}</p>{/if}

{#if data}
  <section aria-labelledby="mv-req">
    <h2 id="mv-req">{t("p.moves.request_h2")}</h2>
    <form onsubmit={(e) => { e.preventDefault(); if (form.task_pid && form.new_start && form.reason.trim()) void request(); }}>
      <label>{t("p.moves.task")}
        <select bind:value={form.task_pid}>{#each tasks as x (x.pid)}<option value={x.pid}>{x.title}</option>{/each}</select>
      </label>
      <ListStops at={tasksCut} />
      <label>{t("p.moves.new_start")} <input type="date" bind:value={form.new_start} required /></label>
      <label>{t("p.moves.reason")} <input bind:value={form.reason} required maxlength="500" /></label>
      <label>{t("p.moves.approver")} <input bind:value={form.approver_ref} maxlength="200" /></label>
      <button class="button" type="submit" disabled={busy || !form.task_pid || !form.new_start || !form.reason.trim()}>{t("p.moves.request")}</button>
    </form>
  </section>

  {#if data.moves.length === 0}
    <p>{t("p.moves.none")}</p>
  {:else}
    <DataTable label={t("p.moves.h1")} {columns} rows={data.moves} rowId={(r) => String(r.pid)} />
    {#if data.cost_available === false}
      <p class="muted">{t("l.whatif_view.cost_impact_is_finance_data")}</p>
    {:else if data.cost_by_requester.length > 0}
      <h2>{t("p.moves.by_requester_h2")}</h2>
      <ul>
        {#each data.cost_by_requester as r (r.requested_by)}
          <li>{requesterRow(r)}</li>
        {/each}
      </ul>
    {/if}
  {/if}
{/if}

<style>
  form { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: end; }
</style>

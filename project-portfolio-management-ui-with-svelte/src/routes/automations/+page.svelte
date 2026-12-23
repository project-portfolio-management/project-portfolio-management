<!--
  Workflow automation + set and forget (`/automations`): the rules that
  fire as work crosses the Kanban board, the honest log of what each
  firing actually did, and the deadline queue that runs itself.

  Three things this page deliberately shows rather than hides: a rule's
  on/off state (disabling keeps the rule and its history), every run
  including the skipped and failed ones, and whether a sweep hit its
  per-run cap.
-->
<script lang="ts">
  import ServiceText from "#lib/components/ServiceText.svelte";
  import { runDetail } from "#lib/automation-run-view.js";
  import { rowOf } from "#lib/row-of.js";
  import { errorText } from "#lib/error-text.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridCellContext, DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import { t } from "#lib/i18n.svelte.js";
  import { enumLabel } from "#lib/enum-labels.js";
  import { onMount } from "svelte";
  import { rebased } from "#lib/rebase.js";
  import {
    CapabilityClient,
    type ActionKind,
    type Automation,
    type AutomationRun,
    type ScheduledAction,
    type TriggerKind,
  } from "#lib/api/capabilities.js";

  const api = CapabilityClient.withFetch();
  let automations = $state<Automation[]>([]);
  let runs = $state<AutomationRun[]>([]);
  let scheduled = $state<ScheduledAction[]>([]);
  // Whether more rows follow each first page (the service's `Link:
  // rel="next"`). Shown so an operator can tell a short list from a first
  // page of a long one (agents/restful.md).
  let automationsMore = $state(false);
  let runsMore = $state(false);
  let scheduledMore = $state(false);
  let error = $state<string | null>(null);
  let notice = $state<string | null>(null);

  const TASK_STATUSES = ["todo", "in_progress", "in_review", "done", "blocked"];

  // Rule form.
  let name = $state("");
  let planPid = $state("");
  let triggerKind = $state<TriggerKind>("task_moved");
  let fromStatus = $state("");
  let toStatus = $state("");
  let actionKind = $state<ActionKind>("assign");
  let assigneeRef = $state("");
  let label = $state("");
  let recipientRef = $state("");
  let message = $state("");
  let scheduledKind = $state<"notify" | "expire_review">("notify");
  let inDays = $state(7);
  let taskStatus = $state("in_review");

  function actionValue(): Record<string, unknown> {
    switch (actionKind) {
      case "assign":
        return { assignee_ref: assigneeRef.trim() };
      case "add_label":
        return { label: label.trim() };
      case "notify":
        return {
          recipient_ref: recipientRef.trim(),
          message: message.trim() || undefined,
        };
      case "schedule_action":
        return {
          action_kind: scheduledKind,
          in_days: Number(inDays),
          recipient_ref: recipientRef.trim() || undefined,
          message: message.trim() || undefined,
        };
      case "set_task_status":
        return { status: taskStatus };
    }
  }

  // Only the latest of overlapping reads may show (AU-181).
  let refreshTurn = 0;
  async function refresh() {
    const mine = ++refreshTurn;
    try {
      const [automationsPage, runsPage, scheduledPage] = await Promise.all([
        api.listAutomationsPage(),
        api.runsPage(),
        api.listScheduledPage({ status: "pending" }),
      ]);
      if (mine !== refreshTurn) return;
      automations = automationsPage.items;
      automationsMore = automationsPage.more;
      runs = runsPage.items;
      runsMore = runsPage.more;
      scheduled = scheduledPage.items;
      scheduledMore = scheduledPage.more;
      error = null;
    } catch (err) {
      if (mine !== refreshTurn) return;
      error = errorText(err, "p.automations.could_not_load_automations");
    }
  }

  async function create(event: SubmitEvent) {
    event.preventDefault();
    const sent = { name };
    try {
      await api.createAutomation({
        plan_pid: planPid.trim() || undefined,
        name: name.trim(),
        trigger_kind: triggerKind,
        from_status: triggerKind === "task_moved" && fromStatus ? fromStatus : undefined,
        to_status: triggerKind === "task_moved" && toStatus ? toStatus : undefined,
        actions: [{ kind: actionKind, value: actionValue() }],
      });
      notice = t("p.automations.rule_saved_it_fires_from");
      error = null;
      name = rebased(sent.name, name, "");
      await refresh();
    } catch (err) {
      notice = null;
      error = errorText(err, "p.automations.could_not_save_the_rule");
    }
  }

  async function act(run: () => Promise<unknown>) {
    try {
      await run();
      error = null;
      await refresh();
    } catch (err) {
      error = errorText(err, "p.automations.that_action_was_refused");
    }
  }

  async function sweep() {
    try {
      const result = await api.sweep();
      notice = t("p.automations.swept_fired_already_claimed", { fired: result.fired, skipped_already_claimed: result.skipped_already_claimed, v: result.capped ? t("p.automations.capped_at_run_again_for", { cap: result.cap }) : "" });
      error = null;
      await refresh();
    } catch (err) {
      notice = null;
      error = errorText(err, "p.automations.the_sweep_failed");
    }
  }

  onMount(refresh);

  type Rule = Automation;
  const statusWord = (s: string | null) => (s ? enumLabel("task_status", s) : t("p.automations.any"));
  const ruleColumns: DataGridColumn[] = $derived([
    { id: "name", header: t("p.automations.name_2"), rowHeader: true },
    { id: "plan_pid", header: t("p.automations.scope"), format: (v) => (v ? `${String(v).slice(0, 8)}…` : t("p.automations.every_plan")) },
    { id: "trigger", header: t("p.automations.trigger_2"), accessor: (r) => { const x = rowOf<Rule>(r); return `${enumLabel("trigger_kind", x.trigger_kind)}${x.from_status || x.to_status ? ` (${statusWord(x.from_status)} → ${statusWord(x.to_status)})` : ""}`; } },
    { id: "actions", header: t("p.automations.action_2"), accessor: (r) => rowOf<Rule>(r).actions.map((a) => enumLabel("action_kind", a.kind)).join(", ") },
    { id: "enabled", header: t("p.automations.state"), format: (v) => (v ? t("p.automations.on") : t("p.automations.off")) },
    { id: "pid", header: "", sortable: false, cell: ruleActions },
  ]);
  const scheduledColumns: DataGridColumn[] = $derived([
    { id: "subject", header: t("p.automations.subject"), rowHeader: true, accessor: (r) => `${enumLabel("subject", rowOf<ScheduledAction>(r).subject_kind)} ${rowOf<ScheduledAction>(r).subject_pid.slice(0, 8)}…` },
    { id: "action_kind", header: t("p.automations.action_2"), format: (v) => enumLabel("action_kind", v) },
    { id: "due_at", header: t("p.automations.due") },
    { id: "source", header: t("p.automations.source"), accessor: (r) => (rowOf<ScheduledAction>(r).source_automation_pid ? t("p.automations.automation") : t("p.automations.operator")) },
    { id: "pid", header: "", sortable: false, cell: scheduledActions },
  ]);
  const runColumns: DataGridColumn[] = $derived([
    { id: "created_at", header: t("p.automations.when"), rowHeader: true },
    { id: "subject", header: t("p.automations.subject"), accessor: (r) => `${enumLabel("subject", rowOf<AutomationRun>(r).subject_kind)} ${rowOf<AutomationRun>(r).subject_pid.slice(0, 8)}…` },
    { id: "outcome", header: t("p.automations.outcome"), format: (v) => enumLabel("run_outcome", v), cellClass: (c) => (c.value === "failed" ? "cell-red" : "") },
    { id: "detail", header: t("p.automations.detail"), sortable: false, accessor: (r) => runDetail(rowOf<AutomationRun>(r).detail).text, cell: runDetailCell },
  ]);
</script>

{#snippet runDetailCell({ row }: DataGridCellContext)}
  {@const said = runDetail(rowOf<AutomationRun>(row).detail)}
  {#if said.fromService}<ServiceText text={said.text} />{:else}{said.text}{/if}
{/snippet}

{#snippet ruleActions({ row }: DataGridCellContext)}
  {@const rule = rowOf<Rule>(row)}
  <button class="button small" type="button" onclick={() => act(() => api.setAutomationEnabled(rule.pid, !rule.enabled))}>{rule.enabled ? t("p.automations.disable") : t("p.automations.enable")}</button>
  <button class="button small" type="button" onclick={() => act(() => api.deleteAutomation(rule.pid))}>{t("p.automations.delete")}</button>
{/snippet}

{#snippet scheduledActions({ row }: DataGridCellContext)}
  <button class="button small" type="button" onclick={() => act(() => api.cancelScheduled(String(row.pid)))}>{t("p.automations.cancel")}</button>
{/snippet}


<svelte:head><title>{t("p.automations.automations_ppm")}</title></svelte:head>

<h1>{t("p.automations.workflow_automation")}</h1>
<p class="small muted">
  {t("p.automations.configure_a_rule_once_as")}
</p>

{#if error}<p class="banner" role="alert">{error}</p>{/if}
{#if notice}<p class="small">{notice}</p>{/if}

<form class="grid" onsubmit={create}>
  <label class="small">{t("p.automations.name")} <input bind:value={name} required /></label>
  <label class="small">
    {t("p.automations.plan_pid")}
    <input bind:value={planPid} placeholder={t("p.automations.blank_every_plan")} />
  </label>
  <label class="small">
    {t("p.automations.trigger")}
    <select bind:value={triggerKind}>
      <option value="task_moved">{t("p.automations.task_moved")}</option>
      <option value="review_submitted">{t("p.automations.review_submitted")}</option>
      <option value="plan_stage_changed">{t("p.automations.plan_stage_changed")}</option>
    </select>
  </label>
  {#if triggerKind === "task_moved"}
    <label class="small">
      {t("p.automations.from")}
      <select bind:value={fromStatus}>
        <option value="">{t("p.automations.any")}</option>
        {#each TASK_STATUSES as status (status)}<option value={status}>{enumLabel("task_status", status)}</option>{/each}
      </select>
    </label>
    <label class="small">
      {t("p.automations.to")}
      <select bind:value={toStatus}>
        <option value="">{t("p.automations.any")}</option>
        {#each TASK_STATUSES as status (status)}<option value={status}>{enumLabel("task_status", status)}</option>{/each}
      </select>
    </label>
  {/if}
  <label class="small">
    {t("p.automations.action")}
    <select bind:value={actionKind}>
      <option value="assign">{t("p.automations.assign")}</option>
      <option value="add_label">{t("p.automations.add_label")}</option>
      <option value="notify">{t("p.automations.notify")}</option>
      <option value="schedule_action">{t("p.automations.schedule_action")}</option>
      <option value="set_task_status">{t("p.automations.set_task_status")}</option>
    </select>
  </label>
  {#if actionKind === "assign"}
    <label class="small">
      {t("p.automations.assignee")}
      <input bind:value={assigneeRef} placeholder={t("p.automations.person_uuid")} required />
    </label>
  {:else if actionKind === "add_label"}
    <label class="small">{t("p.automations.label")} <input bind:value={label} required /></label>
  {:else if actionKind === "notify"}
    <label class="small">
      {t("p.automations.recipient")}
      <input bind:value={recipientRef} placeholder={t("p.automations.person_uuid")} required />
    </label>
    <label class="small">{t("p.automations.message")} <input bind:value={message} /></label>
  {:else if actionKind === "schedule_action"}
    <label class="small">
      {t("p.automations.then")}
      <select bind:value={scheduledKind}>
        <option value="notify">{t("p.automations.notify")}</option>
        <option value="expire_review">{t("p.automations.expire_review")}</option>
      </select>
    </label>
    <label class="small">
      {t("p.automations.in_calendar_days")} <input type="number" min="1" max="365" required bind:value={inDays} />
    </label>
    <label class="small">
      {t("p.automations.recipient")}
      <input bind:value={recipientRef} placeholder={t("p.automations.person_uuid")} />
    </label>
  {:else if actionKind === "set_task_status"}
    <label class="small">
      {t("p.automations.status")}
      <select bind:value={taskStatus}>
        {#each TASK_STATUSES as status (status)}<option value={status}>{enumLabel("task_status", status)}</option>{/each}
      </select>
    </label>
  {/if}
  <button class="button small primary" type="submit">{t("p.automations.save_rule")}</button>
</form>

<h2>{t("p.automations.rules")}</h2>
{#if automations.length > 0}
  <p class="count">
    {`${automations.length}${automationsMore ? "+" : ""}`}
  </p>
{/if}
<DataTable label={t("p.automations.name_2")} columns={ruleColumns} rows={automations} rowId={(r) => String(r.pid)} />
{#if automations.length === 0}<p class="small muted">{t("p.automations.no_rules_configured")}</p>{/if}

<h2>{t("p.automations.set_and_forget")}</h2>
<div class="row">
  <button class="button small" type="button" onclick={sweep}>{t("p.automations.sweep_due_actions")}</button>
  <span class="small muted">
    {t("p.automations.claim_based_so_a_deadline")}
  </span>
</div>
{#if scheduled.length > 0}
  <p class="count">
    {`${scheduled.length}${scheduledMore ? "+" : ""}`}
  </p>
{/if}
<DataTable label={t("p.automations.subject")} columns={scheduledColumns} rows={scheduled} rowId={(r) => String(r.pid)} />
{#if scheduled.length === 0}<p class="small muted">{t("p.automations.nothing_pending")}</p>{/if}

<h2>{t("p.automations.runs")}</h2>
{#if runs.length > 0}
  <p class="count">
    {`${runs.length}${runsMore ? "+" : ""}`}
  </p>
{/if}
<DataTable label={t("p.automations.when")} columns={runColumns} rows={runs} rowId={(r) => String(r.pid)} pageSize={50} searchable />
{#if runs.length === 0}<p class="small muted">{t("p.automations.nothing_has_fired_yet")}</p>{/if}

<style>
  .grid {
    display: flex;
    gap: 0.5rem;
    flex-wrap: wrap;
    align-items: flex-end;
    margin: 0.8rem 0;
  }
  .row { display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center; margin: 0.8rem 0; }

  /* The row count: the rows shown, with a "+" when more follow, so a first page of a long list cannot be
     mistaken for a short list. There is no total: the service sends none, as it would count rows the caller may
     not see. */
  .count {
    margin: 0 0 0.3rem;
    opacity: 0.75;
    font-variant-numeric: tabular-nums;
    font-size: 0.85rem;
  }
</style>

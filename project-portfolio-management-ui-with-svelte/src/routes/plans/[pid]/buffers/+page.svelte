<!--
  Buffer management (`/plans/[pid]/buffers`, CC-6). Freeze the chain and buffers as planned, then read each
  buffer against the live schedule: a fever chart per buffer (zone as a word, a shape and a colour) with a
  table that gives the same figures, an alert naming the chain of any buffer in the red, the recovery
  actions people agreed (recorded, closed once), and a history of snapshots. The service reports; a
  person decides.
-->
<script lang="ts">
  import { latestRequest } from "#lib/resource.svelte.js";
  import { rowOf } from "#lib/row-of.js";
  import { errorText } from "#lib/error-text.js";
  import { t, tDynamic, localeHref } from "#lib/i18n.svelte.js";
  import { formatDate } from "#lib/locale-format.js";
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { PpmClient, type BufferManagement, type BufferReading, type RecoveryAction } from "#lib/api/ppm.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridCellContext, DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import FeverChart from "#lib/components/FeverChart.svelte";
  import { noPointWhy, zoneLook } from "#lib/chain-view.js";
  import { personText } from "#lib/scheduling-view.js";
  import { rebased } from "#lib/rebase.js";

  const ppm = PpmClient.withFetch();
  const pid = $derived(page.params.pid ?? "");
  let data = $state<BufferManagement | null>(null);
  let error = $state<string | null>(null);
  let busy = $state(false);
  let confirmFreeze = $state(false);
  let form = $state({ buffer_key: "", action: "", owner_ref: "", due_date: "" });

  const loadTurn = latestRequest();
  async function load() {
    const mine = loadTurn.begin();
    try {
      const answer = await ppm.bufferManagement(pid);
      if (!mine()) return;
      data = answer;
      error = null;
      if (!form.buffer_key && data.readings?.[0]) form.buffer_key = data.readings[0].key;
    } catch (err) {
      if (!mine()) return;
      error = errorText(err, "p.critical_chain.could_not_load_buffers");
    }
  }
  onMount(() => void load());

  async function run(fn: () => Promise<unknown>) {
    busy = true;
    try {
      await fn();
      await load();
    } catch (err) {
      error = errorText(err, "p.critical_chain.could_not_save");
    } finally {
      busy = false;
    }
  }

  const label = (r: BufferReading): string =>
    r.kind === "project" ? t("p.critical_chain.project_label") : t("p.critical_chain.feeding_label", { chain: r.chain.join(" → ") });
  const labelOf = $derived(new Map((data?.readings ?? []).map((r) => [r.key, label(r)])));
  const statusText = (s: string): string =>
    s === "done" ? t("p.critical_chain.status_done") : s === "dropped" ? t("p.critical_chain.status_dropped") : t("p.critical_chain.status_open");
  const pct = (n: number | undefined | null): string => (n === undefined || n === null ? "" : String(Math.round(n)));

  async function add(e: SubmitEvent) {
    e.preventDefault();
    const sent = { action: form.action, due_date: form.due_date };
    await run(async () => {
      await ppm.addRecoveryAction(pid, {
        buffer_key: form.buffer_key,
        action: form.action.trim(),
        owner_ref: form.owner_ref.trim(),
        due_date: form.due_date || undefined,
      });
      form.action = rebased(sent.action, form.action, "");
      form.due_date = rebased(sent.due_date, form.due_date, "");
    });
  }

  type Snap = NonNullable<BufferManagement["snapshots"]>[number];
  type Action = RecoveryAction;
  const tone = (z: unknown) => `cell-${zoneLook(z as never).tone}`;
  const readingColumns: DataGridColumn[] = $derived([
    { id: "key", header: t("p.critical_chain.col_buffer_name"), rowHeader: true, accessor: (r) => label(rowOf<BufferReading>(r)) },
    { id: "buffer_days", header: t("p.critical_chain.col_size"), align: "end", format: (v) => (v === null || v === undefined ? "" : String(v)) },
    { id: "done", header: t("p.critical_chain.col_done"), align: "end", accessor: (r) => rowOf<BufferReading>(r).point?.chain_completed_pct ?? null, format: (v) => (v === null ? "" : pct(Number(v))) },
    { id: "used", header: t("p.critical_chain.col_used"), align: "end", accessor: (r) => rowOf<BufferReading>(r).point?.buffer_consumed_pct ?? null, format: (v) => (v === null ? "" : pct(Number(v))) },
    { id: "slip_days", header: t("p.critical_chain.col_slip"), align: "end", format: (v) => (v === null || v === undefined ? "" : String(v)) },
    { id: "zone", header: t("p.critical_chain.col_zone"), accessor: (r) => rowOf<BufferReading>(r).point?.zone ?? null, cell: zoneCell, cellClass: (c) => tone(c.value) },
  ]);
  const actionColumns: DataGridColumn[] = $derived([
    { id: "buffer_key", header: t("p.critical_chain.col_buffer_name"), rowHeader: true, format: (v) => labelOf.get(String(v)) ?? String(v) },
    { id: "action", header: t("p.critical_chain.col_action") },
    { id: "owner", header: t("p.critical_chain.col_owner"), accessor: (r) => { const a = rowOf<Action>(r); return a.owner_ref ?? (a.owner ? `${personText({ person: a.owner })} ${t("p.critical_chain.hidden")}` : ""); } },
    { id: "due_date", header: t("p.critical_chain.col_due"), format: (v) => (v ? formatDate(String(v)) : "") },
    { id: "status", header: t("p.critical_chain.col_status"), format: (v) => statusText(String(v) as Action["status"]), cell: statusCell },
  ]);
  const snapColumns: DataGridColumn[] = $derived([
    { id: "taken_on", header: t("p.critical_chain.col_snap_date"), rowHeader: true, cell: snapDateCell, format: (v) => formatDate(String(v)) },
    ...(data?.readings ?? []).map((r): DataGridColumn => ({
      id: `z-${r.key}`, header: label(r), accessor: (row) => (rowOf<Snap>(row).zones[r.key] ?? null), cell: snapZoneCell, cellClass: (c) => tone(c.value),
    })),
  ]);
</script>

<svelte:head><title>{t("p.critical_chain.buffers_ppm")}</title></svelte:head>

<h1>{t("p.critical_chain.buffers_h1")}</h1>
<p class="lede">{t("p.critical_chain.buffers_lede2")}</p>
<p class="small">
  <a href={localeHref(`/plans/${pid}`)}>{t("p.critical_chain.link_plan")}</a> ·
  <a href={localeHref(`/plans/${pid}/critical-chain`)}>{t("p.critical_chain.link_chain")}</a>
</p>
<p class="banner" role="note">{t("p.critical_chain.advice")}</p>
{#if error}<p class="banner error" role="alert">{error}</p>{/if}
{#if !data && !error}<p class="muted">{t("p.critical_chain.loading")}</p>{/if}

{#if data?.state === "no_buffer_plan"}
  <p>{t("p.critical_chain.no_plan")}</p>
  <form onsubmit={(e) => { e.preventDefault(); void run(() => ppm.freezeBufferPlan(pid)); }}>
    <label class="check"><input type="checkbox" bind:checked={confirmFreeze} /> {t("p.critical_chain.freeze_confirm")}</label>
    <button class="button" type="submit" disabled={!confirmFreeze || busy}>{t("p.critical_chain.freeze_button")}</button>
  </form>
{/if}

{#if data?.state === "readings" && data.readings && data.lines}
  {#if data.truncated}
    <p class="banner" role="note">{t("l.scheduling_view.the_search_stopped_at_its")}</p>
  {/if}
  <p class="small muted">{t("p.critical_chain.frozen_on", { date: formatDate(data.buffer_plan?.taken_on) })}</p>

  <section aria-labelledby="bm-alerts">
    <h2 id="bm-alerts">{t("p.critical_chain.alerts_h2")}</h2>
    {#if (data.alerts ?? []).length === 0}
      <p>{t("p.critical_chain.alerts_none")}</p>
    {:else}
      {#each data.alerts ?? [] as a (a.buffer_key)}
        <p role="alert">
          <span aria-hidden="true">▲</span>
          {#if a.joins}
            {t("p.critical_chain.alert_feeding", { consumed: pct(a.buffer_consumed_pct), chain: a.chain.join(" → "), joins: a.joins })}
          {:else}
            {t("p.critical_chain.alert_project", { consumed: pct(a.buffer_consumed_pct), chain: a.chain.join(" → ") })}
          {/if}
        </p>
      {/each}
    {/if}
    {#if (data.red_without_open_recovery_action ?? []).length > 0}
      <p>{t("p.critical_chain.needs_action", { buffers: (data.red_without_open_recovery_action ?? []).map((k) => labelOf.get(k) ?? k).join("; ") })}</p>
    {/if}
  </section>

  <section aria-labelledby="bm-charts">
    <h2 id="bm-charts">{t("p.critical_chain.charts_h2")}</h2>
    <div class="charts">
      {#each data.readings as r, i (r.key)}
        <FeverChart reading={r} lines={data.lines} label={label(r)} id={`fever-${i}`} />
      {/each}
    </div>
  </section>

  <section aria-labelledby="bm-table">
    <h2 id="bm-table">{t("p.critical_chain.table_h2")}</h2>
    <DataTable label={t("p.critical_chain.table_h2")} columns={readingColumns} rows={data.readings} rowId={(r) => String(rowOf<BufferReading>(r).key)} />
  </section>

  <section aria-labelledby="bm-actions">
    <h2 id="bm-actions">{t("p.critical_chain.actions_h2")}</h2>
    {#if (data.recovery_actions ?? []).length === 0}
      <p>{t("p.critical_chain.actions_none")}</p>
    {:else}
      <DataTable label={t("p.critical_chain.actions_h2")} columns={actionColumns} rows={data.recovery_actions ?? []} rowId={(r) => String(rowOf<Action>(r).pid)} />
    {/if}

    <h3>{t("p.critical_chain.add_action_h3")}</h3>
    <form onsubmit={add}>
      <p>
        <label>{t("p.critical_chain.f_buffer")}
          <select bind:value={form.buffer_key}>
            {#each data.readings as r (r.key)}<option value={r.key}>{label(r)}</option>{/each}
          </select>
        </label>
      </p>
      <p><label>{t("p.critical_chain.f_action")} <input type="text" bind:value={form.action} required minlength="5" maxlength="2000" /></label></p>
      <p><label>{t("p.critical_chain.f_owner")} <input type="text" bind:value={form.owner_ref} required maxlength="200" /></label></p>
      <p><label>{t("p.critical_chain.f_due")} <input type="date" bind:value={form.due_date} /></label></p>
      <button class="button" type="submit" disabled={busy}>{t("p.critical_chain.add_button")}</button>
    </form>
  </section>

  <section aria-labelledby="bm-history">
    <h2 id="bm-history">{t("p.critical_chain.snap_h2")}</h2>
    <button class="button" type="button" disabled={busy} onclick={() => void run(() => ppm.takeBufferSnapshot(pid))}>{t("p.critical_chain.snap_button")}</button>
    {#if (data.snapshots ?? []).length === 0}
      <p>{t("p.critical_chain.snap_none")}</p>
    {:else}
      <DataTable label={t("p.critical_chain.snap_h2")} columns={snapColumns} rows={data.snapshots ?? []} rowId={(r) => String(rowOf<Snap>(r).pid)} />
    {/if}
  </section>
{/if}

{#snippet zoneCell({ row }: DataGridCellContext)}
  {@const r = rowOf<BufferReading>(row)}
  {@const look = zoneLook(r.point?.zone)}
  <span aria-hidden="true">{look.symbol}</span> {tDynamic(look.word)}
  {#if !r.point && r.no_point}<span class="small"> — {noPointWhy(r)}</span>{/if}
{/snippet}

{#snippet snapDateCell({ row, formatted }: DataGridCellContext)}
  {formatted}
  {#if rowOf<Snap>(row).truncated}
    <span class="small">{t("l.scheduling_view.the_search_stopped_at_its")}</span>
  {/if}
{/snippet}

{#snippet snapZoneCell({ value }: DataGridCellContext)}
  {@const look = zoneLook((value ?? null) as never)}
  <span aria-hidden="true">{look.symbol}</span> {tDynamic(look.word)}
{/snippet}

{#snippet statusCell({ row, formatted }: DataGridCellContext)}
  {@const a = rowOf<Action>(row)}
  {formatted}
  {#if a.status === "open"}
    <button class="button small" type="button" disabled={busy} aria-label={`${t("p.critical_chain.mark_done")}: ${a.action}`} onclick={() => void run(() => ppm.closeRecoveryAction(pid, a.pid, "done"))}>{t("p.critical_chain.mark_done")}</button>
    <button class="button small" type="button" disabled={busy} aria-label={`${t("p.critical_chain.drop_action")}: ${a.action}`} onclick={() => void run(() => ppm.closeRecoveryAction(pid, a.pid, "dropped"))}>{t("p.critical_chain.drop_action")}</button>
  {/if}
{/snippet}

<style>
  .charts { display: flex; flex-wrap: wrap; gap: 1rem; }
  /* Pale tints so the text keeps its contrast; the word and the shape carry the meaning. */
</style>

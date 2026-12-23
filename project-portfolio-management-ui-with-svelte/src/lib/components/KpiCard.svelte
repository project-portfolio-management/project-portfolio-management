<!--
  One KPI: its derived status (a word and a shape, never colour alone), latest
  reading, trend, staleness, thresholds, and the forms to add a reading, view
  the history, edit and delete. "No data yet" is its own state: not red, not
  green. The history is every reading (`GET /api/kpis/{pid}/readings`, NC-1 slice 12 part j), one a later reading
  that day replaced marked "replaced" in words.
-->
<script lang="ts">
  import { enumLabel } from "#lib/enum-labels.js";
  import { errorText } from "#lib/error-text.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import { t } from "#lib/i18n.svelte.js";
  import { askConfirm } from "#lib/confirm.svelte.js";
  import type { KpiView, KpiCadence, PpmClient, KpiReadingRow } from "#lib/api/ppm.js";
  import { formatDate } from "#lib/locale-format.js";
  import { untrack } from "svelte";
  import { rebased, rebasedForm } from "#lib/rebase.js";
  import { STATUS_SYMBOL, STATUS_TEXT, staleText, thresholdText, trendText, valueText } from "#lib/kpi-view.js";

  let {
    item,
    ppm,
    onchange,
    onerror,
  }: {
    item: KpiView;
    ppm: PpmClient;
    onchange: () => void;
    onerror: (message: string) => void;
  } = $props();

  const k = $derived(item.kpi);

  async function run(action: () => Promise<unknown>) {
    try {
      await action();
      onchange();
    } catch (err) {
      onerror(errorText(err, "c.KpiCard.that_did_not_work"));
    }
  }

  let value = $state("");
  let observedOn = $state("");
  let note = $state("");
  const addReading = (e: SubmitEvent) => {
    e.preventDefault();
    const sent = { value, observedOn, note };
    void run(async () => {
      await ppm.addKpiReading(k.pid, {
        value: Number(value),
        observed_on: observedOn || undefined,
        note: note.trim() || null,
      });
      value = rebased(sent.value, value, "");
      observedOn = rebased(sent.observedOn, observedOn, "");
      note = rebased(sent.note, note, "");
    });
  };

  let history = $state<KpiReadingRow[] | null>(null);
  // Only the latest of overlapping reads may show (AU-181).
  let loadHistoryTurn = 0;
  async function loadHistory(e: Event) {
    if (!(e.currentTarget as HTMLDetailsElement).open) return;
    const mine = ++loadHistoryTurn;
    try {
      const answer = await ppm.kpiReadings(k.pid);
      if (mine !== loadHistoryTurn) return;
      history = answer.readings;
    } catch (err) {
      if (mine !== loadHistoryTurn) return;
      onerror(errorText(err, "c.KpiCard.could_not_load_the_history"));
    }
  }

  type Details = { name: string; target: string; red: string; cadence: KpiCadence | ""; unit: string };
  const blank: Details = { name: "", target: "", red: "", cadence: "", unit: "" };
  let details = $state<Details>({ ...blank });
  // What the form was last filled with: a reading, or a save of another KPI, reads this one again too, and what is typed
  // here stays (AU-180).
  let filled = blank;
  $effect(() => {
    const stored: Details = {
      name: k.name,
      target: String(k.target_value),
      red: String(k.red_value),
      cadence: k.cadence ?? "",
      unit: k.unit ?? "",
    };
    details = rebasedForm(filled, untrack(() => $state.snapshot(details)), stored);
    filled = stored;
  });
  const save = (e: SubmitEvent) => {
    e.preventDefault();
    const sent = $state.snapshot(details);
    void run(async () => {
      await ppm.updateKpi(k.pid, {
        name: sent.name,
        description: k.description,
        unit: sent.unit.trim() || null,
        target_value: Number(sent.target),
        red_value: Number(sent.red),
        cadence: sent.cadence || null,
        owner_ref: k.owner_ref,
        objective_pid: k.objective_pid,
      });
      filled = sent;
    });
  };
  const remove = async () => {
    if (await askConfirm(t("c.KpiCard.delete_the_kpi_its_readings", { name: k.name }))) void run(() => ppm.deleteKpi(k.pid));
  };

  const historyColumns: DataGridColumn[] = $derived([
    { id: "observed_on", header: t("c.KpiCard.observed"), rowHeader: true, format: (v) => formatDate(String(v)) },
    { id: "value", header: t("c.KpiCard.value"), align: "end", format: (v) => valueText(Number(v), k.unit) },
    { id: "superseded", header: t("p.kpireadings.col_standing"), format: (v) => (v ? t("p.kpireadings.replaced") : t("p.kpireadings.counted")) },
    { id: "note", header: t("c.KpiCard.note"), format: (v) => (v ? String(v) : "") },
  ]);
</script>

<article class={`surface kpi status-${item.status}`} aria-labelledby={`k-${k.pid}`}>
  <header>
    <h3 id={`k-${k.pid}`}>{k.name}</h3>
    <p class="status">
      <span aria-hidden="true">{STATUS_SYMBOL[item.status]}</span>
      <strong>{STATUS_TEXT[item.status]}</strong>
    </p>
  </header>
  <p class="small">
    {#if item.latest}
      {t("c.KpiCard.on", { valueText: valueText(item.latest.value, k.unit), observed_on: item.latest.observed_on })}
      {#if item.latest.note}· “{item.latest.note}”{/if}
    {:else}
      {t("c.KpiCard.no_reading_yet")}
    {/if}
    {#if trendText(item.trend)}· {trendText(item.trend)}{/if}
  </p>
  {#if staleText(item)}<p class="small stale">{staleText(item)}</p>{/if}
  <p class="small muted">{thresholdText(k)}{#if k.cadence} {t("c.KpiCard.read", { cadence: enumLabel("cadence", k.cadence) })}{/if}{#if k.owner_ref} · {k.owner_ref}{/if}</p>

  <details>
    <summary>{t("c.KpiCard.add_a_reading")}</summary>
    <form onsubmit={addReading} class="inline">
      <label>{t("c.KpiCard.value")} <input type="number" step="1" required bind:value /></label>
      <label>{t("c.KpiCard.observed_on")} <input type="date" bind:value={observedOn} /></label>
      <label>{t("c.KpiCard.note")} <input type="text" bind:value={note} /></label>
      <button class="button small" type="submit">{t("c.KpiCard.record")}</button>
    </form>
  </details>
  <details ontoggle={loadHistory}>
    <summary>{t("c.KpiCard.history", { readings: item.readings })}</summary>
    {#if history === null}
      <p class="small muted">{t("c.KpiCard.loading")}</p>
    {:else if history.length === 0}
      <p class="small muted">{t("c.KpiCard.no_readings")}</p>
    {:else}
      <p class="small muted">{t("p.kpireadings.says")}</p>
      <DataTable label={t("c.KpiCard.observed")} columns={historyColumns} rows={history} rowId={(r) => String(r.pid)} sortable={false} />
    {/if}
  </details>
  <details>
    <summary>{t("c.KpiCard.edit_or_delete")}</summary>
    <form onsubmit={save} class="inline">
      <label>{t("c.KpiCard.name")} <input type="text" required bind:value={details.name} /></label>
      <label>{t("c.KpiCard.unit")} <input type="text" bind:value={details.unit} /></label>
      <label>{t("c.KpiCard.target")} <input type="number" step="1" required bind:value={details.target} /></label>
      <label>{t("c.KpiCard.red_line")} <input type="number" step="1" required bind:value={details.red} /></label>
      <label>{t("c.KpiCard.cadence")}
        <select bind:value={details.cadence}>
          <option value="">{t("c.KpiCard.none")}</option>
          <option value="daily">{t("c.KpiCard.daily")}</option>
          <option value="weekly">{t("c.KpiCard.weekly")}</option>
          <option value="monthly">{t("c.KpiCard.monthly")}</option>
          <option value="quarterly">{t("c.KpiCard.quarterly")}</option>
        </select>
      </label>
      <button class="button small" type="submit">{t("c.KpiCard.save")}</button>
      <button class="button small" type="button" onclick={remove}>{t("c.KpiCard.delete")}</button>
    </form>
    <p class="small muted">{t("c.KpiCard.which_way_is_good_cannot", { v: k.direction === "higher_better" ? t("c.KpiCard.direction_higher") : t("c.KpiCard.direction_lower") })}</p>
  </details>
</article>

<style>
  .kpi header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 1rem;
  }
  .status {
    margin: 0;
    white-space: nowrap;
  }
  .status-red .status {
    color: var(--danger, #b00020);
  }
  .stale {
    font-style: italic;
  }
  .inline {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
    align-items: end;
    margin: 0.5rem 0;
  }
  .inline label {
    display: grid;
    gap: 0.2rem;
    font-size: 0.85rem;
  }
</style>

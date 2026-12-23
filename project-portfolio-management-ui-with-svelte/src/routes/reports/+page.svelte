<!--
  Saved reports (`/reports`, PPM-9): definitions (collection +
  filters + projected fields), synchronous runs previewed as a
  table, and the CSV download. Below, the time report (`TimeReport.svelte`, RM-10; NC-1 slice 12 part h).
-->
<script lang="ts">
  import { errorText } from "#lib/error-text.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import { t } from "#lib/i18n.svelte.js";
  import { formatInteger } from "#lib/locale-format.js";
  import { enumLabel } from "#lib/enum-labels.js";
  import { onMount } from "svelte";
  import { PpmClient, type GroupedReportRun, type ReportDefinition, type ReportRun } from "#lib/api/ppm.js";
  import { groupRows, isGrouped } from "#lib/report-view.js";
  import { money } from "#lib/money.js";
  import { COLLECTIONS, type Collection } from "#lib/api/types.js";
  import TimeReport from "#lib/components/TimeReport.svelte";
  import { rebased } from "#lib/rebase.js";

  const ppm = PpmClient.withFetch();
  let reports = $state<ReportDefinition[]>([]);
  let runs = $state<Record<string, ReportRun | GroupedReportRun>>({});
  let error = $state<string | null>(null);

  let name = $state("");
  let collection = $state<Collection>("projects");
  let nameLike = $state("");
  let fields = $state("name,stage,status,target_date");

  // Only the latest of overlapping reads may show (AU-181).
  let refreshTurn = 0;
  async function refresh() {
    const mine = ++refreshTurn;
    try {
      const answer = await ppm.listReports();
      if (mine !== refreshTurn) return;
      reports = answer;
      error = null;
    } catch (err) {
      if (mine !== refreshTurn) return;
      error = errorText(err, "ppm.common.loadFailed");
    }
  }
  onMount(refresh);

  async function create(event: SubmitEvent) {
    event.preventDefault();
    const sent = { name, nameLike };
    try {
      await ppm.createReport({
        name,
        collection,
        filters: nameLike.trim() ? { name_like: nameLike.trim() } : {},
        fields: fields.split(",").map((field) => field.trim()).filter(Boolean),
      });
      name = rebased(sent.name, name, "");
      nameLike = rebased(sent.nameLike, nameLike, "");
      await refresh();
    } catch (err) {
      error = errorText(err, "p.reports.save_failed");
    }
  }

  async function run(pid: string) {
    try {
      const answer = await ppm.runReport(pid);
      runs = { ...runs, [pid]: answer };
    } catch (err) {
      error = errorText(err, "p.reports.run_failed");
    }
  }

  /** One column per field of the first row (a report's fields are the author's choice). */
  const reportColumns = (first: Record<string, unknown>): DataGridColumn[] =>
    Object.keys(first).map((k, i) => ({ id: k, header: k, rowHeader: i === 0, format: (v) => (v === null || v === undefined ? "" : String(v)) }));

  /** A grouped run's columns: the grouped field, its plans, then one currency's budget lines. */
  const groupColumns = (field: string): DataGridColumn[] => {
    const num = (a: unknown, b: unknown) => Number(a ?? 0) - Number(b ?? 0);
    const amount = (id: "planned" | "actual" | "remaining", header: string): DataGridColumn => ({
      id,
      header,
      align: "end",
      compare: num,
      format: (v, r) => (v === null || v === undefined ? "" : money(Number(v), String(r.currency))),
    });
    return [
      { id: "value", header: field, rowHeader: true },
      { id: "count", header: t("p.forecast.c_plans"), align: "end", compare: num },
      { id: "currency", header: t("p.financials.currency"), format: (v) => (v === null || v === undefined ? "" : String(v)) },
      amount("planned", t("p.financials.planned")),
      amount("actual", t("p.financials.actual")),
      amount("remaining", t("p.financials.remaining")),
      { id: "lines", header: t("p.financials.lines"), align: "end", compare: num },
    ];
  };
</script>

<svelte:head><title>{t("p.reports.reports_ppm")}</title></svelte:head>

<h1>{t("ppm.reports.title")}</h1>
{#if error}<p class="banner" role="alert">{error}</p>{/if}

<form class="row" onsubmit={create}>
  <input placeholder={t("ppm.reports.name")} aria-label={t("ppm.reports.name")} bind:value={name} required />
  <select bind:value={collection} aria-label={t("p.reports.collection")}>
    {#each COLLECTIONS as segment (segment)}<option value={segment}>{enumLabel("collection", segment)}</option>{/each}
  </select>
  <input placeholder={t("p.reports.name_contains")} aria-label={t("p.reports.name_contains")} bind:value={nameLike} />
  <input placeholder={t("p.reports.fields_comma_separated")} aria-label={t("p.reports.fields_comma_separated")} bind:value={fields} size="34" />
  <button class="button primary" type="submit">{t("ppm.reports.save")}</button>
</form>

{#each reports as report (report.pid)}
  <section class="report">
    <p>
      <strong>{report.name}</strong>
      <span class="chip">{enumLabel("collection", report.collection)}</span>
      <button class="button small" onclick={() => run(report.pid)}>{t("ppm.reports.run")}</button>
      <a class="button small" href={ppm.reportCsvUrl(report.pid)} download>{t("p.reports.csv")}</a>
    </p>
    {#if runs[report.pid]}
      {@const result = runs[report.pid]}
      {#if result}
        {#if !isGrouped(result)}<p class="small muted">{result.rows} {t("ppm.reports.rows")}</p>{/if}
        {#if result.truncated}<p class="banner" role="note">{t("p.reports.truncated", { max: formatInteger(1000) })}</p>{/if}
        {#if isGrouped(result)}
          <DataTable label={report.name} columns={groupColumns(result.group_by)} rows={groupRows(result.groups)} rowId={(_r, i) => String(i)} searchable />
        {:else if result.data.length > 0}
          {@const first = result.data[0] ?? {}}
          <DataTable label={report.name} columns={reportColumns(first)} rows={result.data} rowId={(_r, i) => String(i)} searchable />
        {/if}
      {/if}
    {/if}
  </section>
{/each}

<TimeReport />

<style>
  .row { display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center; margin: 0.8rem 0; }
  .report { border-bottom: 1px solid var(--border, #ddd); padding: 0.5rem 0; }
  .chip {
    display: inline-block;
    border: 1px solid var(--border, #ccc);
    border-radius: 999px;
    padding: 0 0.5rem;
    margin: 0 0.3rem;
    font-size: 0.78rem;
  }
</style>

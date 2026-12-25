<!--
  Cost rates (`/cost-rates`): named rate tables (standard, overtime…) for a person
  or a role, each rate effective from a date. Rates are append-only: a new date
  adds a rate; nothing is edited, so what a day cost is what it was said to cost.
  Finance data: someone without access sees a plain note.
-->
<script lang="ts">
  import { errorReason, errorText } from "#lib/error-text.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import { t } from "#lib/i18n.svelte.js";
  import { onMount } from "svelte";
  import { ApiError } from "#lib/api/client.js";
  import { PpmClient, money, type CostRateTable } from "#lib/api/ppm.js";
  import { amountExample, currencyCode, parseAmount } from "#lib/money.js";
  import { minorFromMajor } from "#lib/work-view.js";
  import { rebased } from "#lib/rebase.js";

  const ppm = PpmClient.withFetch();
  let tables = $state<CostRateTable[] | null>(null);
  let denied = $state(false);
  let error = $state<string | null>(null);
  let status = $state("");

  // Only the latest of overlapping reads may show (AU-181).
  let loadTurn = 0;
  async function load() {
    const mine = ++loadTurn;
    try {
      const answer = await ppm.costRateTables();
      if (mine !== loadTurn) return;
      tables = answer.tables;
      error = null;
    } catch (err) {
      if (mine !== loadTurn) return;
      const m = errorReason(err);
      if (err instanceof ApiError && err.status === 404) denied = true;
      else error = m || t("p.cost_rates.could_not_load_the_rate");
    }
  }
  onMount(load);

  let name = $state("standard");
  let scope = $state<"person" | "role">("role");
  let who = $state("");
  let currency = $state("");
  async function addTable(e: SubmitEvent) {
    e.preventDefault();
    const code = currencyCode(currency);
    if (code === null) return void (status = t("p.plans.pid.costs.the_currency_must_be_a"));
    const sent = { who };
    try {
      await ppm.createCostRateTable({ name, currency: code, ...(scope === "person" ? { person_ref: who } : { role: who }) });
      who = rebased(sent.who, who, "");
      status = t("p.cost_rates.rate_table_added");
      await load();
    } catch (err) {
      status = errorText(err, "p.cost_rates.could_not_add_the_table");
    }
  }
  let from = $state<Record<string, string>>({});
  let rate = $state<Record<string, string>>({});
  async function addRate(table: CostRateTable, e: SubmitEvent) {
    e.preventDefault();
    const minor = minorFromMajor(rate[table.pid], table.currency, true);
    const date = from[table.pid];
    const sent = rate[table.pid] ?? "";
    if (sent.trim() !== "" && parseAmount(sent) === null) return void (status = t("p.money.amount_or_currency", { example: amountExample() }));
    if (minor === null || !date) return void (status = t("p.cost_rates.give_a_date_and_an"));
    try {
      await ppm.addCostRate(table.pid, { effective_from: date, per_hour_minor: minor });
      rate[table.pid] = rebased(sent, rate[table.pid] ?? "", "");
      status = t("p.cost_rates.rate_added");
      await load();
    } catch (err) {
      status = errorText(err, "p.cost_rates.could_not_add_the_rate");
    }
  }

  const rateColumns = (currency: string): DataGridColumn[] => [
    { id: "effective_from", header: t("p.cost_rates.from"), rowHeader: true },
    { id: "per_hour_minor", header: t("p.cost_rates.per_hour"), align: "end", format: (v) => money(Number(v), currency) },
  ];
</script>

<svelte:head><title>{t("p.cost_rates.cost_rates_ppm")}</title></svelte:head>

<h1>{t("p.cost_rates.cost_rates")}</h1>
{#if error}<p class="banner error" role="alert">{error}</p>{/if}
{#if denied}
  <p class="muted" data-testid="denied">{t("p.cost_rates.cost_rates_are_finance_data")}</p>
{:else}
  {#if tables && tables.length === 0}<p class="muted">{t("p.cost_rates.no_rate_tables_yet")}</p>{/if}
  <ul class="stack tables">
    {#each tables ?? [] as row (row.pid)}
      <li class="surface">
        <h2>{row.name} — {row.role ?? row.person_ref} <span class="muted small">({row.currency})</span></h2>
        {#if row.rates.length === 0}
          <p class="small muted">{t("p.cost_rates.no_rate_yet_work_by", { v: row.role ? t("p.common.role_word") : t("p.common.person_word") })}</p>
        {:else}
          <DataTable label={`${row.name} — ${row.role ?? row.person_ref}`} columns={rateColumns(row.currency)} rows={row.rates} rowId={(r) => String(r.effective_from)} />
        {/if}
        <form class="row" onsubmit={(e) => addRate(row, e)}>
          <label>{t("p.cost_rates.effective_from")} <input type="date" value={from[row.pid] ?? ""} oninput={(e) => (from[row.pid] = e.currentTarget.value)} /></label>
          <label>{t("p.cost_rates.per_hour")} <input type="text" inputmode="decimal" value={rate[row.pid] ?? ""} oninput={(e) => (rate[row.pid] = e.currentTarget.value)} /></label>
          <button class="button" type="submit">{t("p.cost_rates.add_rate")}</button>
        </form>
      </li>
    {/each}
  </ul>

  <h2>{t("p.cost_rates.add_a_rate_table")}</h2>
  <form class="surface stack" onsubmit={addTable}>
    <label>{t("p.cost_rates.name")} <input bind:value={name} required maxlength="40" /></label>
    <label>{t("p.cost_rates.for")}
      <select bind:value={scope}><option value="role">{t("p.cost_rates.a_role")}</option><option value="person">{t("p.cost_rates.a_person")}</option></select>
    </label>
    <label>{scope === "role" ? t("p.cost_rates.role") : t("p.cost_rates.person_person_reference")} <input bind:value={who} required /></label>
    <label>{t("p.cost_rates.currency")} <input bind:value={currency} required maxlength="3" size="4" placeholder={t("p.money.currency_hint")} /></label>
    <button class="button primary" type="submit">{t("p.cost_rates.add_table")}</button>
  </form>
  {#if status}<p role="status" class="small">{status}</p>{/if}
{/if}

<style>
  .tables {
    list-style: none;
    padding: 0;
  }
  h2 {
    font-size: 1.1rem;
  }
  label {
    display: block;
  }
</style>

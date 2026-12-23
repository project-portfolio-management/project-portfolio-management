<!--
  Resources (`/resources`): demand against supply by role (or skill) and period,
  in FTE. The heatmap is a table: each cell says "Short 0.5 FTE", "Spare 1 FTE" or
  "Balanced" in words with a symbol, and only the shading's strength follows the
  size of the gap — colour is never the only signal. Skill rows are demand only
  (supply is not known for skills) and overlap. A caller who may not manage people
  sees roles and totals only. The whole of it is also available as a long table.

  NC-1 slice 12 part j (SC-7): a placeholder given a person or removed (`PlaceholderActions.svelte`), planned against
  recorded hours (`PlannedHours.svelte`), a plan's skill gaps (`SkillGapView.svelte`) and the cost rate in force
  (`RateLookupForm.svelte`), each read on asking; plan names from `GET /api/plans` (best effort). The service's note is
  not shown.
-->
<script lang="ts">
  import { enumLabel } from "#lib/enum-labels.js";
  import { resource } from "#lib/resource.svelte.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import { t } from "#lib/i18n.svelte.js";
  import { formatDate, formatPercentValue } from "#lib/locale-format.js";
  import { onMount } from "svelte";
  import { PpmClient, type ResourcePlan } from "#lib/api/ppm.js";
  import { gapCell, maxAbsGap, periodLabel } from "#lib/scheduling-view.js";
  import { PlanRepository } from "#lib/api/plans.js";
  import type { PlanRef } from "#lib/api/types.js";
  import PlaceholderActions from "#lib/components/PlaceholderActions.svelte";
  import PlannedHours from "#lib/components/PlannedHours.svelte";
  import SkillGapView from "#lib/components/SkillGapView.svelte";
  import RateLookupForm from "#lib/components/RateLookupForm.svelte";
  import ResourceRoles from "#lib/components/ResourceRoles.svelte";

  const ppm = PpmClient.withFetch();
  let from = $state("");
  let to = $state("");
  let period = $state<"week" | "month">("month");
  let groupBy = $state<"role" | "skill">("role");

  const loaded = resource<ResourcePlan>(
    () => ppm.resourcePlan({ from: from || undefined, to: to || undefined, period, group_by: groupBy }),
    "p.resources.could_not_load_the_resource",
  );
  const plan = $derived(loaded.data);
  const error = $derived(loaded.error);
  const load = () => loaded.reload();
  onMount(load);

  // Plan names for the placeholders, the hours and the skill gaps; without them a plan is the start of its id.
  let plans = $state<PlanRef[] | null>(null);
  onMount(async () => {
    try {
      plans = await PlanRepository.withFetch().list();
    } catch {
      plans = [];
    }
  });
  const planName = (pid: string) => plans?.find((p) => p.pid === pid)?.name ?? pid.slice(0, 8);

  const keys = $derived(
    [...new Set((plan?.periods ?? []).flatMap((p) => p.rows.map((r) => r.key)))].sort(),
  );
  const maxAbs = $derived(maxAbsGap((plan?.periods ?? []).flatMap((p) => p.rows)));

  type PRow = ResourcePlan["periods"][number]["rows"][number] & { period: string };
  const planRows = (plan: ResourcePlan): PRow[] => plan.periods.flatMap((p) => p.rows.map((r) => ({ ...r, period: periodLabel(p.from, p.to) })));
  const planColumns = (plan: ResourcePlan): DataGridColumn[] => [
    { id: "period", header: t("p.resources.period"), rowHeader: true },
    { id: "key", header: plan.group_by === "role" ? t("p.resources.role") : t("p.resources.skill") },
    { id: "demand_fte", header: t("p.resources.demand_fte"), align: "end" },
    { id: "placeholder_fte", header: t("p.resources.of_which_unassigned"), align: "end" },
    { id: "proposed_fte", header: t("p.resources.proposed_fte"), align: "end" },
    { id: "supply_fte", header: t("p.resources.supply_fte"), align: "end", format: (v) => (v ?? t("p.resources.not_known")) as string },
    { id: "gap_fte", header: t("p.resources.gap_fte"), align: "end", format: (v) => (v ?? t("p.resources.not_known")) as string },
    { id: "headcount", header: t("p.resources.people"), align: "end", format: (v) => (plan.group_by === "role" ? String(v) : "—") },
  ];
</script>

<svelte:head><title>{t("p.resources.resources_ppm")}</title></svelte:head>

<h1>{t("p.resources.resources")}</h1>
<p class="small muted">
  {t("p.resources.what_the_plans_ask_for")}
</p>

{#if error}<p class="banner" role="alert">{error}</p>{/if}

<form class="filter" onsubmit={(e) => { e.preventDefault(); void load(); }}>
  <label>{t("p.resources.from")} <input type="date" bind:value={from} /></label>
  <label>{t("p.resources.to")} <input type="date" bind:value={to} /></label>
  <label>{t("p.resources.per")}
    <select bind:value={period}>
      <option value="month">{t("p.resources.month")}</option>
      <option value="week">{t("p.resources.week")}</option>
    </select>
  </label>
  <label>{t("p.resources.by")}
    <select bind:value={groupBy}>
      <option value="role">{t("p.resources.role")}</option>
      <option value="skill">{t("p.resources.skill_demand_only")}</option>
    </select>
  </label>
  <button class="button small" type="submit">{t("p.resources.show")}</button>
</form>

{#if plan}
  <p class="small muted">
    {t("p.resources.per_by_scope", { periodLabel: periodLabel(plan.from, plan.to), period: enumLabel("grouping", plan.period), group_by: enumLabel("grouping", plan.group_by), kind: enumLabel("subject", plan.scope.kind) })}
    {#if plan.masked} · <strong>{t("p.resources.roles_and_totals_only")}</strong>{/if}
  </p>
  {#if plan.overlapping}
    <p class="banner" role="note">{t("p.resources.a_multi_skill_booking_counts")}</p>
  {/if}

  {#if keys.length === 0}
    <p>{t("p.resources.no_demand_or_supply_in")}</p>
  {:else}
    <table class="heat">
      <caption>{t("p.resources.gap_per_in_fte_supply", { period: enumLabel("grouping", plan.period) })}</caption>
      <thead>
        <tr>
          <th scope="col">{plan.group_by === "role" ? t("p.resources.role") : t("p.resources.skill")}</th>
          {#each plan.periods as p (p.from)}<th scope="col">{periodLabel(p.from, p.to)}</th>{/each}
        </tr>
      </thead>
      <tbody>
        {#each keys as key (key)}
          <tr>
            <th scope="row">{key}</th>
            {#each plan.periods as p (p.from)}
              {@const cell = gapCell(p.rows.find((r) => r.key === key), maxAbs)}
              <td class={`cell ${cell.kind}`} style:--level={cell.level}>
                <span aria-hidden="true">{cell.symbol}</span> {cell.text}
              </td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="small muted">{t("p.resources.short_spare_balanced_supply_not")}</p>

    <details>
      <summary>{t("p.resources.every_figure_as_a_table")}</summary>
      <DataTable label={t("p.resources.demand_supply_and_gap_by", { group_by: enumLabel("grouping", plan.group_by) })} columns={planColumns(plan)} rows={planRows(plan)} rowId={(_r, i) => String(i)} sortable={false} pageSize={50} searchable />
    </details>
  {/if}

  {#if plan.placeholders.length > 0}
    <h2>{t("p.resources.roles_asked_for_with_no")}</h2>
    <ul>
      {#each plan.placeholders as ph (ph.allocation_pid)}
        <li>{ph.role ?? t("p.resources.unclassified")}: {formatPercentValue(ph.percent)} {ph.start_date ? t("p.resources.from_date", { date: formatDate(ph.start_date) }) : ""} {ph.end_date ? t("p.resources.to_date", { date: formatDate(ph.end_date) }) : ""} ({enumLabel("booking", ph.booking)})</li>
      {/each}
    </ul>
    <PlaceholderActions placeholders={plan.placeholders} {planName} onchanged={() => void load()} />
  {/if}
  <p class="small muted">{t("p.hours.fte_says")}</p>
{:else if !error}
  <p class="muted">{t("p.resources.loading")}</p>
{/if}

<PlannedHours {planName} />
<SkillGapView {plans} />
<RateLookupForm />
<ResourceRoles onchanged={() => void load()} />

<style>
  table {
    border-collapse: collapse;
    width: 100%;
  }
  th,
  td {
    text-align: start;
    padding: 0.4rem 0.5rem;
    border-bottom: 1px solid var(--mxi-color-border, #ddd);
  }
  .cell {
    white-space: nowrap;
  }
  .cell.short {
    background: color-mix(in srgb, var(--danger, #b00020) calc(var(--level) * 35%), transparent);
    font-weight: 600;
  }
  .cell.spare {
    background: color-mix(in srgb, var(--info, #1f6feb) calc(var(--level) * 30%), transparent);
  }
  .filter {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
    align-items: end;
    margin: 0.75rem 0;
  }
  .filter label {
    display: grid;
    gap: 0.2rem;
    font-size: 0.85rem;
  }
</style>

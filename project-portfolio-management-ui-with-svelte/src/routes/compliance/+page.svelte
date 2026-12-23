<!--
  Compliance area (`/compliance`): the compliance risk register and
  the derived conformance findings (a findings list with each rule
  disclosed — no invented compliance score). English-first, like the
  other PPM views.
-->
<script lang="ts">
  import ServiceText from "#lib/components/ServiceText.svelte";
  import { enumLabel } from "#lib/enum-labels.js";
  import { rowOf } from "#lib/row-of.js";
  import { resource } from "#lib/resource.svelte.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import { t } from "#lib/i18n.svelte.js";
  import { onMount } from "svelte";
  import {
    PpmClient,
    type ConformanceFindings,
    type RiskRegister,
  } from "#lib/api/ppm.js";

  const ppm = PpmClient.withFetch();
  const registerLoad = resource<RiskRegister>(() => ppm.complianceRegister(), "ppm.common.loadFailed");
  const findingsLoad = resource<ConformanceFindings>(() => ppm.complianceFindings(), "ppm.common.loadFailed");
  const register = $derived(registerLoad.data);
  const findings = $derived(findingsLoad.data);
  const error = $derived(registerLoad.error ?? findingsLoad.error);

  onMount(() => {
    void registerLoad.reload();
    void findingsLoad.reload();
  });

  type Row = RiskRegister["register"][number];
  /** What a finding is about, by name: the service's own sentence for the rule is English and is not shown. */
  const about = (r: Record<string, unknown>) => {
    const item = r.item as { name?: string } | null | undefined;
    return [item?.name ?? r.title, r.actor].filter((x) => typeof x === "string" && x !== "").join(" · ") || "—";
  };
  const findingColumns: DataGridColumn[] = $derived([
    { id: "rule", header: t("p.compliance.rule"), rowHeader: true, format: (v) => enumLabel("finding", v) },
    { id: "detail", header: t("p.compliance.detail"), accessor: about },
  ]);
  const registerColumns: DataGridColumn[] = $derived([
    { id: "title", header: t("p.compliance.risk"), rowHeader: true, format: (v, r) => `${v}${rowOf<Row>(r).escalated ? " ⚠" : ""}` },
    { id: "item", header: t("p.compliance.item"), accessor: (r) => rowOf<Row>(r).item?.name ?? "—" },
    { id: "status", header: t("p.compliance.status"), format: (v) => enumLabel("risk_status", v) },
    { id: "exposure", header: t("p.compliance.exposure"), align: "end" },
    { id: "owner_ref", header: t("p.compliance.owner"), format: (v) => (v ? String(v) : "—") },
  ]);
</script>


<svelte:head><title>{t("p.compliance.ppm", { t: t("ppm.nav.compliance") })}</title></svelte:head>

<h1>{t("ppm.nav.compliance")}</h1>
{#if error}<p class="banner" role="alert">{error}</p>{/if}

{#if findings}
  <h2>{t("p.compliance.conformance_findings")}</h2>
  <p class="muted">{t("p.compliance.gate_review_recency_threshold_calend", { review_days: findings.review_days })}</p>
  <DataTable label={t("p.compliance.rule")} columns={findingColumns} rows={findings.findings} rowId={(_r, i) => String(i)} emptyText={t("p.compliance.no_conformance_findings")} testid="compliance-findings" searchable />
{/if}

{#if register}
  <h2>{t("p.compliance.compliance_risk_register")}</h2>
  <p class="muted"><ServiceText text={register.note} /> · {t("p.compliance.open_exposure", { open_exposure: register.open_exposure })}</p>
  <DataTable label={t("p.compliance.risk")} columns={registerColumns} rows={register.register} rowId={(r) => String(r.pid)} emptyText={t("p.compliance.no_compliance_risks_recorded")} testid="compliance-register" searchable />
{/if}

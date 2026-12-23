<!--
  CISO area (`/security`): the security risk register plus the
  server's disclosed heuristic — items at a late stage with no
  security-category risk ever recorded (a proxy, not proof).
  English-first, like the other PPM views.
-->
<script lang="ts">
  import ServiceText from "#lib/components/ServiceText.svelte";
  import { enumLabel } from "#lib/enum-labels.js";
  import { rowOf } from "#lib/row-of.js";
  import DataTable from "#lib/components/DataTable.svelte";
  import type { DataGridColumn } from "@lilydesignsystem/svelte-data-grid";
  import { t, localeHref } from "#lib/i18n.svelte.js";
  import { onMount } from "svelte";
  import { resource } from "#lib/resource.svelte.js";
  import { PpmClient, type RiskRegister } from "#lib/api/ppm.js";

  const ppm = PpmClient.withFetch();
  const loaded = resource(() => ppm.securityRegister(), "ppm.common.loadFailed");
  const register = $derived(loaded.data);
  const error = $derived(loaded.error);

  onMount(() => void loaded.reload());

  type Row = RiskRegister["register"][number];
  const columns: DataGridColumn[] = $derived([
    { id: "title", header: t("p.security.risk"), rowHeader: true, format: (v, r) => `${v}${rowOf<Row>(r).escalated ? " ⚠" : ""}` },
    { id: "item", header: t("p.security.item"), accessor: (r) => rowOf<Row>(r).item?.name ?? "—" },
    { id: "status", header: t("p.security.status"), format: (v) => enumLabel("risk_status", v) },
    { id: "exposure", header: t("p.security.exposure"), align: "end" },
    { id: "owner_ref", header: t("p.security.owner"), format: (v) => (v ? String(v) : "—") },
  ]);
</script>

<svelte:head><title>{t("p.security.ppm", { t: t("ppm.nav.security") })}</title></svelte:head>

<h1>{t("ppm.nav.security")}</h1>
<p class="small"><a href={localeHref("/security/access")}>{t("p.security.access_link")}</a> {t("p.security.access_note")}</p>
{#if error}<p class="banner" role="alert">{error}</p>{/if}

{#if register}
  <h2>{t("p.security.security_risk_register")}</h2>
  <p class="muted"><ServiceText text={register.note} /> · {t("p.security.open_exposure", { open_exposure: register.open_exposure })}</p>
  <DataTable label={t("p.security.risk")} {columns} rows={register.register} rowId={(r) => String(r.pid)} emptyText={t("p.security.no_security_risks_recorded")} testid="security-register" searchable />

  {#if register.unreviewed_at_late_stage}
    <h2>{t("p.security.late_stage_items_with_no")}</h2>
    <p class="muted"><ServiceText text={register.unreviewed_at_late_stage.heuristic} /></p>
    <ul data-testid="security-unreviewed">
      {#each register.unreviewed_at_late_stage.items as row (row.item.pid)}
        <li>{row.item.name} <span class="muted">({row.stage ? enumLabel("pk_gate", row.stage) : t("p.common.pre_gate")})</span></li>
      {:else}
        <li class="muted">{t("p.security.none_every_late_stage_item")}</li>
      {/each}
    </ul>
  {/if}
{/if}

<!--
  OKR objectives (`/objectives`, PPM-5): the registry plus per-
  objective alignment rollups (which items serve it, with weights).
-->
<script lang="ts">
  import { enumLabel } from "#lib/enum-labels.js";
  import { errorText } from "#lib/error-text.js";
  import { t, localeHref } from "#lib/i18n.svelte.js";
  import { onMount } from "svelte";
  import { PpmClient, type Alignment, type Objective } from "#lib/api/ppm.js";
  import { rebased } from "#lib/rebase.js";

  const ppm = PpmClient.withFetch();
  let objectives = $state<Objective[]>([]);
  let alignments = $state<Record<string, Alignment>>({});
  let error = $state<string | null>(null);
  let title = $state("");
  let period = $state("");

  // Only the latest of overlapping reads may show (AU-181).
  let refreshTurn = 0;
  async function refresh() {
    const mine = ++refreshTurn;
    try {
      const answer = await ppm.listObjectives();
      if (mine !== refreshTurn) return;
      objectives = answer;
      error = null;
    } catch (err) {
      if (mine !== refreshTurn) return;
      error = errorText(err, "ppm.common.loadFailed");
    }
  }
  onMount(refresh);

  async function create(event: SubmitEvent) {
    event.preventDefault();
    const sent = { title, period };
    try {
      await ppm.createObjective({ title, period: period || undefined });
      title = rebased(sent.title, title, "");
      period = rebased(sent.period, period, "");
      await refresh();
    } catch (err) {
      error = errorText(err, "p.objectives.create_failed");
    }
  }

  async function showAlignment(pid: string) {
    try {
      const answer = await ppm.alignment(pid);
      alignments = { ...alignments, [pid]: answer };
    } catch (err) {
      error = errorText(err, "p.objectives.alignment_failed");
    }
  }
</script>

<svelte:head><title>{t("p.objectives.objectives_ppm")}</title></svelte:head>

<h1>{t("ppm.objectives.title")}</h1>
{#if error}<p class="banner" role="alert">{error}</p>{/if}

<form class="row" onsubmit={create}>
  <input placeholder={t("ppm.objectives.formTitle")} aria-label={t("ppm.objectives.formTitle")} bind:value={title} required />
  <input placeholder={t("p.objectives.period_e_g_2026_h2")} aria-label={t("p.objectives.period_e_g_2026_h2")} bind:value={period} size="12" />
  <button class="button primary" type="submit">{t("ppm.objectives.register")}</button>
</form>

<ul class="objectives">
  {#each objectives as objective (objective.pid)}
    <li>
      <div>
        <strong>{objective.title}</strong>
        {#if objective.period}<span class="chip">{objective.period}</span>{/if}
        <button class="button small" onclick={() => showAlignment(objective.pid)}>{t("ppm.objectives.alignment")}</button>
      </div>
      {#if alignments[objective.pid]}
        {@const alignment = alignments[objective.pid]}
        {#if alignment}
          <p class="small">
            {t("ppm.objectives.totalWeight")} <strong>{alignment.total_weight}</strong>
            {#each Object.entries(alignment.weight_by_collection) as [kind, weight] (kind)}
              <span class="chip">{enumLabel("kind", kind)}: {weight}</span>
            {/each}
          </p>
          <ul class="small">
            {#each alignment.items as item (item.pid)}
              <li>
                <a href={localeHref(`/plans/${item.pid}/governance`)}>{item.name}</a>
                (w{item.weight})
              </li>
            {/each}
          </ul>
        {/if}
      {/if}
    </li>
  {/each}
</ul>
<p class="small muted">{t("ppm.objectives.mapHint")}</p>

<style>
  .row { display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center; margin: 0.8rem 0; }
  .objectives { list-style: none; padding: 0; }
  .objectives > li { padding: 0.5rem 0; border-bottom: 1px solid var(--border, #ddd); }
  .chip {
    display: inline-block;
    border: 1px solid var(--border, #ccc);
    border-radius: 999px;
    padding: 0 0.5rem;
    margin: 0 0.2rem;
    font-size: 0.78rem;
  }
</style>

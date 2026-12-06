<!--
  Under a plan selector. When `PlanRepository.list()` stopped while the service said more plans followed, the reader is
  told that the list may not hold them all (AU-12). Where the list is long, or stopped, the plans can also be searched
  (`GET /api/plans/search`, AU-50) and the one picked is handed to `onpick`; the selector's owner adds it to its list
  with `keepPlan` if it was not there. The search box sits inside forms, so Enter searches and never submits them, and what is typed there is not a change to the
  form (its events stop here).
-->
<script lang="ts">
  import { PlanRepository, type PlanList } from "#lib/api/plans.js";
  import type { PlanRef } from "#lib/api/types.js";
  import { t } from "#lib/i18n.svelte.js";
  import { formatInteger } from "#lib/locale-format.js";

  /** The list is "long" past this many plans. */
  const LONG = 50;

  let {
    plans,
    onpick,
    except,
    disabled = false,
  }: {
    plans: PlanList | null;
    onpick?: (plan: PlanRef) => void;
    /** A plan that may not be chosen here. */
    except?: string;
    disabled?: boolean;
  } = $props();

  let query = $state("");
  let asked = $state("");
  let hits = $state<PlanRef[] | null>(null);
  let more = $state(false);
  let busy = $state(false);
  let failed = $state(false);
  let ticket = 0;

  const searchable = $derived(!!onpick && !!plans && (plans.incomplete || plans.length > LONG));
  const shown = $derived((hits ?? []).filter((h) => h.pid !== except));

  async function search() {
    const q = query.trim();
    if (!q) return;
    const mine = ++ticket;
    busy = true;
    failed = false;
    hits = null;
    try {
      const found = await PlanRepository.withFetch().searchPage(q);
      // Only the latest search's answer counts.
      if (mine === ticket) {
        hits = found.items;
        more = found.more;
      }
    } catch {
      if (mine === ticket) failed = true;
    }
    if (mine === ticket) {
      asked = q;
      busy = false;
    }
  }
</script>

{#if plans?.incomplete}
  <p class="small muted">{t("p.common.plan_list_stops", { n: formatInteger(plans.length) })}</p>
{/if}
{#if searchable}
  <div class="stack small">
    <p>
      <label>
        {t("p.layout.search_picker")}
        <input
          type="search"
          bind:value={query}
          {disabled}
          oninput={(e) => e.stopPropagation()}
          onchange={(e) => e.stopPropagation()}
          onkeydown={(e) => {
            // Enter that only confirms composed (Japanese, Chinese, Korean) input is not a search.
            if (e.key !== "Enter" || e.isComposing) return;
            e.preventDefault();
            void search();
          }}
        />
      </label>
      <button class="button small" type="button" {disabled} onclick={() => void search()}>
        {t("p.layout.search_submit")}
      </button>
    </p>
    <p role="status" class="muted">
      {#if busy}
        {t("p.search.searching")}
      {:else if failed}
        {t("p.search.could_not_search")}
      {:else if hits && shown.length === 0 && !more}
        {t("p.search.no_results", { q: asked })}
      {:else if hits}
        {t("p.common.plan_search_found", { n: formatInteger(shown.length) })}
        {#if more}{t("p.common.plan_search_more")}{/if}
      {/if}
    </p>
    {#if shown.length > 0}
      <ul>
        {#each shown as hit (hit.pid)}
          <li><button class="button small" type="button" {disabled} onclick={() => onpick?.(hit)}>{hit.name}</button></li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}

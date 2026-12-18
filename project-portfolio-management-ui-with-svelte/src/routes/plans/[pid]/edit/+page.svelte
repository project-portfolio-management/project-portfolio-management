<!--
  Edit-plan route (`/plans/[pid]/edit`).

  Loads the existing plan, seeds a PlanForm with it, and PUTs the edited
  record on submit before returning to the detail page.
-->
<script lang="ts">
  import { errorText } from "#lib/error-text.js";
  import { onDestroy } from "svelte";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import PlanForm from "#lib/components/PlanForm.svelte";
  import { PlanRepository } from "#lib/api/plans.js";
  import type { Plan } from "#lib/api/types.js";
  import { t, localeHref } from "#lib/i18n.svelte.js";

  // Reactive, so the form follows the URL to another plan (CQ-18).
  const pid = $derived(page.params.pid ?? "");
  const repo = PlanRepository.withFetch();

  // The plan the form is open on, with the tag it was last read with. A save and the reading after a refusal stay with
  // it, though the person has gone on to another plan meanwhile.
  type Open = { pid: string; plan: Plan; etag: string | null };
  let open = $state.raw<{
    plan: Plan;
    save: (updated: Plan, done: () => void) => Promise<void>;
    readAgain: () => Promise<Plan>;
  } | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);

  let latest = 0;
  async function load(id: string) {
    const mine = ++latest;
    open = null;
    loading = true;
    error = null;
    try {
      const held: Open = { pid: id, ...(await repo.getTagged(id)) };
      if (mine === latest)
        open = {
          plan: held.plan,
          save: (updated, done) => save(held, updated, done),
          readAgain: () => readAgain(held),
        };
    } catch (err) {
      if (mine === latest) error = errorText(err, "edit.notFound");
    } finally {
      if (mine === latest) loading = false;
    }
  }
  $effect(() => {
    void load(pid);
  });

  // A save that ends after the person has gone elsewhere does not pull them back.
  let here = true;
  onDestroy(() => (here = false));

  /** Save over the plan as it was read: a newer one is refused, not written over (RE-43). */
  async function save(held: Open, updated: Plan, done: () => void) {
    await repo.update(held.pid, updated, held.etag);
    done();
    if (here && pid === held.pid) await goto(localeHref(`/plans/${held.pid}`));
  }

  /** The plan as it is now, for the form to go on from. */
  async function readAgain(held: Open): Promise<Plan> {
    const found = await repo.getTagged(held.pid);
    held.etag = found.etag;
    return found.plan;
  }
</script>

<svelte:head>
  <title>{t("p.plans.pid.edit.main_x", { t: t("edit.title") })}</title>
</svelte:head>

<h1>{t("edit.title")}</h1>

{#if loading}
  <p>{t("edit.loading")}</p>
{:else if error}
  <p class="banner" role="alert">{error}</p>
{:else if open}
  {#key pid}
    <PlanForm
      initial={open.plan}
      submitLabel={t("edit.saveChanges")}
      onsubmit={open.save}
      onconflict={open.readAgain}
    />
  {/key}
{/if}

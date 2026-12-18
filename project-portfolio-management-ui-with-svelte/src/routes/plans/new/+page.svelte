<!--
  Create-plan route (`/plans/new`).

  Renders an empty PlanForm and, on submit, POSTs it then navigates to the
  new record's detail page. `kind` is an optional label chosen in the form.
-->
<script lang="ts">
  import { onDestroy } from "svelte";
  import { goto } from "$app/navigation";
  import PlanForm from "#lib/components/PlanForm.svelte";
  import { PlanRepository } from "#lib/api/plans.js";
  import type { Plan } from "#lib/api/types.js";
  import { t, localeHref } from "#lib/i18n.svelte.js";

  const repo = PlanRepository.withFetch();
  const initial: Plan = { name: "" };

  /** The plan once made: saving again, after staying to finish what was typed meanwhile, changes it and makes no second one. */
  let made: { pid: string; etag: string | null } | null = null;
  // A save that ends after the person has gone elsewhere does not pull them back.
  let here = true;
  onDestroy(() => (here = false));

  async function handleSubmit(record: Plan, done: () => void) {
    if (made) await repo.update(made.pid, record, made.etag);
    else made = { pid: (await repo.create(record)).pid, etag: null };
    done();
    if (here) await goto(localeHref(`/plans/${made.pid}`));
  }

  async function readAgain(): Promise<Plan | null> {
    if (!made) return null;
    const found = await repo.getTagged(made.pid);
    made.etag = found.etag;
    return found.plan;
  }
</script>

<svelte:head><title>{t("p.plans.new.main_x", { t: t("new.title") })}</title></svelte:head>

<h1>{t("new.title")}</h1>
<PlanForm {initial} submitLabel={t("new.create")} onsubmit={handleSubmit} onconflict={readAgain} />

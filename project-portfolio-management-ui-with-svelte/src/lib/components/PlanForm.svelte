<!--
  PlanForm — the shared create/edit form for a Plan.

  Purpose:
    A single controlled form bound to local `$state`, used by both
    `plans/new` (create) and `plans/[pid]/edit` (edit). It keeps
    array/optional fields as flat editable strings and assembles a clean
    `Plan` on submit, delegating the API call to its parent.

  $props:
    - initial    : Plan — seed values.
    - submitLabel: string — button text.
    - onsubmit   : (record: Plan) => Promise<void> — parent persists;
                   errors thrown here surface in the inline banner.
    - onconflict : (() => Promise<Plan | null>) — optional refresh hook
                   invoked on HTTP 409 and 412 (RE-43): every field the person did not edit
                   takes the newer value, and every edit is kept (RE-34).
-->
<script lang="ts">
  import { ApiError } from "#lib/api/client.js";
  import { errorText } from "#lib/error-text.js";
  import { untrack } from "svelte";
  import { leadOk } from "#lib/component-view.js";
  import { planDate } from "#lib/plan-date.js";
  import {
    ALL_KINDS,
    ALL_RELATION_KINDS,
    ALL_SCHEMES,
    ALL_STATUSES,
  } from "#lib/api/types.js";
  import type {
    IdentifierScheme,
    Plan,
    PlanIdentifier,
    PlanKind,
    PlanRelationship,
    PlanStatus,
    RelationKind,
  } from "#lib/api/types.js";
  import { t, localeHref } from "#lib/i18n.svelte.js";
  import { beforeNavigate } from "$app/navigation";
  import { isSessionEnded, shouldAskBeforeLeaving } from "#lib/unsaved.js";
  import { rebased } from "#lib/rebase.js";
  import { enumLabel } from "#lib/enum-labels.js";

  let {
    initial,
    submitLabel,
    onsubmit,
    onconflict,
  }: {
    initial: Plan;
    submitLabel?: string;
    /** Saves the plan. It calls `done` once the plan is saved and before it moves on, so that move asks nothing. */
    onsubmit: (record: Plan, done: () => void) => Promise<void>;
    onconflict?: () => Promise<Plan | null>;
  } = $props();

  // Seed once from `initial` (untracked) so parent re-renders don't clobber
  // in-progress edits; a 409 or 412 rebases `backing` and every field nobody edited (`rebaseOn`).
  const seed = untrack(() => initial);
  let backing = seed;

  let name = $state(seed.name ?? "");
  // `kind` is an optional descriptive label ("" = none).
  let kind = $state<PlanKind | "">(seed.kind ?? "");
  let code = $state(seed.code ?? "");
  let ownerOrgId = $state(seed.owner_org_id ?? "");
  let ownerOrgName = $state(seed.owner_org_name ?? "");
  let parentRef = $state(seed.parent_ref ?? "");
  let leadRef = $state(seed.lead_ref ?? "");
  let startDate = $state(seed.start_date ?? "");
  let targetDate = $state(seed.target_date ?? "");
  let status = $state<PlanStatus | "">(
    statusText(seed),
  );
  // The text each list and the status control start with: unchanged text means an unchanged value (AU-1).
  const listTexts = (p: Plan) => ({
    alternateNames: (p.alternate_names ?? []).join(", "),
    keywords: (p.keywords ?? []).join(", "),
    tags: (p.tags ?? []).join(", "),
    sameAs: (p.same_as ?? []).join(", "),
  });
  let shown = listTexts(seed);
  let alternateNames = $state(shown.alternateNames);
  let keywords = $state(shown.keywords);
  let tags = $state(shown.tags);
  let sameAs = $state(shown.sameAs);
  let inLanguage = $state(seed.in_language ?? "");
  // Custom schemes are held and sent back, but have no row: the select cannot show them.
  // Choosing in the control, even choosing "—" again, replaces a custom status.
  let statusChosen = $state(false);
  let identifiers = $state<PlanIdentifier[]>(
    (seed.identifiers ?? []).map((i) => ({ ...i })),
  );
  // A custom relationship keeps its own words, shown in place of the select.
  let relationships = $state<PlanRelationship[]>(
    (seed.relationships ?? []).map((r) => ({ ...r })),
  );

  let submitting = $state(false);
  let error = $state<string | null>(null);
  // RE-13: what was typed stays in memory through an ended session; leaving with changes not saved asks first.
  let changed = $state(false);
  let saved = $state(false);
  /** Counts the edits, so those made while a save is on its way are told from what it sent. */
  let edits = 0;
  /** Whether `backing` is what was last sent, not the plan as the service has it since. */
  let behind = false;
  function edited() {
    edits += 1;
    changed = true;
    saved = false;
  }
  let sessionEnded = $state(false);

  beforeNavigate(({ cancel, type }) => {
    // Leaving while a save is on its way asks, by a link, the command palette or the language picker: it may yet be refused (RE-48).
    if (!shouldAskBeforeLeaving(changed, saved)) return;
    // Closing or reloading the tab: the browser asks in its own words.
    if (type === "leave") {
      cancel();
      return;
    }
    if (!confirm(t("form.leaveUnsaved"))) cancel();
  });

  /** What the status control shows: a custom status shows as empty. */
  function statusText(p: Plan): PlanStatus | "" {
    return (typeof p.status === "string" ? p.status : "") as PlanStatus | "";
  }

  /** Go on from `latest`, which someone else saved: what was edited here stays, and the rest takes the newer value. */
  function rebaseOn(latest: Plan) {
    const was = backing;
    name = rebased(was.name ?? "", name, latest.name ?? "");
    kind = rebased<PlanKind | "">(was.kind ?? "", kind, latest.kind ?? "");
    code = rebased(was.code ?? "", code, latest.code ?? "");
    ownerOrgId = rebased(was.owner_org_id ?? "", ownerOrgId, latest.owner_org_id ?? "");
    ownerOrgName = rebased(was.owner_org_name ?? "", ownerOrgName, latest.owner_org_name ?? "");
    parentRef = rebased(was.parent_ref ?? "", parentRef, latest.parent_ref ?? "");
    leadRef = rebased(was.lead_ref ?? "", leadRef, latest.lead_ref ?? "");
    startDate = rebased(was.start_date ?? "", startDate, latest.start_date ?? "");
    targetDate = rebased(was.target_date ?? "", targetDate, latest.target_date ?? "");
    inLanguage = rebased(was.in_language ?? "", inLanguage, latest.in_language ?? "");
    // Chosen back to what it was is not an edit; "—" chosen over a custom status is one.
    const custom = typeof was.status === "object" && was.status !== null;
    if (!statusChosen || (!custom && status === statusText(was))) {
      status = statusText(latest);
      statusChosen = false;
    }
    const now = listTexts(latest);
    alternateNames = rebased(shown.alternateNames, alternateNames, now.alternateNames);
    keywords = rebased(shown.keywords, keywords, now.keywords);
    tags = rebased(shown.tags, tags, now.tags);
    sameAs = rebased(shown.sameAs, sameAs, now.sameAs);
    shown = now;
    identifiers = rebased(filledIn(was.identifiers ?? []), filledIn(identifiers), latest.identifiers ?? []).map((i) => ({ ...i }));
    relationships = rebased(linked(was.relationships ?? []), linked(relationships), latest.relationships ?? []).map((r) => ({ ...r }));
    backing = latest;
  }

  function splitList(s: string): string[] {
    return s
      .split(",")
      .map((x) => x.trim())
      .filter((x) => x.length > 0);
  }
  function blankToNull(s: string): string | null {
    const trimmed = s.trim();
    return trimmed.length > 0 ? trimmed : null;
  }

  function addIdentifier() {
    identifiers = [...identifiers, { scheme: "JiraProjectKey", value: "" }];
  }
  function removeIdentifier(i: number) {
    identifiers = identifiers.filter((_, idx) => idx !== i);
    edited();
  }

  function addRelationship() {
    relationships = [...relationships, { relation: "RelatedTo", plan_id: "" }];
  }
  let addLink = $state<HTMLButtonElement>();
  function removeRelationship(i: number) {
    relationships = relationships.filter((_, idx) => idx !== i);
    edited();
    // The button that had the focus is gone.
    addLink?.focus();
  }

  // A list the operator did not touch is sent as it was: joining and splitting would break a value with a comma.
  function editedList(text: string, was: string, value: string[] | undefined) {
    return text === was ? (value ?? []) : splitList(text);
  }

  // The same for an optional text field: untouched, it is neither trimmed nor turned from "" into null.
  function editedText(text: string, value: string | null | undefined) {
    return text === (value ?? "") ? (value ?? null) : blankToNull(text);
  }

  // Assemble the wire `Plan`. The service replaces the stored plan with it, so it starts from the loaded plan and
  // only the fields this form edits are overwritten (goals, which have their own page, and phase among the rest).
  function build(): Plan {
    const record: Plan = {
      ...($state.snapshot(backing) as Plan),
      name: name.trim(),
    };
    record.kind = kind === "" ? null : (kind as PlanKind);
    record.code = editedText(code, record.code);
    record.owner_org_id = editedText(ownerOrgId, record.owner_org_id);
    record.owner_org_name = editedText(ownerOrgName, record.owner_org_name);
    record.parent_ref = editedText(parentRef, record.parent_ref);
    record.lead_ref = editedText(leadRef, record.lead_ref);
    record.start_date = editedText(startDate, record.start_date);
    record.target_date = editedText(targetDate, record.target_date);
    // A custom status shows as empty, so a control nobody used keeps it.
    record.status = !statusChosen
      ? (record.status ?? null)
      : status === ""
        ? null
        : (status as PlanStatus);
    record.in_language = editedText(inLanguage, record.in_language);
    record.alternate_names = editedList(
      alternateNames,
      shown.alternateNames,
      record.alternate_names,
    );
    record.keywords = editedList(keywords, shown.keywords, record.keywords);
    record.tags = editedList(tags, shown.tags, record.tags);
    record.same_as = editedList(sameAs, shown.sameAs, record.same_as);
    record.identifiers = filledIn(identifiers);
    record.relationships = linked(relationships);
    return record;
  }

  /** The relationships as they are sent: rows that name no plan are left out. */
  function linked(rows: PlanRelationship[]): PlanRelationship[] {
    return ($state.snapshot(rows) as PlanRelationship[])
      .map((r) => ({ ...r, plan_id: r.plan_id.trim() }))
      .filter((r) => r.plan_id.length > 0);
  }

  /** The first field that was changed to something the service refuses, or that no erasure could find. */
  function wrongField(): "start" | "target" | "lead" | null {
    if (startDate !== (backing.start_date ?? "") && !planDate(startDate))
      return "start";
    if (targetDate !== (backing.target_date ?? "") && !planDate(targetDate))
      return "target";
    const lead = leadRef.trim();
    if (
      leadRef !== (backing.lead_ref ?? "") &&
      lead !== "" &&
      !leadOk(lead)
    )
      return "lead";
    return null;
  }
  /** The field the last save was refused for, marked until the next one. */
  let wrong = $state<"name" | "start" | "target" | "lead" | null>(null);

  /** The identifiers as they are sent: values trimmed, and rows nobody filled in left out. */
  function filledIn(rows: PlanIdentifier[]): PlanIdentifier[] {
    return ($state.snapshot(rows) as PlanIdentifier[])
      .map((i) =>
        typeof i.scheme === "string" ? { ...i, value: i.value.trim() } : i,
      )
      .filter((i) => i.value.length > 0);
  }

  async function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    error = null;
    wrong = name.trim().length === 0 ? "name" : wrongField();
    if (wrong !== null) {
      error =
        wrong === "name"
          ? t("form.titleRequired")
          : wrong === "lead"
          ? t("c.PlanForm.lead_bad", { field: t("c.PlanForm.lead") })
          : t("c.PlanForm.date_bad", { field: t(`c.PlanForm.${wrong}`) });
      document.getElementById(`plan-form-${wrong}`)?.focus();
      return;
    }
    submitting = true;
    sessionEnded = false;
    // Taken now: the props follow the page to another plan while this save is on its way.
    const readAgain = onconflict;
    try {
      if (behind && readAgain) {
        // A save went through and the plan could not be read after it: read it first, or this one would write over what is newer.
        const latest = await readAgain();
        if (latest) rebaseOn(latest);
        behind = false;
      }
      const record = build();
      const at = edits;
      const done = () => {
        if (edits === at) saved = true;
      };
      await onsubmit(record, done);
      done();
      if (edits !== at) {
        // Typed since it was sent, and the person chose to stay: go on from what was saved, with that text over it.
        backing = record;
        shown = listTexts(record);
        behind = true;
        const latest = await readAgain?.().catch(() => null);
        if (latest) {
          rebaseOn(latest);
          behind = false;
        }
      }
    } catch (err) {
      sessionEnded = isSessionEnded(err);
      let reason = sessionEnded
        ? t("form.sessionEnded")
        : errorText(err, "form.saveFailed");
      if (
        !sessionEnded &&
        err instanceof ApiError &&
        (err.status === 409 || err.status === 412) &&
        readAgain
      ) {
        try {
          const latest = await readAgain();
          if (latest) {
            rebaseOn(latest);
            reason = t("p.plan_edit.refused_changed");
          }
        } catch {
          // It could not be read again. Saving again tries once more; the usual advice, to reload, would lose the edits.
          reason = t("form.saveFailed");
        }
      }
      error = reason;
    } finally {
      submitting = false;
    }
  }
</script>

<form
  class="stack"
  onsubmit={handleSubmit}
  oninput={edited}
>
  <label>
    {t("form.title")}<input id="plan-form-name" type="text" bind:value={name} aria-invalid={wrong === "name"} required />
  </label>
  <div class="row">
    <label>
      {t("form.caseType")}
      <select bind:value={kind} data-testid="form-kind">
        <option value="">{t("form.empty")}</option>
        {#each ALL_KINDS as k (k)}
          <option value={k}>{enumLabel("kind", k)}</option>
        {/each}
      </select>
    </label>
    <label>
      {t("form.status")}
      <select bind:value={status} onchange={() => (statusChosen = true)}>
        <option value="">{t("form.empty")}</option>
        {#each ALL_STATUSES as s (String(s))}
          <option value={s as PlanStatus}>{enumLabel("plan_status", s)}</option>
        {/each}
      </select>
    </label>
  </div>
  <div class="row">
    <label>
      {t("form.caseNumber")}<input
        type="text"
        bind:value={code}
        placeholder={t("c.PlanForm.proj_2026")}
      />
    </label>
    <label>
      {t("form.openedDate")}<input
        type="text"
        bind:value={parentRef}
        placeholder={t("c.PlanForm.parent_plan_pid_uuid")}
      />
    </label>
  </div>
  <div class="row">
    <label>
      {t("c.PlanForm.start")}<input
        type="text"
        id="plan-form-start"
        aria-invalid={wrong === "start"}
        bind:value={startDate}
        aria-describedby="plan-form-dates"
      />
    </label>
    <label>
      {t("c.PlanForm.target")}<input
        type="text"
        id="plan-form-target"
        aria-invalid={wrong === "target"}
        bind:value={targetDate}
        aria-describedby="plan-form-dates"
      />
    </label>
  </div>
  <small id="plan-form-dates">{t("c.PlanForm.date_hint")}</small>
  <label>
    {t("c.PlanForm.lead")}<input type="text" id="plan-form-lead"
      aria-invalid={wrong === "lead"}
      bind:value={leadRef} />
  </label>
  <div class="row">
    <label>
      {t("form.agencyId")}<input
        type="text"
        bind:value={ownerOrgId}
        placeholder={t("c.PlanForm.organization")}
      />
    </label>
    <label>
      {t("form.agencyName")}<input type="text" bind:value={ownerOrgName} />
    </label>
  </div>
  <label>
    {t("form.alternateTitles")} <small>{t("form.commaSeparated")}</small><input
      type="text"
      bind:value={alternateNames}
    />
  </label>
  <label>
    {t("form.keywords")} <small>{t("form.commaSeparated")}</small><input
      type="text"
      bind:value={keywords}
    />
  </label>
  <label>
    {t("form.subjects")} <small>{t("form.commaSeparated")}</small><input
      type="text"
      bind:value={tags}
    />
  </label>
  <label>
    {t("form.sameAs")} <small>{t("form.commaSeparated")}</small><input
      type="text"
      bind:value={sameAs}
    />
  </label>
  <label>
    {t("form.languages")} <small>{t("form.commaSeparatedIso")}</small><input
      type="text"
      bind:value={inLanguage}
    />
  </label>

  <fieldset class="stack">
    <legend>{t("form.identifiers")}</legend>
    {#each identifiers as identifier, i (i)}
      {#if typeof identifier.scheme === "string"}
        <div class="row">
          <select bind:value={identifier.scheme} aria-label={t("p.plan_form.identifier_scheme", { n: i + 1 })}>
            {#each ALL_SCHEMES as scheme (String(scheme))}
              <option value={scheme as IdentifierScheme}>{enumLabel("id_scheme", scheme)}</option>
            {/each}
          </select>
          <input
            type="text"
            bind:value={identifier.value}
            placeholder={t("form.valuePlaceholder")}
            aria-label={t("p.plan_form.identifier_value", { n: i + 1 })}
          />
          <button type="button" aria-label={t("p.plan_form.remove_identifier", { n: i + 1 })} onclick={() => removeIdentifier(i)}>
            {t("form.remove")}
          </button>
        </div>
      {/if}
    {/each}
    <button type="button" onclick={addIdentifier}>
      {t("form.addIdentifier")}
    </button>
  </fieldset>

  <fieldset class="stack">
    <legend>{t("c.PlanForm.relationships")}</legend>
    {#each relationships as link, i (i)}
      <div
        class="row"
        role="group"
        aria-label={t("c.PlanForm.relation_n", { n: i + 1 })}
      >
        {#if typeof link.relation === "string"}
          <select bind:value={link.relation} aria-label={t("c.PlanForm.relation")}>
            {#each ALL_RELATION_KINDS as relation (String(relation))}
              <option value={relation as RelationKind}>{enumLabel("relation", relation)}</option>
            {/each}
          </select>
        {:else}
          <span id={`plan-form-link-${i}`}>{link.relation.Custom}</span>
        {/if}
        <input
          type="text"
          bind:value={link.plan_id}
          aria-label={t("c.PlanForm.relation_plan")}
          aria-describedby={typeof link.relation === "string" ? undefined : `plan-form-link-${i}`}
          placeholder={t("c.PlanForm.relation_plan")}
        />
        <button type="button" onclick={() => removeRelationship(i)}>
          {t("form.remove")}
        </button>
      </div>
    {/each}
    <button type="button" bind:this={addLink} onclick={addRelationship}>
      {t("c.PlanForm.add_relation")}
    </button>
  </fieldset>

  <button class="button" type="submit" disabled={submitting}>
    {submitting ? t("form.saving") : (submitLabel ?? t("form.save"))}
  </button>
  {#if error}
    <p class="banner" role="alert">
      {error}
      {#if sessionEnded}
        <a href={localeHref("/signin")} target="_blank" rel="noopener">
          {t("form.signInNewTab")}
        </a>
      {/if}
    </p>
  {/if}
</form>

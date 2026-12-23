<!--
  One controlled document (`/documents/[pid]`). Each version says where it is: a
  draft can be edited and sent for review; one in review waits for its approver;
  an approved one is brought into force today (the version it replaces is marked
  replaced the same day); a version in force or replaced is final. Exactly one
  next step is the primary button. "What was in force on" answers for any date.
-->
<script lang="ts">
  import { errorText } from "#lib/error-text.js";
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { t, localeHref } from "#lib/i18n.svelte.js";
  import { askConfirm } from "#lib/confirm.svelte.js";
  import { formatDate } from "#lib/locale-format.js";
  import { PpmClient, type ControlledDocument, type DocumentInForce, type DocumentVersion } from "#lib/api/ppm.js";
  import { ACTION_LABEL, STATUS_SYMBOL, STEP_HELP, STEP_TITLE, approverRef, inFlight, isEditable, nextAction, unsaved, versionLine } from "#lib/document-view.js";

  const ppm = PpmClient.withFetch();
  const pid = $derived(page.params.pid ?? "");
  let doc = $state<ControlledDocument | null>(null);
  let error = $state<string | null>(null);
  let notice = $state<string | null>(null);
  let selected = $state<DocumentVersion | null>(null);
  let text = $state("");
  let summary = $state("");
  let approver = $state("");
  let asOf = $state("");
  let inForce = $state<DocumentInForce | null>(null);

  async function load() {
    try {
      doc = await ppm.document(pid);
      const v = inFlight(doc) ?? doc.versions.find((x) => x.status === "effective") ?? doc.versions.at(-1) ?? null;
      if (v) await select(v);
      error = null;
    } catch (err) {
      error = errorText(err, "p.documents.pid.could_not_load_the_document");
    }
  }
  // Only the latest version asked for may show: an answer for one since left is dropped (AU-179).
  let read = 0;
  async function select(v: DocumentVersion) {
    const mine = ++read;
    const answer = await ppm.documentVersion(pid, v.version);
    if (mine !== read) return;
    selected = answer;
    text = answer.body ?? "";
    summary = answer.change_summary ?? "";
  }
  /** Whether the draft on the screen differs from what is stored. */
  const dirty = $derived(unsaved(selected, text, summary));

  /** Open another version. Typed text is lost only when the reader says so, and a failed read leaves it. */
  async function open(v: DocumentVersion) {
    if (v.pid === selected?.pid) return;
    if (dirty && !(await askConfirm(t("p.documents.pid.switch_unsaved")))) return;
    notice = null;
    try {
      await select(v);
      error = null;
    } catch (err) {
      error = errorText(err, "p.documents.pid.could_not_load_the_document");
    }
  }
  onMount(load);

  async function run(work: () => Promise<unknown>, done: string) {
    try {
      await work();
      notice = done;
      error = null;
      await load();
    } catch (err) {
      notice = null;
      error = errorText(err, "p.documents.pid.that_did_not_work");
    }
  }
  const next = $derived(doc ? nextAction(doc) : "none");
  // Review, approval and coming into force act on the version in flight, whichever one is on screen.
  const flight = $derived(doc ? inFlight(doc) : null);
  // The one primary button does whatever the state calls for.
  function act(e: SubmitEvent) {
    e.preventDefault();
    if (next === "send_for_review") return send();
    if (next === "decide") return decide("approved");
    if (next === "make_effective") return effective();
    if (next === "start_next_draft") return nextDraft();
  }

  async function store(v: DocumentVersion) {
    const sent = { body: text, change_summary: summary };
    await ppm.editDocumentVersion(pid, v.version, sent);
    if (selected?.pid === v.pid) selected = { ...selected, ...sent };
  }
  const save = () => selected && run(() => store(selected!), t("p.plans.pid.calendar.saved"));
  function send() {
    const ref = approverRef(approver);
    if (!ref || !flight) {
      error = t("p.documents.pid.enter_the_approver_s_id");
      return;
    }
    // What is reviewed is what is on the screen: changed text is saved first, and nothing is sent if that fails.
    const version = flight.version;
    const draft = dirty ? selected : null;
    return run(async () => {
      if (draft) await store(draft);
      await ppm.submitDocumentVersion(pid, version, { approver_ref: ref });
    }, t("p.documents.pid.sent_for_review"));
  }
  const decide = (decision: "approved" | "rejected") =>
    flight?.approval_pid && run(() => ppm.decideApproval(flight!.approval_pid!, { decision, comment: decision === "rejected" ? t("p.documents.pid.needs_changes") : undefined }), decision === "approved" ? t("p.documents.pid.approved") : t("p.documents.pid.sent_back_to_draft"));
  const effective = () => flight && run(() => ppm.makeDocumentVersionEffective(pid, flight!.version), t("p.documents.pid.in_force_from_today"));
  const nextDraft = () => run(() => ppm.newDocumentVersion(pid), t("p.documents.pid.next_draft_started"));
  async function lookup(e: SubmitEvent) {
    e.preventDefault();
    try {
      inForce = await ppm.documentInForce(pid, asOf || undefined);
    } catch (err) {
      error = errorText(err, "p.documents.pid.could_not_look_that_up");
    }
  }
</script>

<svelte:head><title>{t("p.documents.pid.page_title", { title: doc?.title ?? t("p.documents.pid.document_fallback") })}</title></svelte:head>

<p class="small"><a href={localeHref("/documents")}>{t("p.documents.pid.documents")}</a></p>
{#if error}<p class="banner error" role="alert">{error}</p>{/if}
{#if notice}<p class="banner" role="status">{notice}</p>{/if}

<h1>{doc?.title ?? t("p.documents.pid.document")}</h1>
{#if doc}

  <section aria-labelledby="versions-h">
    <h2 id="versions-h">{t("p.documents.pid.versions")}</h2>
    <ul class="stack" data-testid="versions">
      {#each doc.versions as v (v.pid)}
        <li>
          <button type="button" class="link" aria-current={selected?.pid === v.pid} onclick={() => void open(v)}>
            <span aria-hidden="true">{STATUS_SYMBOL[v.status]}</span>
            {versionLine(v, doc.versions)}
          </button>
          {#if v.change_summary}<span class="small muted"> — {v.change_summary}</span>{/if}
        </li>
      {/each}
    </ul>
  </section>

  {#if selected}
    <section class="surface stack" aria-labelledby="ver-h">
      <h2 id="ver-h">{t("p.documents.pid.version", { version: selected.version })}</h2>
      {#if isEditable(selected)}
        <label>{t("p.documents.pid.what_changed")} <input bind:value={summary} maxlength="500" /></label>
        <label>{t("p.documents.pid.text")} <textarea bind:value={text} rows="10" maxlength="200000"></textarea></label>
        <button type="button" class="button" onclick={save}>{t("p.documents.pid.save_draft")}</button>
      {:else}
        <p class="small muted">{t("p.documents.pid.this_version_s_text_is")}</p>
        <pre class="body">{selected.body}</pre>
      {/if}
    </section>
  {/if}

  {#if next !== "none"}
    <form class="surface stack" onsubmit={act} aria-labelledby="next-h">
      <h2 id="next-h">{STEP_TITLE[next]}</h2>
      <p class="small muted">{STEP_HELP[next]}</p>
      {#if next === "send_for_review"}
        <label>{t("p.documents.pid.approver_s_id")} <input bind:value={approver} placeholder={t("p.documents.pid.person_id")} /></label>
      {/if}
      <button class="button primary" type="submit">{ACTION_LABEL[next]}</button>
      {#if next === "decide"}
        <button type="button" class="button" onclick={() => decide("rejected")}>{t("p.documents.pid.send_back")}</button>
      {/if}
    </form>
  {/if}

  <form class="surface stack" onsubmit={lookup} aria-labelledby="when-h">
    <h2 id="when-h">{t("p.documents.pid.what_was_in_force_on")}</h2>
    <label>{t("p.documents.pid.date")} <input type="date" bind:value={asOf} /></label>
    <button class="button" type="submit">{t("p.documents.pid.look_up")}</button>
    {#if inForce}
      <p data-testid="in-force">
        {#if inForce.in_force}{t("p.documents.pid.version_was_in_force_on", { version: inForce.in_force.version, on: formatDate(inForce.on) })}{:else}{t("p.documents.pid.nothing_was_in_force_on", { on: formatDate(inForce.on) })}{/if}
      </p>
    {/if}
  </form>
{/if}

<style>
  .body { white-space: pre-wrap; }
  .link { background: none; border: 0; padding: 0; color: inherit; text-decoration: underline; cursor: pointer; font: inherit; }
  .link[aria-current="true"] { font-weight: 700; }
</style>

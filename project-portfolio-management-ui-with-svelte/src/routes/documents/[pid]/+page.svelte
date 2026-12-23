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
  import { Openings } from "#lib/openings.js";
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

  // Only the latest version asked for may show, or say that it failed: an answer for one since left is dropped (AU-179).
  let read = 0;
  /** Whether a version the reader asked for is on its way. */
  let opening = false;

  // Only the latest of overlapping reads may show (AU-181).
  let loadTurn = 0;
  /**
   * Read the document again, and the version that matters now. `from` is the version that was on the screen when this was
   * asked for: if the reader has opened another since, theirs stays.
   */
  async function load(from: string | undefined = undefined) {
    let mine = read;
    const turn = ++loadTurn;
    try {
      const now = await ppm.document(pid);
      if (turn !== loadTurn) return;
      doc = now;
      // A version on its way sees to this itself, once it is here or given up.
      if (opening) return;
      if (selected?.pid !== from) return void (await refresh());
      const v = inFlight(doc) ?? doc.versions.find((x) => x.status === "effective") ?? doc.versions.at(-1) ?? null;
      mine = ++read;
      const answer = v ? await ppm.documentVersion(pid, v.version) : null;
      if (turn !== loadTurn) return;
      if (mine !== read) return;
      if (answer) show(answer);
      error = null;
    } catch (err) {
      if (turn !== loadTurn) return;
      if (mine === read) error = errorText(err, "p.documents.pid.could_not_load_the_document");
    }
  }

  /** Read the version on the screen again if the document now gives it another status: a draft sent for review is final. */
  async function refresh() {
    const now = doc?.versions.find((v) => v.pid === selected?.pid);
    if (!now || now.status === selected?.status) return;
    const mine = ++read;
    try {
      const answer = await ppm.documentVersion(pid, now.version);
      if (mine === read) show(answer);
    } catch (err) {
      if (mine === read) error = errorText(err, "p.documents.pid.could_not_load_the_document");
    }
  }

  const openings = new Openings<{ text: string; summary: string }>();
  /** Put a version on the screen. A box of the draft already there is filled only if nothing was typed in it since. */
  function show(answer: DocumentVersion) {
    const same = selected?.pid === answer.pid && isEditable(answer);
    if (!same || text === (selected?.body ?? "")) text = answer.body ?? "";
    if (!same || summary === (selected?.change_summary ?? "")) summary = answer.change_summary ?? "";
    if (!same) openings.open(answer.pid, { text, summary });
    selected = answer;
  }
  /** Whether the draft on the screen differs from what is stored. */
  const dirty = $derived(unsaved(selected, text, summary));

  /**
   * Open another version. Typed text is lost only when the reader says so, also when it was typed while the version was on
   * its way; a failed read leaves it. Choosing the version on the screen drops one still on its way.
   */
  async function open(v: DocumentVersion) {
    if (v.pid === selected?.pid) {
      if (!opening) return;
      read += 1;
      opening = false;
      return refresh();
    }
    const agreed = { text, summary };
    if (dirty && !(await askConfirm(t("p.documents.pid.switch_unsaved")))) return;
    notice = null;
    opening = true;
    const mine = ++read;
    try {
      const answer = await ppm.documentVersion(pid, v.version);
      if (mine !== read) return;
      const typedSince = dirty && (text !== agreed.text || summary !== agreed.summary);
      if (typedSince && !(await askConfirm(t("p.documents.pid.switch_unsaved")))) return;
      if (mine !== read) return;
      show(answer);
      error = null;
    } catch (err) {
      if (mine === read) error = errorText(err, "p.documents.pid.could_not_load_the_document");
    } finally {
      if (mine === read) {
        opening = false;
        await refresh();
      }
    }
  }
  onMount(() => void load());

  /** One action at a time, its re-read included: the re-read of an earlier save would put back text older than the next one's. */
  let busy = $state(false);

  async function run(work: () => Promise<unknown>, done: string) {
    busy = true;
    const from = selected?.pid;
    // Cleared before, not after: by then the line may hold the error of a version opened meanwhile.
    error = null;
    try {
      await work();
      notice = done;
      await load(from);
    } catch (err) {
      notice = null;
      error = errorText(err, "p.documents.pid.that_did_not_work");
    } finally {
      busy = false;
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

  /** Text being sent for review: the boxes are read-only, as what is typed then could not go with it. */
  let sending = $state(false);

  async function store(v: DocumentVersion) {
    const sent = { body: text, change_summary: summary };
    const opening = openings.sent({ text, summary });
    await ppm.editDocumentVersion(pid, v.version, sent);
    if (selected?.pid === v.pid) selected = { ...selected, ...sent };
    // This draft may have been left and opened again meanwhile, with the text stored before.
    ({ text, summary } = opening.refill({ text, summary }));
  }
  const save = () => selected && run(() => store(selected!), t("p.plans.pid.calendar.saved"));
  async function send() {
    const ref = approverRef(approver);
    if (!ref || !flight) {
      error = t("p.documents.pid.enter_the_approver_s_id");
      return;
    }
    // What is reviewed is what is on the screen: changed text is saved first, and nothing is sent if that fails.
    const version = flight.version;
    const draft = dirty ? selected : null;
    sending = true;
    await run(async () => {
      if (draft) await store(draft);
      await ppm.submitDocumentVersion(pid, version, { approver_ref: ref });
    }, t("p.documents.pid.sent_for_review"));
    sending = false;
  }
  const decide = (decision: "approved" | "rejected") =>
    flight?.approval_pid && run(() => ppm.decideApproval(flight!.approval_pid!, { decision, comment: decision === "rejected" ? t("p.documents.pid.needs_changes") : undefined }), decision === "approved" ? t("p.documents.pid.approved") : t("p.documents.pid.sent_back_to_draft"));
  const effective = () => flight && run(() => ppm.makeDocumentVersionEffective(pid, flight!.version), t("p.documents.pid.in_force_from_today"));
  const nextDraft = () => run(() => ppm.newDocumentVersion(pid), t("p.documents.pid.next_draft_started"));
  let lookupTurn = 0;
  async function lookup(e: SubmitEvent) {
    e.preventDefault();
    const turn = ++lookupTurn;
    try {
      const answer = await ppm.documentInForce(pid, asOf || undefined);
      if (turn !== lookupTurn) return;
      inForce = answer;
    } catch (err) {
      if (turn !== lookupTurn) return;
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
        <label>{t("p.documents.pid.what_changed")} <input bind:value={summary} maxlength="500" readonly={sending} /></label>
        <label>{t("p.documents.pid.text")} <textarea bind:value={text} rows="10" maxlength="200000" readonly={sending}></textarea></label>
        <button type="button" class="button" onclick={save} disabled={busy}>{t("p.documents.pid.save_draft")}</button>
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
      <button class="button primary" type="submit" disabled={busy}>{ACTION_LABEL[next]}</button>
      {#if next === "decide"}
        <button type="button" class="button" onclick={() => decide("rejected")} disabled={busy}>{t("p.documents.pid.send_back")}</button>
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

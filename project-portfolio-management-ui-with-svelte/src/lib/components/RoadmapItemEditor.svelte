<!--
  One roadmap item's fields in Lily's RecordEditor (`@lilydesignsystem/svelte-record-editor`): a local draft, each
  problem beside its own field with focus on the first, and only what changed handed back. It sends nothing. The rules
  are `itemFieldProblems` in `src/lib/product-roadmap-view.ts`, the same ones that adding an item uses. The draft is made
  when the editor opens, so reading the roadmap again never replaces what is being typed.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import RecordEditor, { createRecordDraft, type RecordField } from "@lilydesignsystem/svelte-record-editor";
  import { t, tDynamic } from "#lib/i18n.svelte.js";
  import { PHASE_MAX, TEXT_MAX, TITLE_MAX, itemFieldProblems, itemValues, type ItemForm, type ItemKey } from "#lib/product-roadmap-view.js";

  let {
    form,
    label,
    organizations,
    busy = false,
    onsave,
    oncancel,
  }: {
    /** The item's fields when the editor opens. */
    form: ItemForm;
    /** The form's accessible name. */
    label: string;
    /** The organizations offered, by id and shown name. */
    organizations: { value: string; label: string }[];
    busy?: boolean;
    /** The changed fields' new values; none when nothing changed. */
    onsave: (patch: Partial<Record<ItemKey, string>>) => void;
    oncancel: () => void;
  } = $props();

  const check = (key: ItemKey) => (value: string) =>
    itemFieldProblems(key, value)
      .map((p) => tDynamic(p))
      .join(" ") || undefined;

  const draft = untrack(() => {
    const fields: RecordField<ItemKey>[] = [
      { key: "title", kind: "text", label: t("p.product_roadmap.f_title"), attributes: { maxlength: TITLE_MAX } },
      { key: "description", kind: "paragraph", label: t("p.product_roadmap.f_description"), attributes: { rows: 2, maxlength: TEXT_MAX } },
      { key: "expected_outcome", kind: "paragraph", label: t("p.product_roadmap.f_outcome"), attributes: { rows: 2, maxlength: TEXT_MAX } },
      { key: "phase", kind: "text", label: t("p.product_roadmap.f_phase"), attributes: { maxlength: PHASE_MAX } },
      { key: "tags", kind: "text", label: t("p.product_roadmap.f_tags") },
      { key: "details", kind: "paragraph", label: t("p.product_roadmap.f_details"), attributes: { rows: 4 } },
    ];
    if (organizations.length > 0)
      fields.push({ key: "organizations", kind: "set", label: t("p.product_roadmap.f_orgs"), options: organizations });
    return createRecordDraft(
      fields.map((f) => ({ ...f, validate: check(f.key) })),
      itemValues(form),
    );
  });

  /** Whether the draft holds text that leaving would lose (RE-46). */
  export function typed(): boolean {
    return draft.changed.length > 0;
  }
</script>

<RecordEditor
  {draft}
  {label}
  {busy}
  onconfirm={({ patch }) => onsave(patch)}
  {oncancel}
>
  {#snippet actions({ cancel })}
    <!-- The app's own buttons: the editor's defaults carry no class that the app styles. -->
    <div class="record-editor-actions">
      <button class="button" type="submit" aria-disabled={busy}>{t("p.product_roadmap.save_item")}</button>
      <button class="button" type="button" aria-disabled={busy} onclick={cancel}>{t("p.product_roadmap.cancel")}</button>
    </div>
  {/snippet}
</RecordEditor>

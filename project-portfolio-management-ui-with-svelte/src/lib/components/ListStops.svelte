<!--
  Under a list or a chooser the service cut: how many it holds, and that there may be more (AU-183). `at` is null when it is whole.
-->
<script lang="ts">
  import { t } from "#lib/i18n.svelte.js";
  import { formatInteger } from "#lib/locale-format.js";

  interface Props {
    at: number | null | undefined;
  }
  let { at }: Props = $props();
</script>

{#if at}<p class="small muted" role="note" data-testid="list-stops">{t("p.common.list_stops", { n: formatInteger(at) })}</p>{/if}

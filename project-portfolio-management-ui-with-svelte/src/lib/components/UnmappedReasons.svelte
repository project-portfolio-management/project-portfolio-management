<!--
  Why an import left things out: each with what it is about in the file. The service's own sentences are marked as English.
-->
<script lang="ts">
  import ServiceText from "#lib/components/ServiceText.svelte";
  import type { UnmappedReason } from "#lib/import-view.js";

  interface Props {
    reasons: readonly UnmappedReason[];
  }
  let { reasons }: Props = $props();
</script>

<ul>
  {#each reasons as r, i (i)}
    <li>{#if r.about}{r.about}: {/if}{#if r.fromService}<ServiceText text={r.text} />{:else}{r.text}{/if}</li>
  {/each}
</ul>

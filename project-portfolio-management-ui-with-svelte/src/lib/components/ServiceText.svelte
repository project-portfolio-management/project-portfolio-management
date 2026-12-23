<!--
  A sentence the service wrote. The service writes English only, so it is marked as English: a screen reader reads it with an
  English voice, and it runs from left to right on a page that does not (AU-145). Not for what a person wrote.
-->
<script lang="ts">
  interface Props {
    text: string | null | undefined;
  }
  let { text }: Props = $props();
</script>

{#if text}<span lang="en" dir="ltr">{text}</span>{/if}

<script lang="ts">
  import { scrolls } from "../lib/scrolls";
  import { ide } from "../lib/ide.svelte";
  import { t } from "../lib/strings";

  let box: HTMLPreElement;
  let follow = true;
  // Stays at the end, unless the person has scrolled up to read something.
  $effect(() => {
    void ide.output;
    if (follow) box.scrollTop = box.scrollHeight;
  });
</script>

<pre
  bind:this={box}
  class={["scroll", !ide.output.length && "quiet"]}
  use:scrolls
  onscroll={() => (follow = box.scrollTop + box.clientHeight > box.scrollHeight - 20)}>{ide.output.length ? ide.output.join("\n") : t.noOutput}</pre>

<style>
  pre { height: 100%; margin: 0; padding: 4px 16px 12px; font: 12px/1.5 var(--mono); user-select: text; white-space: pre-wrap; overflow-wrap: anywhere; }
</style>

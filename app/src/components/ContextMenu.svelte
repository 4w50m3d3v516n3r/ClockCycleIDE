<script lang="ts">
  import type { ComponentProps } from "svelte";
  import Menu from "./Menu.svelte";

  let props: ComponentProps<typeof Menu> = $props();
  let box: HTMLElement;
</script>

<svelte:window onpointerdowncapture={(e) => !box.contains(e.target as Node) && props.onclose(null)} onblur={() => props.onclose(null)} />

<div bind:this={box}><Menu {...props} /></div>

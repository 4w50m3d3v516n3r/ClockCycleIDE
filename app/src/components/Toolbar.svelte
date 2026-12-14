<script lang="ts">
  import { toolbar } from "../lib/commands";
  import { keyText, plain } from "../lib/menu";
  import { t } from "../lib/strings";
  import Icon from "./Icon.svelte";

  let bar: HTMLElement;
  let current = $state(0);

  /** One stop for the Tab key; the arrows go on from there. */
  function key(e: KeyboardEvent) {
    const step = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!step) return;
    const all = [...bar.querySelectorAll<HTMLButtonElement>("button:not(:disabled)")];
    all[(all.indexOf(document.activeElement as HTMLButtonElement) + step + all.length) % all.length]?.focus();
    e.preventDefault();
  }
  const all = $derived(toolbar());
  const usable = $derived(all.map((c) => c !== "-" && (c.enabled?.() ?? true)));
  const stop = $derived(usable[current] ? current : usable.indexOf(true));
</script>

<div bind:this={bar} class="bar" role="toolbar" aria-label={t.toolbar} tabindex="-1" onkeydown={key}>
  {#each all as c, i (i)}
    {#if c === "-"}
      <span class="gap"></span>
    {:else}
      {@const name = plain(c.label)}
      <!-- The editor keeps the focus: a click here is for what is chosen there. -->
      <button
        class={["plain", c.icon === "run" && "wide"]}
        title={c.keys?.[0] ? `${name} (${keyText(c.keys[0])})` : name}
        aria-label={name}
        disabled={!usable[i]}
        tabindex={stop === i ? 0 : -1}
        onfocus={() => (current = i)}
        onpointerdown={(e) => e.preventDefault()}
        onclick={() => c.run()}
      ><Icon name={c.icon!} />{#if c.icon === "run"}{name}{/if}</button>
    {/if}
  {/each}
</div>

<style>
  .bar { display: flex; align-items: center; gap: 1px; padding: 2px 6px 3px; background: var(--raised); border-bottom: 1px solid var(--line); overflow: hidden; }
  button { padding: 5px 6px; border-radius: 3px; flex: none; }
  .wide { display: flex; align-items: center; gap: 6px; line-height: 16px; padding: 5px 9px 5px 7px; }
  .gap { width: 1px; height: 18px; background: var(--line); margin: 0 5px; flex: none; }
</style>

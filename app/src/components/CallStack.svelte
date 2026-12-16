<script lang="ts">
  import { scrolls } from "../lib/scrolls";
  import { debug } from "../lib/debug.svelte";
  import { hex } from "../lib/format";
  import { ide } from "../lib/ide.svelte";
  import { t } from "../lib/strings";

  const frames = $derived(debug.stopped?.frames ?? []);
</script>

<div class={["scroll all", !debug.isStopped && "old"]} use:scrolls>
  {#each frames as f, i (i)}
    <button class={["plain", !f.ours && "quiet"]} aria-current={debug.frame === i} disabled={!debug.isStopped} onclick={() => debug.showFrame(i)} title={f.guess ? t.guessTip : (f.file ?? "")}>
      <span class="mark">{debug.frame === i ? (i ? "↪" : "➜") : ""}</span>
      <span class="name">{f.name}{#if f.guess}<span class="quiet">&ensp;{t.guess}</span>{/if}</span>
      <span class="where quiet">{f.file ? `${ide.inProject(f.file) ?? f.file.split("/").at(-1)}:${f.line}` : ""}</span>
      <span class="where quiet">${hex(f.address)}</span>
    </button>
  {:else}
    <p class="quiet">{t.noStack}</p>
  {/each}
</div>

<style>
  .all { height: 100%; padding: 2px 8px 8px; }
  .old { opacity: 0.6; }
  button { display: flex; gap: 10px; width: 100%; text-align: left; padding: 1px 6px; font-family: var(--mono); font-size: 12px; }
  button:disabled { opacity: 1; }
  .mark { width: 14px; flex: none; color: var(--warning); }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; }
  .where { white-space: nowrap; }
  p { padding: 4px 8px; }
</style>

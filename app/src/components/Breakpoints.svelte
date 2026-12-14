<script lang="ts">
  import type { Breakpoint } from "../lib/api";
  import { debug } from "../lib/debug.svelte";
  import { ide } from "../lib/ide.svelte";
  import { t } from "../lib/strings";

  const hits = (b: Breakpoint) => (b.hits.rule === "always" ? "" : t.hitRules[b.hits.rule](b.hits.n));

  function show(b: Breakpoint) {
    if (b.kind === "line") void ide.showLine(b.file, debug.lineOf(b));
    else debug.editing = b;
  }
</script>

<div class="all">
  <div class="tools">
    <button class="plain" onclick={() => ide.newBreakpoint()}>{t.newBreakpoint}</button>
    <button class="plain" disabled={!debug.breakpoints.length} onclick={() => debug.enableAll(!debug.breakpoints.some((b) => b.enabled))}>{t.switchAll}</button>
    <button class="plain" disabled={!debug.breakpoints.length} onclick={() => debug.removeAll()}>{t.deleteBreakpoints}</button>
  </div>
  <div class="scroll list">
    {#each debug.breakpoints as b (b.id)}
      {@const bound = debug.bound(b)}
      {@const name = debug.describe(b)}
      <div class={["row", debug.stopped?.breakpoints.includes(b.id) && "reached"]}>
        <input type="checkbox" checked={b.enabled} aria-label="{t.enabled}: {name}" onchange={(e) => debug.set({ ...b, enabled: e.currentTarget.checked })} />
        <button class="plain name" onclick={() => show(b)}>{name}</button>
        <span class="more quiet">
          {#if bound?.problem}<span class="problem">⚠ {bound.problem}</span>{/if}
          {#if b.condition}{t.when} <code>{b.condition}</code>{/if}
          {hits(b)}
        </span>
        <span class="quiet">{bound && !bound.problem ? t.hits(bound.count) : ""}</span>
        <button class="plain" aria-label="{t.editBreakpoint} {name}" title={t.editBreakpoint} onclick={() => (debug.editing = b)}>✎</button>
        <button class="plain" aria-label="{t.remove} {name}" title={t.remove} onclick={() => debug.remove(b)}>×</button>
      </div>
    {:else}
      <p class="quiet">{t.noBreakpoints}</p>
    {/each}
  </div>
</div>

<style>
  .all { height: 100%; display: flex; flex-direction: column; }
  .tools { flex: none; display: flex; gap: 4px; padding: 0 8px; }
  .tools button { padding: 1px 8px; font-size: 12px; }
  .list { flex: 1; min-height: 0; padding: 2px 8px 8px; }
  .row { display: flex; align-items: center; gap: 8px; padding: 0 6px; border-radius: 3px; }
  .row:hover { background: var(--hover); }
  .reached { background: #4a3f1c; }
  .row button { padding: 1px 6px; }
  .name { font-family: var(--mono); font-size: 12px; white-space: nowrap; }
  .more { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .problem { color: var(--warning); }
  p { padding: 4px 8px; }
</style>

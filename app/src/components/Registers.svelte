<script lang="ts">
  import { scrolls } from "../lib/scrolls";
  import type { RegisterName } from "../lib/api";
  import { debug } from "../lib/debug.svelte";
  import { hex } from "../lib/format";
  import { t } from "../lib/strings";

  const NAMES: [RegisterName, string, number][] = [["a", "A", 2], ["x", "X", 2], ["y", "Y", 2], ["sp", "SP", 2], ["pc", "PC", 4], ["flags", "FLAGS", 2]];
  const FLAGS = "NV-BDIZC";
  const r = $derived(debug.stopped?.registers);
  const before = $derived(debug.registersBefore);
  let editing = $state<{ name: RegisterName; text: string } | null>(null);
  const focus = (node: HTMLInputElement) => node.select();

  function finish(keep: boolean) {
    const e = editing;
    editing = null;
    if (e && keep) void debug.setRegister(e.name, e.text);
  }
</script>

<div class={["scroll all", !debug.isStopped && "old"]} use:scrolls>
  {#if r}
    <div class="registers">
      {#each NAMES as [name, label, digits] (name)}
        <div>
          <span class="quiet">{label}</span>
          {#if editing?.name === name}
            <input use:focus bind:value={editing.text} aria-label={label} onblur={() => finish(true)} onkeydown={(e) => (e.key === "Enter" || e.key === "Escape") && finish(e.key === "Enter")} />
          {:else}
            <button class={["plain", before && before[name] !== r[name] && "changed"]} disabled={!debug.isStopped} title={`${r[name]}. ${t.clickToChange}`} aria-label="{label} ${hex(r[name], digits)}" onclick={() => (editing = { name, text: `$${hex(r[name], digits)}` })}>${hex(r[name], digits)}</button>
          {/if}
        </div>
      {/each}
    </div>
    <div class="flags" aria-label={t.flags}>
      {#each FLAGS as f, i (i)}
        {@const bit = 128 >> i}
        <button
          class={["plain", r.flags & bit ? "set" : "quiet", before && (before.flags ^ r.flags) & bit && "changed"]}
          disabled={!debug.isStopped || f === "-" || f === "B"}
          title={t.flagNames[i]}
          aria-pressed={!!(r.flags & bit)}
          onclick={() => debug.setRegister("flags", String(r.flags ^ bit))}
        >{f}<br />{r.flags & bit ? 1 : 0}</button>
      {/each}
    </div>
    <p><span class="quiet">{t.rasterLine}</span> {r.line} <span class="quiet">${hex(r.line, 2)}</span>&emsp;<span class="quiet">{t.cycle}</span> {r.cycle}</p>
  {:else}
    <p class="quiet">{t.noRegisters}</p>
  {/if}
</div>

<style>
  .all { height: 100%; padding: 8px 12px; font-family: var(--mono); font-size: 13px; }
  .old { opacity: 0.6; }
  .registers { display: flex; flex-wrap: wrap; gap: 4px 16px; }
  .registers div { display: flex; align-items: center; gap: 4px; }
  button { font-family: inherit; padding: 1px 6px; }
  button:disabled { opacity: 1; }
  .changed { color: var(--bad) !important; }
  input { width: 92px; padding: 0 5px; }
  .flags { display: flex; margin: 8px 0; }
  .flags button { line-height: 1.35; text-align: center; padding: 2px 7px; }
  .set { font-weight: 700; }
</style>

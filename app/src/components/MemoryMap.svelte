<script lang="ts">
  import { scrolls } from "../lib/scrolls";
  import { hex, thousands } from "../lib/format";
  import { ide } from "../lib/ide.svelte";
  import { t } from "../lib/strings";

  const p = $derived(ide.plan);
  const ALL = 0x10000;
  /** What hides the RAM from the processor, or lets nobody use it. */
  const above = [
    { from: 0xd000, to: 0xe000, name: t.chips },
    { from: 0xe000, to: ALL, name: "KERNAL" },
  ];
  const marks = Array.from({ length: 17 }, (_, i) => i * 0x1000);
  const rows = $derived(p ? [...p.areas].sort((a, b) => a.from - b.from || a.to - b.to) : []);
  /** The SDK's places have their own line: they can lie in the free memory. */
  const lanes = $derived([
    { name: t.processor, areas: above.map((a) => ({ ...a, kind: "above" })) },
    { name: t.ram, areas: rows.filter((a) => a.kind !== "graphics") },
    { name: t.graphics, areas: rows.filter((a) => a.kind === "graphics") },
  ]);
  const kinds = $derived([...new Set(rows.map((a) => a.kind))]);
  const place = (a: { from: number; to: number }) => `$${hex(a.from)}–$${hex(a.to - 1)}`;
</script>

{#if p}
  <div class="scroll all" use:scrolls>
    {#if p.problems.length}
      <ul class="problems">{#each p.problems as x, i (i)}<li>{x}</li>{/each}</ul>
    {:else}
      <p class="quiet">{t.planGood}</p>
    {/if}
    <div class="map" role="img" aria-label={rows.map((a) => `${place(a)} ${a.name}`).join(", ")}>
      {#each lanes as l (l.name)}
        <span class="name quiet">{l.name}</span>
        <div class="lane">
          {#each l.areas as a, i (i)}
            <i class={a.kind} style:left="{(a.from / ALL) * 100}%" style:width="{((a.to - a.from) / ALL) * 100}%" title={`${a.name}\n${place(a)}, ${t.bytes(thousands(a.to - a.from))}`}>
              {#if (a.to - a.from) / ALL > 0.05 && a.kind === "above"}{a.name}{/if}
            </i>
          {/each}
        </div>
      {/each}
      <span></span>
      <div class="marks quiet">{#each marks as m (m)}<span style:left="{(m / ALL) * 100}%">{m % 0x2000 || m === ALL ? "" : hex(m)}</span>{/each}</div>
    </div>
    <table>
      <thead><tr><th></th><th>{t.address}</th><th class="number">{t.bytesHead}</th><th>{t.contents}</th></tr></thead>
      <tbody>
        {#each rows as a (`${a.from} ${a.name}`)}
          <tr><td><i class="key {a.kind}" title={t.kinds[a.kind]}></i></td><td class="mono">{place(a)}</td><td class="number">{thousands(a.to - a.from)}</td><td>{a.name}</td></tr>
        {/each}
      </tbody>
    </table>
    <p class="legend quiet">{#each kinds as k (k)}<span><i class="key {k}"></i>{t.kinds[k]}</span>{/each}</p>
  </div>
{:else}
  <p class="quiet none">{t.noSize}</p>
{/if}

<style>
  .all { height: 100%; padding: 8px 16px 16px; display: grid; gap: 10px; align-content: start; }
  .none { padding: 8px 16px; }
  .problems { color: var(--bad); padding-left: 18px; display: grid; gap: 4px; }
  .map { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 3px 10px; align-items: center; }
  .name { font-size: 12px; white-space: nowrap; }
  .lane { position: relative; height: 18px; background: var(--field); border-radius: 2px; }
  .lane i { position: absolute; top: 0; bottom: 0; min-width: 2px; border-radius: 2px; font-style: normal; font-size: 11px; line-height: 18px; text-align: center; overflow: hidden; border-right: 2px solid var(--field); }
  .marks { position: relative; height: 16px; font-family: var(--mono); font-size: 11px; }
  .marks span { position: absolute; border-left: 1px solid var(--line); padding-left: 3px; height: 14px; line-height: 14px; }
  .program { background: var(--series-1); }
  .variables { background: var(--series-2); }
  .graphics { background: var(--series-3); }
  .stack { background: var(--series-4); }
  .system { background: #77738c; }
  .free { background: none; box-shadow: inset 0 0 0 1px var(--line); }
  .above { background: var(--hover); color: var(--quiet); }
  .key { display: inline-block; width: 10px; height: 10px; border-radius: 2px; vertical-align: -1px; }
  table { width: auto; justify-self: start; }
  td, th { padding: 1px 14px 1px 0; text-align: left; }
  .number { text-align: right; }
  .mono { font-family: var(--mono); font-size: 12px; }
  .legend { display: flex; flex-wrap: wrap; gap: 4px 16px; font-size: 12px; }
  .legend .key { margin-right: 6px; }
</style>

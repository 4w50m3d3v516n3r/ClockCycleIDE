<script lang="ts">
  import { scrolls } from "../lib/scrolls";
  import { aboutPart, hex, thousands } from "../lib/format";
  import { ide } from "../lib/ide.svelte";
  import { t } from "../lib/strings";

  const m = $derived(ide.built?.memory);
  const segments = $derived(
    m
      ? [
          { id: "program", label: t.programPart, tip: t.programTip, from: m.start, to: m.fileEnd },
          { id: "variables", label: t.variablesPart, tip: t.variablesTip, from: m.fileEnd, to: m.end },
          { id: "free", label: t.freePart, tip: "", from: m.end, to: m.limit },
        ].filter((s) => s.to > s.from)
      : [],
  );
  const bytes = (s: { from: number; to: number }) => t.bytes(thousands(s.to - s.from));
  const most = $derived(Math.max(1, ...(m?.parts.map((p) => p.size) ?? [])));
  let filter = $state("");
  const symbols = $derived(m?.symbols.filter((s) => s.name.toLowerCase().includes(filter.toLowerCase())) ?? []);
</script>

{#if m}
  <div class="scroll all" use:scrolls>
    <section>
      <h3>{t.memory} <small class="quiet">{t.memoryMap(hex(m.start), hex(m.limit - 1))}</small></h3>
      <div class="bar" role="img" aria-label={segments.map((s) => `${s.label}: ${bytes(s)}`).join(", ")}>
        {#each segments as s (s.id)}
          <span class={s.id} style:flex-grow={s.to - s.from} title={`${s.label}: $${hex(s.from)}–$${hex(s.to - 1)}, ${bytes(s)}\n${s.tip}`}></span>
        {/each}
      </div>
      <ul>
        {#each segments as s (s.id)}
          <li title={s.tip}><i class={s.id}></i>{s.label} <strong>{thousands(s.to - s.from)}</strong></li>
        {/each}
        <li class="quiet">{t.zeroPage}: {m.zeroPage} / {m.zeroPageSize}</li>
        {#if m.high}<li class="quiet">{t.high}: {thousands(m.high)}</li>{/if}
      </ul>

      <h3>{t.whatTakes}</h3>
      <table>
        <tbody>
          {#each m.parts as p (p.name)}
            <tr>
              <td>{p.name} <span class="quiet">{aboutPart(p.name, ide.built!.name)}</span></td>
              <td class="number">{thousands(p.size)}</td>
              <td class="space"><span class="program" style:width="{(p.size / most) * 100}%"></span></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>
    <section>
      <div class="row">
        <h3>{t.biggest}</h3>
        <input bind:value={filter} placeholder={t.filter} aria-label={t.filter} spellcheck="false" />
      </div>
      <table>
        <thead><tr><th class="number">{t.bytesHead}</th><th>{t.address}</th><th>{t.name}</th></tr></thead>
        <tbody>
          {#each symbols as s (`${s.address} ${s.name}`)}
            <tr><td class="number">{thousands(s.size)}</td><td class="mono">${hex(s.address)}</td><td class="mono symbol" title={s.name}>{s.name}</td></tr>
          {/each}
        </tbody>
      </table>
    </section>
  </div>
{:else}
  <p class="quiet">{t.noSize}</p>
{/if}

<style>
  .all { height: 100%; padding: 6px 16px 16px; display: grid; grid-template-columns: repeat(auto-fit, minmax(380px, 1fr)); gap: 8px 32px; align-content: start; }
  section { display: grid; gap: 8px; align-content: start; min-width: 0; }
  h3 { margin-top: 4px; }
  small { font-weight: 400; margin-left: 6px; }
  .program { background: var(--series-1); }
  .variables { background: var(--series-2); }
  .free { background: var(--line); }
  .bar { display: flex; gap: 2px; height: 14px; }
  .bar span { flex-basis: 0; min-width: 2px; border-radius: 2px; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-wrap: wrap; gap: 2px 18px; }
  i { display: inline-block; width: 9px; height: 9px; border-radius: 2px; margin-right: 6px; }
  table { border-collapse: collapse; width: 100%; }
  th { text-align: left; font-weight: 400; color: var(--quiet); }
  td, th { padding: 1px 10px 1px 0; }
  .number { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .mono { font-family: var(--mono); font-size: 12px; }
  .symbol { max-width: 0; width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .space { width: 35%; }
  .space span { display: block; height: 8px; min-width: 1px; border-radius: 0 4px 4px 0; }
  .row { display: flex; justify-content: space-between; align-items: center; }
  .row input { padding: 1px 8px; }
  p { padding: 4px 16px; }
</style>

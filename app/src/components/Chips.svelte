<script lang="ts" module>
  // Stays when the window is closed and opened again.
  const view = $state({ chip: 0 });
</script>

<script lang="ts">
  // The VIC-II, the SID and both CIAs: each register and what it means.
  import { api, type Chip } from "../lib/api";
  import { debug } from "../lib/debug.svelte";
  import { hex } from "../lib/format";
  import { t } from "../lib/strings";

  let chips = $state.raw<Chip[]>([]);
  let problem = $state<string | null>(null);
  /** The values at the stop before. */
  let before = new Map<number, number>();
  let changed = $state.raw(new Set<number>());
  let round = -1;

  $effect(() => {
    const r = debug.round;
    if (!debug.isStopped) return;
    let late = false;
    api.debug.chips().then(
      (all) => {
        if (late) return;
        const now = new Map(all.flatMap((c) => c.rows.map((x) => [x.address, x.value] as const)));
        if (r !== round) {
          changed = new Set([...now].filter(([a, v]) => before.has(a) && before.get(a) !== v).map(([a]) => a));
          [before, round] = [now, r];
        }
        [chips, problem] = [all, null];
      },
      (e) => !late && (problem = String(e)),
    );
    return () => (late = true);
  });

  const chip = $derived(chips[view.chip]);
</script>

<div class={["all", !debug.isStopped && "old"]}>
  <div class="choose" role="tablist" aria-label={t.chips}>
    {#each chips as c, i (c.name)}
      <button role="tab" class="plain" aria-selected={view.chip === i} onclick={() => (view.chip = i)}>{c.name}</button>
    {/each}
  </div>
  <div class="scroll">
    {#if problem}
      <p class="quiet">{problem}</p>
    {:else if !debug.isStopped && !chips.length}
      <p class="quiet">{t.noRegisters}</p>
    {:else if chip}
      {#if chip.note}<p class="quiet note">{chip.note}</p>{/if}
      <table aria-label={chip.name}>
        <tbody>
          {#each chip.rows as r (r.address)}
            <tr>
              <td class="quiet">${hex(r.address)}</td>
              <td class={["value", changed.has(r.address) && "changed"]}>${hex(r.value, 2)}</td>
              <td>{r.name}</td>
              <td class="quiet">{r.meaning}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </div>
</div>

<style>
  .all { height: 100%; display: flex; flex-direction: column; font-size: 12px; }
  .old { opacity: 0.6; }
  .choose { display: flex; gap: 2px; padding: 4px 8px; border-bottom: 1px solid var(--line); }
  .choose button { padding: 1px 8px; }
  .choose [aria-selected="true"] { background: var(--hover); }
  .scroll { flex: 1; min-height: 0; overflow: auto; padding: 2px 8px 8px; }
  .note { margin: 4px 0; }
  table { border-collapse: collapse; }
  td { padding: 1px 10px 1px 0; white-space: nowrap; vertical-align: top; }
  td:first-child, .value { font-family: var(--mono); }
  td:last-child { white-space: normal; }
  .changed { color: var(--bad); }
  p { padding: 4px 0; }
</style>

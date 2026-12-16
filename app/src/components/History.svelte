<script lang="ts">
  import { scrolls } from "../lib/scrolls";
  // The instructions that the processor carried out last, the newest at the bottom.
  import { api, type Executed } from "../lib/api";
  import { debug } from "../lib/debug.svelte";
  import { hex } from "../lib/format";
  import { ide } from "../lib/ide.svelte";
  import { t } from "../lib/strings";

  const COUNT = 200;
  let all = $state.raw<Executed[]>([]);
  let problem = $state<string | null>(null);
  let box = $state<HTMLElement>();

  $effect(() => {
    void debug.round;
    if (!debug.isStopped) return;
    if (!debug.abilities.history) {
      [all, problem] = [[], t.noHistory];
      return;
    }
    let late = false;
    api.debug.history(COUNT).then(
      (h) => {
        if (late) return;
        [all, problem] = [h, null];
        // The newest is the most interesting.
        requestAnimationFrame(() => box && (box.scrollTop = box.scrollHeight));
      },
      (e) => !late && (problem = String(e)),
    );
    return () => (late = true);
  });

  /** Cycles before the stop. */
  const last = $derived(all.at(-1)?.cycle ?? 0);
  const place = (e: Executed) => (e.file ? `${ide.inProject(e.file) ?? e.file.split("/").at(-1)}:${e.line}` : "");
</script>

<div class={["scroll all", !debug.isStopped && "old"]} use:scrolls bind:this={box}>
  {#if problem}
    <p class="quiet">{problem}</p>
  {:else if !all.length}
    <p class="quiet">{t.noRegisters}</p>
  {:else}
    <table aria-label={t.historyWindow}>
      <thead>
        <tr><th title={t.cyclesBeforeTip}>{t.cyclesBefore}</th><th>{t.address}</th><th>{t.instruction}</th><th>A</th><th>X</th><th>Y</th><th>SP</th><th>{t.line}</th></tr>
      </thead>
      <tbody>
        {#each all as e, i (i)}
          {@const r = e.registers}
          <tr class={[!e.file && "quiet"]}>
            <td class="number">{last - e.cycle}</td>
            <td>${hex(r.pc)}</td>
            <td>{e.label ? `${e.label}: ` : ""}{e.text}</td>
            <td>{hex(r.a, 2)}</td>
            <td>{hex(r.x, 2)}</td>
            <td>{hex(r.y, 2)}</td>
            <td>{hex(r.sp, 2)}</td>
            <td>{#if e.file}<button class="plain link" onclick={() => debug.showLine(e.file!, e.line)}>{place(e)}</button>{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</div>

<style>
  .all { height: 100%; padding: 2px 8px 8px; font-family: var(--mono); font-size: 12px; }
  .old { opacity: 0.6; }
  table { border-collapse: collapse; }
  th { text-align: left; font-weight: 400; color: var(--quiet); position: sticky; top: 0; background: var(--ground); }
  td, th { padding: 0 10px 0 0; white-space: nowrap; }
  .number { text-align: right; }
  .link { padding: 0; font: inherit; text-decoration: underline; }
  p { padding: 4px 0; }
</style>

<script lang="ts">
  import { untrack } from "svelte";
  import { api, type CodeLine } from "../lib/api";
  import { debug } from "../lib/debug.svelte";
  import { dialogs } from "../lib/dialog.svelte";
  import { baseName, hex } from "../lib/format";
  import { ide } from "../lib/ide.svelte";
  import { t } from "../lib/strings";

  const BEFORE = 60;
  const MANY = 260;
  let lines = $state.raw<CodeLine[]>([]);
  let chosen = $state<number | null>(null);
  let text = $state("");
  let box: HTMLElement;
  let reading = false;

  const here = $derived(debug.stopped?.frames[debug.frame]?.address ?? null);
  const pc = $derived(debug.stopped?.registers.pc ?? null);

  // After every stop: the place where the program is, read anew, because programs change themselves.
  $effect(() => {
    void debug.round;
    const at = here;
    if (debug.isStopped && at !== null) untrack(() => void show(at));
  });

  async function show(at: number) {
    const seen = lines.some((l) => l.address === at);
    const first = seen ? lines[0]!.address : null;
    const all = await debug.code(at, seen ? Math.max(BEFORE, lines.findIndex((l) => l.address === at)) : BEFORE, MANY).catch(() => null);
    if (!all) return;
    const y = box.scrollTop;
    lines = all;
    chosen = at;
    setTimeout(() => {
      const row = box.querySelector<HTMLElement>(`[data-at="${at}"]`);
      if (!row) return;
      if (first === lines[0]?.address) box.scrollTop = y;
      const top = row.offsetTop - box.scrollTop;
      if (top < 20 || top > box.clientHeight - 60) box.scrollTop = row.offsetTop - box.clientHeight / 3;
    });
  }

  /** More at the end that is near. */
  async function scroll() {
    if (reading || !debug.isStopped || !lines.length) return;
    const [first, last] = [lines[0]!, lines.at(-1)!];
    const down = box.scrollTop + box.clientHeight > box.scrollHeight - 300 && last.address + last.bytes.length < 0x10000;
    if (!down && !(box.scrollTop < 200 && first.address > 0)) return;
    reading = true;
    try {
      if (down) lines = [...lines, ...(await debug.code(last.address + last.bytes.length, 0, 200))];
      else {
        const more = (await debug.code(first.address, 100, 101)).filter((l) => l.address < first.address);
        const before = box.scrollHeight;
        lines = [...more, ...lines];
        setTimeout(() => (box.scrollTop += box.scrollHeight - before));
      }
    } catch {
      // It runs again; the next stop shows everything anew.
    }
    reading = false;
  }

  async function go() {
    try {
      await show(await api.debug.address(text, debug.frame));
    } catch (e) {
      await dialogs.tell(t.disassembly, e);
    }
  }

  function key(e: KeyboardEvent) {
    const i = lines.findIndex((l) => l.address === chosen);
    const to = e.key === "ArrowDown" ? i + 1 : e.key === "ArrowUp" ? i - 1 : -1;
    if (to < 0 || !lines[to]) return;
    chosen = ide.address = lines[to]!.address;
    box.querySelector(`[data-at="${chosen}"]`)?.scrollIntoView({ block: "nearest" });
    e.preventDefault();
  }

  function choose(a: number) {
    chosen = ide.address = a;
  }
</script>

<div class={["all", !debug.isStopped && "old"]}>
  <div class="tools"><label>{t.address}: <input bind:value={text} placeholder="main, $0801" disabled={!debug.isStopped} onkeydown={(e) => e.key === "Enter" && go()} /></label></div>
  <!-- A grid: an instruction is a row with its gutter, address, bytes and text; labels and source lines are rows between them. -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_no_noninteractive_tabindex -->
  <div
    class="scroll list"
    bind:this={box}
    onscroll={scroll}
    onkeydown={key}
    role="grid"
    aria-label={t.disassembly}
    aria-activedescendant={chosen === null ? undefined : `at-${chosen}`}
    tabindex="0"
  >
    {#each lines as l, i (l.address)}
      {@const stop = debug.atAddress(l.address)}
      {#if l.label}<div class="label" role="row"><span role="gridcell">{l.label}:</span></div>{/if}
      {#if l.file && (l.line !== lines[i - 1]?.line || l.file !== lines[i - 1]?.file)}
        <div role="row"><div role="gridcell">
          <button class="plain source" tabindex="-1" onclick={() => ide.showLine(l.file!, debug.toEditor(l.file!, l.line))}>{baseName(l.file)}:{l.line}&ensp;{ide.sourceLine(l.file, l.line)}</button>
        </div></div>
      {/if}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <div
        class={["row", l.address === pc && "current", l.address === here && here !== pc && "caller"]}
        role="row"
        id="at-{l.address}"
        aria-selected={chosen === l.address}
        tabindex="-1"
        data-at={l.address}
        onclick={() => choose(l.address)}
      >
        <span class="gcell" role="gridcell">
          <button class="plain gutter" tabindex="-1" aria-label="{t.toggleBreakpoint} ${hex(l.address)}" onclick={() => debug.toggle({ kind: "address", address: l.address })}>
            <span class={["dot", stop && "stop", stop && !stop.enabled && "off"]}></span>{#if l.address === pc}<span class="arrow">➜</span>{/if}
          </button>
        </span>
        <span class="quiet" role="gridcell">{hex(l.address)}</span>
        <span class="bytes" role="gridcell">{l.bytes.map((b) => hex(b, 2)).join(" ")}</span>
        <span class="text" role="gridcell">{l.text}</span>
      </div>
    {/each}
  </div>
</div>

<style>
  .all { position: absolute; inset: 0; display: flex; flex-direction: column; background: var(--ground); }
  .old { opacity: 0.6; }
  .tools { flex: none; padding: 4px 10px; font-size: 12px; border-bottom: 1px solid var(--line); }
  .tools input { width: 190px; padding: 1px 6px; font-family: var(--mono); }
  .list { flex: 1; min-height: 0; font: 13px/19px var(--mono); position: relative; outline-offset: -2px; }
  .row { display: flex; gap: 16px; white-space: pre; cursor: default; }
  .row[aria-selected="true"] { background: #26243a; }
  .row.current { background: #4a3f1c; }
  .row.caller { background: #243a26; }
  .gcell { display: flex; flex: none; margin-right: -10px; }
  .gutter { width: 36px; padding: 0; border: 0; border-radius: 0; display: flex; align-items: center; gap: 3px; padding-left: 5px; flex: none; }
  .dot { width: 11px; height: 11px; border-radius: 50%; }
  .gutter:hover .dot { background: #7a3b45; }
  .dot.stop { background: #e0485a; }
  .dot.off { background: none; border: 1.5px solid #e0485a; }
  .arrow { color: var(--warning); }
  .bytes { width: 74px; color: #9894b0; }
  /* On the coloured rows the quiet text must stay readable (4.5 : 1). */
  .row.current .quiet, .row.current .bytes, .row.caller .quiet, .row.caller .bytes { color: #d2cee6; }
  .label { padding: 6px 0 0 36px; color: #7fd0c6; white-space: pre; }
  .source { display: block; width: 100%; text-align: left; font: inherit; color: var(--quiet); padding: 0 0 0 36px; border: 0; white-space: pre; overflow: hidden; text-overflow: ellipsis; }
</style>

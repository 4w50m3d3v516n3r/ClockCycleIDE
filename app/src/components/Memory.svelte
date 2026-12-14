<script lang="ts" module>
  import type { Bank } from "../lib/api";
  // Stays when the window is closed and opened again.
  const view = $state<{ bank: Bank; text: string; screen: boolean; top: number }>({ bank: "cpu", text: "$0400", screen: true, top: 0x0400 / 16 });
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { debug } from "../lib/debug.svelte";
  import { dialogs } from "../lib/dialog.svelte";
  import { character, hex } from "../lib/format";
  import { t } from "../lib/strings";

  const ROW = 18;
  const ROWS = 0x1000;
  let box: HTMLElement;
  let height = $state(200);
  let top = $state(view.top);
  let bytes = $state.raw<{ first: number; data: number[] }>({ first: 0, data: [] });
  /** What was there at the stop before. */
  let before = $state.raw(new Map<number, number>());
  let now = new Map<number, number>();
  let round = -1;
  let digits = $state<{ at: number; text: string } | null>(null);
  const count = $derived(Math.ceil(height / ROW) + 1);

  onMount(() => {
    box.scrollTop = view.top * ROW;
  });

  $effect(() => {
    const first = top * 16;
    const n = Math.min(0x10000 - first, count * 16);
    const r = debug.round;
    const bank = view.bank;
    if (!debug.isStopped) return;
    let late = false;
    api.debug.read(bank, first, n).then(
      (data) => {
        if (late) return;
        if (r !== round) {
          [before, now, round] = [now, new Map(), r];
        }
        data.forEach((b, i) => now.set(first + i, b));
        bytes = { first, data };
      },
      () => {},
    );
    return () => (late = true);
  });

  function scroll() {
    top = view.top = Math.min(ROWS - 1, Math.floor(box.scrollTop / ROW));
  }

  async function go() {
    try {
      const at = await api.debug.address(view.text, debug.frame);
      box.scrollTop = Math.floor(at / 16) * ROW;
      scroll();
    } catch (e) {
      await dialogs.tell(t.memoryWindow, e);
    }
  }

  function bank(e: Event) {
    view.bank = (e.currentTarget as HTMLSelectElement).value as Bank;
    [before, now] = [new Map(), new Map()];
  }

  function type(e: KeyboardEvent, at: number) {
    const go = (n: number) => {
      digits = null;
      box.querySelector<HTMLElement>(`[data-at="${n}"]`)?.focus();
    };
    const steps: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -16, ArrowDown: 16 };
    if (steps[e.key]) go(at + steps[e.key]!);
    else if (e.key === "Escape") digits = null;
    else if (/^[0-9a-f]$/i.test(e.key) && !e.ctrlKey && !e.altKey && debug.isStopped) {
      const text = digits?.at === at ? digits.text + e.key : e.key;
      if (text.length < 2) digits = { at, text };
      else {
        void debug.write(view.bank, at, [parseInt(text, 16)]);
        go(at + 1);
      }
    } else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<div class={["all", !debug.isStopped && "old"]}>
  <div class="tools">
    <label>{t.address}: <input bind:value={view.text} onkeydown={(e) => e.key === "Enter" && go()} disabled={!debug.isStopped} /></label>
    <select value={view.bank} onchange={bank} aria-label={t.bank}>
      {#each Object.entries(t.banks) as [id, name] (id)}<option value={id}>{name}</option>{/each}
    </select>
    <label><input type="checkbox" bind:checked={view.screen} /> {t.screenCodes}</label>
  </div>
  <div class="scroll list" bind:this={box} bind:clientHeight={height} onscroll={scroll}>
    <div style:height="{ROWS * ROW}px" style:padding-top="{(bytes.first / 16) * ROW}px">
      {#each { length: Math.ceil(bytes.data.length / 16) } as _, line (line)}
        {@const first = bytes.first + line * 16}
        {@const row = bytes.data.slice(line * 16, line * 16 + 16)}
        <div class="row">
          <span class="quiet">{hex(first)}</span>
          <span class="bytes">
            {#each row as b, i (i)}
              {@const at = first + i}
              <button
                class={["plain", before.has(at) && before.get(at) !== b && "changed", b === 0 && "quiet"]}
                data-at={at}
                tabindex={line === 0 && i === 0 ? 0 : -1}
                aria-label="${hex(at)}: ${hex(b, 2)}"
                onkeydown={(e) => type(e, at)}
                onblur={() => (digits = null)}
              >{digits?.at === at ? `${digits.text}_` : hex(b, 2)}</button>
            {/each}
          </span>
          <span class="characters">{row.map((b) => character(b, view.screen)).join("")}</span>
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .all { height: 100%; display: flex; flex-direction: column; }
  .old { opacity: 0.6; }
  .tools { flex: none; display: flex; gap: 10px; align-items: center; padding: 0 10px 4px; font-size: 12px; }
  .tools input:not([type]), .tools select { padding: 1px 6px; }
  .tools input:not([type]) { width: 130px; font-family: var(--mono); }
  .list { flex: 1; min-height: 0; padding: 0 10px; font: 12px/18px var(--mono); }
  .row { display: flex; gap: 14px; height: 18px; white-space: pre; }
  .bytes { display: flex; }
  .bytes button { font: inherit; padding: 0; width: 22px; height: 18px; border: 0; border-radius: 2px; }
  .bytes button:focus { background: var(--accent-strong); color: #fff; outline: none; }
  .bytes button:nth-child(8) { margin-right: 8px; }
  .changed { color: var(--bad); }
  .characters { color: var(--quiet); }
</style>

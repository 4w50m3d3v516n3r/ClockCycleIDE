<script lang="ts">
  import { scrolls } from "../lib/scrolls";
  import { debug, type Row } from "../lib/debug.svelte";
  import { t } from "../lib/strings";
  import Variables from "./Variables.svelte";

  let rows = $state.raw<Row[]>([]);
  let text = $state("");
  const empty = (name: string, value: string): Row => ({ name, path: name, kind: "", value, expandable: false, address: null, missing: true, changed: false });

  $effect(() => {
    void debug.round;
    const names = debug.watches;
    if (!debug.isStopped) {
      if (!debug.on) rows = names.map((n) => empty(n, ""));
      return;
    }
    let late = false;
    void Promise.all(names.map((n) => debug.evaluate(n).catch((e) => empty(n, String(e))))).then((v) => !late && (rows = v));
    return () => (late = true);
  });

  function rename(i: number, name: string) {
    debug.setWatches(name ? debug.watches.map((w, j) => (i === j ? name : w)) : debug.watches.filter((_, j) => i !== j));
  }

  function add() {
    const name = text.trim();
    text = "";
    if (name) debug.setWatches([...debug.watches, name]);
  }
</script>

<div class={["scroll all", debug.state === "running" && "old"]} use:scrolls>
  <Variables {rows} onrename={rename} />
  <input bind:value={text} placeholder={t.addWatch} aria-label={t.addWatch} onkeydown={(e) => e.key === "Enter" && add()} onblur={add} />
</div>

<style>
  .all { height: 100%; padding: 2px 8px 8px; }
  .old { opacity: 0.6; }
  input { width: min(100%, 320px); margin-top: 5px; padding: 2px 6px; font-family: var(--mono); font-size: 12px; }
</style>

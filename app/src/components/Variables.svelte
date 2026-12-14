<script lang="ts">
  // Values in a tree: for Locals and Watch.
  import { untrack } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { debug, type Row } from "../lib/debug.svelte";
  import { t } from "../lib/strings";

  interface Props {
    rows: Row[];
    /** For watches: the name can be changed. */
    onrename?: (index: number, text: string) => void;
  }
  let { rows, onrename }: Props = $props();

  /** The open ones, by their path, with what is inside. */
  const open = new SvelteMap<string, Row[]>();
  let editing = $state<{ path: string; what: "name" | "value"; text: string } | null>(null);
  let box: HTMLElement;

  // After a stop everything that is open is read again.
  $effect(() => {
    void rows;
    untrack(() => {
      for (const path of open.keys()) void read(path);
    });
  });

  async function read(path: string) {
    const children = await debug.children(path).catch(() => null);
    if (!open.has(path)) return;
    if (children) open.set(path, children);
    else open.delete(path);
  }

  function toggle(r: Row) {
    if (open.has(r.path)) open.delete(r.path);
    else if (r.expandable) {
      open.set(r.path, []);
      void read(r.path);
    }
  }

  function edit(r: Row, what: "name" | "value") {
    // What is behind the dollar sign is the same number once more.
    editing = { path: r.path, what, text: what === "name" ? r.name : r.value.replace(/ \(\$[0-9A-F]+\)$/, "") };
    setTimeout(() => box.querySelector<HTMLInputElement>("input")?.select());
  }

  function finish(index: number, keep: boolean) {
    const e = editing;
    if (!e) return;
    editing = null;
    if (!keep) return;
    if (e.what === "name") onrename?.(index, e.text.trim());
    else void debug.assign(e.path, e.text.trim());
  }

  function key(e: KeyboardEvent, r: Row, index: number, level: number) {
    const all = [...box.querySelectorAll<HTMLElement>('[role="treeitem"]')];
    const now = all.indexOf(e.currentTarget as HTMLElement);
    if ((e.target as HTMLElement).tagName === "INPUT") return;
    if (e.key === "ArrowDown") all[now + 1]?.focus();
    else if (e.key === "ArrowUp") all[now - 1]?.focus();
    else if (e.key === "ArrowRight" && !open.has(r.path)) toggle(r);
    else if (e.key === "ArrowLeft" && open.has(r.path)) toggle(r);
    else if ((e.key === "F2" || e.key === "Enter") && !r.missing) edit(r, "value");
    else if (e.key === "Delete" && onrename && level === 0) onrename(index, "");
    else return;
    e.preventDefault();
  }

  const focus = (node: HTMLInputElement) => node.focus();
</script>

{#snippet field(index: number)}
  <input
    use:focus
    bind:value={editing!.text}
    aria-label={editing!.what === "name" ? t.expression : t.newValue}
    onblur={() => finish(index, true)}
    onkeydown={(e) => {
      if (e.key === "Enter" || e.key === "Escape") {
        e.stopPropagation();
        finish(index, e.key === "Enter");
      }
    }}
  />
{/snippet}

{#snippet list(all: Row[], level: number)}
  {#each all as r, i (`${i} ${r.path}`)}
    <div class="row" role="treeitem" aria-selected="false" aria-level={level + 1} aria-expanded={r.expandable ? open.has(r.path) : undefined} tabindex="0" onkeydown={(e) => key(e, r, i, level)}>
      <span class="name" style:padding-left="{level * 14}px">
        <button class="plain arrow" tabindex="-1" aria-hidden="true" style:visibility={r.expandable ? "visible" : "hidden"} onclick={() => toggle(r)}>{open.has(r.path) ? "▾" : "▸"}</button>
        {#if level === 0 && onrename && editing?.what === "name" && editing.path === r.path}{@render field(i)}
        {:else}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <span class="text" title={r.path} ondblclick={() => level === 0 && onrename && edit(r, "name")}>{r.name}</span>
        {/if}
      </span>
      <span class="value">
        {#if editing?.what === "value" && editing.path === r.path}{@render field(i)}
        {:else}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <span class={["text", r.missing && "quiet", r.changed && "changed"]} title={r.value} ondblclick={() => !r.missing && edit(r, "value")}>{r.value}</span>
        {/if}
      </span>
      <span class="kind quiet text" title={r.address === null ? r.kind : `${r.kind}, $${r.address.toString(16).toUpperCase().padStart(4, "0")}`}>{r.kind}</span>
      {#if onrename && level === 0}<button class="plain away" tabindex="-1" aria-label="{t.remove} {r.name}" onclick={() => onrename(i, "")}>×</button>{/if}
    </div>
    {#if open.has(r.path)}{@render list(open.get(r.path)!, level + 1)}{/if}
  {/each}
{/snippet}

<div bind:this={box} role="tree" aria-label={t.values}>{@render list(rows, 0)}</div>

<style>
  .row { display: grid; grid-template-columns: minmax(90px, 2fr) minmax(110px, 3fr) minmax(50px, 1.4fr) auto; align-items: center; min-height: 22px; border-bottom: 1px solid #2a2938; }
  .row:hover, .row:focus { background: var(--hover); outline: none; }
  .name, .value { display: flex; min-width: 0; align-items: center; }
  .value, .name, .kind { font-family: var(--mono); font-size: 12px; }
  .text { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .value .text, .name .text { flex: 1; }
  .arrow { padding: 0 4px; flex: none; }
  .away { padding: 0 8px; }
  .changed { color: var(--bad); }
  input { padding: 0 4px; width: 100%; min-width: 0; border-radius: 2px; }
</style>

<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import type { Entry } from "../lib/api";
  import { folderOf } from "../lib/format";
  import { ide } from "../lib/ide.svelte";
  import { t } from "../lib/strings";

  const openFolders = new SvelteSet(["src"]);
  let selected = $state<string | null>(null);
  let menu = $state.raw<{ x: number; y: number; entry: Entry | null } | null>(null);
  let tree: HTMLElement;

  const rows = $derived(visible(ide.tree, 0));
  function visible(all: Entry[], depth: number): { e: Entry; depth: number }[] {
    return all.flatMap((e) => [{ e, depth }, ...(e.children && openFolders.has(e.path) ? visible(e.children, depth + 1) : [])]);
  }
  const current = $derived(rows.find((r) => r.e.path === selected)?.e ?? null);

  function use(e: Entry) {
    selected = e.path;
    if (!e.children) void ide.open(e.path);
    else if (!openFolders.delete(e.path)) openFolders.add(e.path);
  }

  /** Into the chosen folder, or beside the chosen file. */
  async function add(e: Entry | null, folder: boolean) {
    const into = !e ? "" : e.children ? e.path : folderOf(e.path);
    if (into) openFolders.add(into);
    await ide.create(into, folder);
  }

  function key(ev: KeyboardEvent) {
    const i = rows.findIndex((r) => r.e.path === selected);
    const e = rows[i]?.e;
    const go = (n: number) => {
      selected = rows[Math.max(0, Math.min(rows.length - 1, n))]?.e.path ?? null;
      requestAnimationFrame(() => tree.querySelector<HTMLElement>("[aria-selected=true]")?.focus());
    };
    const keys: Record<string, (() => unknown) | undefined> = {
      ArrowDown: () => go(i + 1),
      ArrowUp: () => go(i - 1),
      Home: () => go(0),
      End: () => go(rows.length - 1),
      ArrowRight: () => e?.children && (openFolders.has(e.path) ? go(i + 1) : openFolders.add(e.path)),
      ArrowLeft: () => e && (e.children && openFolders.has(e.path) ? openFolders.delete(e.path) : go(rows.findIndex((r) => r.e.path === folderOf(e.path)))),
      Enter: () => e && use(e),
      F2: () => e && ide.rename(e.path),
      Delete: () => e && ide.remove(e.path),
    };
    const f = keys[ev.key];
    if (!f) return;
    ev.preventDefault();
    void f();
  }

  function context(ev: MouseEvent, entry: Entry | null) {
    ev.preventDefault();
    ev.stopPropagation();
    if (entry) selected = entry.path;
    menu = { x: ev.clientX, y: ev.clientY, entry };
  }

  const act = (f: () => unknown) => () => {
    menu = null;
    void f();
  };
</script>

<svelte:window
  onpointerdown={(e) => !(e.target as HTMLElement).closest(".menu") && (menu = null)}
  onkeydown={(e) => e.key === "Escape" && (menu = null)}
/>

<div class="head">
  <h3>{t.files}</h3>
  <button class="plain" title={t.newFile} aria-label={t.newFile} onclick={() => add(current, false)}>＋</button>
</div>
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="scroll list" oncontextmenu={(e) => context(e, null)}>
  <div role="tree" aria-label={t.files} bind:this={tree} tabindex="-1" onkeydown={key}>
    {#each rows as { e, depth }, i (e.path)}
      <button
        role="treeitem"
        class={["plain", ide.active?.path === e.path && "active"]}
        style:padding-left="{10 + depth * 14}px"
        aria-level={depth + 1}
        aria-selected={selected === e.path}
        aria-expanded={e.children ? openFolders.has(e.path) : undefined}
        tabindex={selected === e.path || (!current && i === 0) ? 0 : -1}
        onclick={() => use(e)}
        oncontextmenu={(ev) => context(ev, e)}
      ><span class="arrow" aria-hidden="true">{e.children ? (openFolders.has(e.path) ? "▾" : "▸") : ""}</span>{e.name}</button>
    {/each}
  </div>
</div>

{#if menu}
  {@const e = menu.entry}
  <div class="menu" role="menu" style:left="{menu.x}px" style:top="{menu.y}px">
    <button role="menuitem" class="plain" onclick={act(() => add(e, false))}>{t.newFile}</button>
    <button role="menuitem" class="plain" onclick={act(() => add(e, true))}>{t.newFolder}</button>
    {#if e}
      <button role="menuitem" class="plain" onclick={act(() => ide.rename(e.path))}>{t.rename}</button>
      <button role="menuitem" class="plain danger" onclick={act(() => ide.remove(e.path))}>{t.remove}</button>
    {/if}
  </div>
{/if}

<style>
  .head { display: flex; align-items: center; justify-content: space-between; padding: 4px 6px 4px 12px; color: var(--quiet); height: 32px; }
  .list { height: calc(100% - 32px); }
  [role="treeitem"] { display: block; width: 100%; text-align: left; border-radius: 0; padding-top: 2px; padding-bottom: 2px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  [role="treeitem"][aria-selected="true"], .active { background: var(--hover); }
  .arrow { display: inline-block; width: 14px; color: var(--quiet); }
  .menu { position: fixed; z-index: 10; background: var(--raised); border: 1px solid var(--line); border-radius: 6px; padding: 4px; display: grid; box-shadow: 0 6px 20px #0008; }
  .menu button { text-align: left; }
</style>

<script lang="ts">
  import type { Entry } from "../lib/api";
  import { folderOf } from "../lib/format";
  import { ide } from "../lib/ide.svelte";
  import type { Command, Item } from "../lib/menu";
  import { commands as c } from "../lib/commands";
  import { t } from "../lib/strings";
  import ContextMenu from "./ContextMenu.svelte";

  const openFolders = ide.folders;
  let menu = $state.raw<{ x: number; y: number; entry: Entry | null } | null>(null);
  let tree: HTMLElement;

  const rows = $derived(visible(ide.tree, 0));
  function visible(all: Entry[], depth: number): { e: Entry; depth: number }[] {
    return all.flatMap((e) => [{ e, depth }, ...(e.children && openFolders.has(e.path) ? visible(e.children, depth + 1) : [])]);
  }
  const current = $derived(rows.find((r) => r.e.path === ide.selected)?.e ?? null);

  /** Programs and disks: VICE starts them, the editor can't show them. */
  const runs = (e: Entry | null) => !!e && !e.children && /\.(prg|d64|t64|crt)$/i.test(e.name);

  function use(e: Entry) {
    ide.selected = e.path;
    if (runs(e)) return;
    if (!e.children) void ide.open(e.path);
    else if (!openFolders.delete(e.path)) openFolders.add(e.path);
  }

  function key(ev: KeyboardEvent) {
    const i = rows.findIndex((r) => r.e.path === ide.selected);
    const e = rows[i]?.e;
    const go = (n: number) => {
      ide.selected = rows[Math.max(0, Math.min(rows.length - 1, n))]?.e.path ?? null;
      requestAnimationFrame(() => tree.querySelector<HTMLElement>("[aria-selected=true]")?.focus());
    };
    const keys: Record<string, (() => unknown) | undefined> = {
      ArrowDown: () => go(i + 1),
      ArrowUp: () => go(i - 1),
      Home: () => go(0),
      End: () => go(rows.length - 1),
      ArrowRight: () => e?.children && (openFolders.has(e.path) ? go(i + 1) : openFolders.add(e.path)),
      ArrowLeft: () => e && (e.children && openFolders.has(e.path) ? openFolders.delete(e.path) : go(rows.findIndex((r) => r.e.path === folderOf(e.path)))),
      Enter: () => e && (runs(e) ? ide.runProgram(e.path) : use(e)),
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
    ide.selected = entry?.path ?? null;
    menu = { x: ev.clientX, y: ev.clientY, entry };
  }

  const items = (e: Entry | null): Item[] => [
    ...(runs(e) ? ([{ label: t.startInVice, keys: ["enter"], enabled: () => !ide.busy, run: () => ide.runProgram(e!.path) }, "-"] as Item[]) : []),
    c.newFile,
    c.newFolder,
    "-",
    // As Visual Studio's Solution Explorer: the file chosen in Windows Explorer, or the folder opened.
    { label: t.openInExplorer, run: () => ide.reveal(e ? e.path : ide.fullPathOf("")) },
    { label: t.copyFullPath, run: () => ide.copyPath(ide.fullPathOf(e?.path ?? "")) },
    ...(e ? (["-", { label: t.rename, keys: ["f2"], run: () => ide.rename(e.path) }, { label: t.removeEntry, keys: ["delete"], run: () => ide.remove(e.path) }] as Item[]) : []),
  ];

  function close(chosen: Command | null) {
    menu = null;
    tree.querySelector<HTMLElement>('[tabindex="0"]')?.focus();
    void chosen?.run();
  }
</script>

<div class="head">
  <h3>{t.files}</h3>
  <button class="plain" title={t.close} aria-label="{t.close} {t.files}" onclick={() => ide.changeView({ files: false })}>×</button>
</div>
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="scroll list" oncontextmenu={(e) => context(e, null)}>
  <div role="tree" aria-label={t.files} bind:this={tree} tabindex="-1" onkeydown={key}>
    {#each rows as { e, depth }, i (e.path)}
      <button
        role="treeitem"
        class={["plain", ide.active?.path === e.path && "active", e.output && "output"]}
        title={e.output ? t.outputTip : undefined}
        style:padding-left="{10 + depth * 14}px"
        aria-level={depth + 1}
        aria-selected={ide.selected === e.path}
        aria-expanded={e.children ? openFolders.has(e.path) : undefined}
        tabindex={ide.selected === e.path || (!current && i === 0) ? 0 : -1}
        onclick={() => use(e)}
        ondblclick={() => runs(e) && ide.runProgram(e.path)}
        oncontextmenu={(ev) => context(ev, e)}
      ><span class="arrow" aria-hidden="true">{e.children ? (openFolders.has(e.path) ? "▾" : "▸") : ""}</span>{e.name}</button>
    {/each}
  </div>
</div>

{#if menu}
  <ContextMenu items={items(menu.entry)} label={t.files} at={menu} onclose={close} />
{/if}

<style>
  .head { display: flex; align-items: center; justify-content: space-between; padding: 4px 6px 4px 12px; color: var(--quiet); height: 32px; }
  .list { height: calc(100% - 32px); }
  [role="treeitem"] { display: block; width: 100%; text-align: left; border-radius: 0; padding-top: 2px; padding-bottom: 2px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  [role="treeitem"][aria-selected="true"], .active { background: var(--hover); }
  .arrow { display: inline-block; width: 14px; color: var(--quiet); }
  /* Made by a build, as Visual Studio shows what isn't the person's. */
  .output { color: var(--quiet); }
</style>

<script lang="ts">
  import { bookmarks, type Bookmark } from "../lib/bookmarks.svelte";
  import { commands } from "../lib/commands";
  import { dialogs } from "../lib/dialog.svelte";
  import { ide } from "../lib/ide.svelte";
  import { keyText, plain } from "../lib/menu";
  import { scrolls } from "../lib/scrolls";
  import { t } from "../lib/strings";
  import Icon from "./Icon.svelte";

  const chosen = $derived(bookmarks.all.find((b) => b.id === bookmarks.current) ?? null);
  const shown = (file: string) => ide.inProject(file) ?? file;
  const tip = (label: string, keys?: string[]) => (keys?.[0] ? `${plain(label)} (${keyText(keys[0])})` : plain(label));

  async function go(b: Bookmark) {
    bookmarks.current = b.id;
    await ide.showLine(b.file, b.line);
  }

  async function rename(b: Bookmark) {
    const name = (await dialogs.prompt(t.renameTo(b.name), b.name))?.trim();
    if (name) bookmarks.rename(b, name);
  }

  /** F2 renames, Delete deletes, the arrows go from one to the next. */
  function key(e: KeyboardEvent, b: Bookmark, i: number) {
    const to = e.key === "ArrowDown" ? i + 1 : e.key === "ArrowUp" ? i - 1 : -1;
    if (e.key === "F2") void rename(b);
    else if (e.key === "Delete") bookmarks.remove(b);
    else if (to >= 0 && to < bookmarks.all.length) document.getElementById(`bookmark-${bookmarks.all[to]!.id}`)?.focus();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<div class="marks">
  <div class="bar">
    {#each [commands.toggleBookmark, commands.previousBookmark, commands.nextBookmark, commands.clearBookmarks] as c (c.label)}
      <button class="plain" title={tip(c.label, c.keys)} aria-label={plain(c.label)} disabled={!(c.enabled?.() ?? true)} onclick={() => c.run()}><Icon name={c.icon!} /></button>
    {/each}
    <span class="gap"></span>
    <button class="plain" disabled={!chosen} onclick={() => chosen && rename(chosen)}>{plain(t.rename)}</button>
    <button class="plain" disabled={!chosen} onclick={() => chosen && bookmarks.remove(chosen)}>{t.remove}</button>
  </div>
  <div class="scroll list" use:scrolls>
    {#if bookmarks.all.length}
      <table>
        <thead>
          <tr><th>{t.bookmarkColumn}</th><th>{t.fileColumn}</th><th>{t.lineColumn}</th></tr>
        </thead>
        <tbody>
          {#each bookmarks.all as b, i (b.id)}
            <tr class={{ current: b.id === bookmarks.current }}>
              <td>
                <button id="bookmark-{b.id}" class="plain" aria-current={b.id === bookmarks.current} onclick={() => go(b)} ondblclick={() => rename(b)} onkeydown={(e) => key(e, b, i)}
                  >{b.name}</button
                >
              </td>
              <td class="file">{shown(b.file)}</td>
              <td class="line">{b.line}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p class="quiet">{t.noBookmarks}</p>
    {/if}
  </div>
</div>

<style>
  .marks { height: 100%; display: flex; flex-direction: column; }
  .bar { display: flex; align-items: center; gap: 2px; padding: 0 8px 2px; flex: none; }
  .bar button { padding: 2px 6px; display: grid; place-items: center; }
  .gap { flex: 1; }
  .list { flex: 1; min-height: 0; padding: 0 8px 8px; }
  table { width: 100%; border-collapse: collapse; font-size: 13px; }
  th { text-align: left; font-weight: 600; font-size: 12px; color: var(--quiet); padding: 2px 8px; border-bottom: 1px solid var(--line); }
  td { padding: 0 8px; white-space: nowrap; }
  td button { padding: 1px 0; width: 100%; text-align: left; }
  tr.current { background: var(--hover); }
  .file { font-family: var(--mono); font-size: 12px; overflow-wrap: anywhere; white-space: normal; }
  .line { font-family: var(--mono); font-size: 12px; text-align: right; }
  p { padding: 4px 8px; }
</style>

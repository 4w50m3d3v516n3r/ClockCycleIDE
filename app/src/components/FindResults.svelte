<script lang="ts">
  import type { Hit } from "../lib/api";
  import { commands } from "../lib/commands";
  import { finder, MOST_HITS } from "../lib/find.svelte";
  import { thousands } from "../lib/format";
  import { ide } from "../lib/ide.svelte";
  import { keyText, plain } from "../lib/menu";
  import { scrolls } from "../lib/scrolls";
  import { t } from "../lib/strings";
  import Icon from "./Icon.svelte";

  let list = $state<HTMLDivElement>();
  const r = $derived(finder.results);
  /** Where each file's lines begin in the list of all. */
  const starts = $derived.by(() => {
    let n = 0;
    return (r?.files ?? []).map((f) => ((n += f.hits.length), n - f.hits.length));
  });
  const lines = $derived(r ? r.files.reduce((n, f) => n + new Set(f.hits.map((h) => h.line)).size, 0) : 0);

  /** Of a long line, the part around the match. The match itself, and what it becomes. */
  function parts(h: Hit): { before: string; match: string; after: string; becomes: string | null } {
    const text = h.text;
    const indent = text.length - text.trimStart().length;
    const start = h.column - 1;
    const end = h.endLine === h.line ? h.endColumn - 1 : text.length;
    const from = Math.max(indent, start - 60);
    const before = (from > indent ? "…" : "") + text.slice(from, start);
    // The line is as it was found: after Replace All the match is the replacement.
    if (r?.replaced && h.replacement !== null) return { before, match: h.replacement, after: text.slice(end), becomes: null };
    return { before, match: text.slice(start, end), after: text.slice(end), becomes: h.replacement };
  }

  const shown = (file: string) => ide.inProject(file) ?? file;

  // F8 goes on: the line it went to must be seen.
  $effect(() => {
    const i = finder.current;
    if (i >= 0) list?.querySelector(`[data-entry="${i}"]`)?.scrollIntoView({ block: "nearest" });
  });

  /** The arrows go from line to line; Enter shows it. */
  function key(e: KeyboardEvent) {
    const step = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : e.key === "Home" ? -Infinity : e.key === "End" ? Infinity : 0;
    if (!step || !r?.entries.length) return;
    e.preventDefault();
    const now = Number((document.activeElement as HTMLElement | null)?.dataset.entry ?? finder.current);
    const next = Math.max(0, Math.min(r.entries.length - 1, step === Infinity ? Infinity : step === -Infinity ? 0 : now + step));
    focused = next;
    list?.querySelector<HTMLElement>(`[data-entry="${next}"]`)?.focus();
  }
  /** The line that Tab reaches: one for the whole list. */
  let focused = $state(0);
  const tabStop = $derived(finder.current >= 0 ? finder.current : focused);
</script>

<div class="results">
  <div class="bar">
    {#each [commands.previousProblem, commands.nextProblem] as c (c.label)}
      <button class="plain" title="{plain(c.label)} ({keyText(c.keys![0]!)})" aria-label={plain(c.label)} disabled={!r?.entries.length} onclick={() => finder.next(c === commands.nextProblem ? 1 : -1)}
        ><Icon name={c === commands.nextProblem ? "forward" : "back"} /></button>
    {/each}
    <span class="title" title={r?.title}>{r?.title ?? ""}</span>
    {#if r}<button class="plain" onclick={() => finder.clear()}>{t.clearResults}</button>{/if}
  </div>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="scroll list" bind:this={list} use:scrolls onkeydown={key}>
    {#if r}
      {#each r.files as f, fi (f.file)}
        <div class="file"><span class="name">{shown(f.file)}</span> <span class="quiet">({thousands(f.hits.length)})</span></div>
        {#each f.hits as h, hi (hi)}
          {@const i = starts[fi]! + hi}
          {@const p = parts(h)}
          <button
            class="plain hit"
            data-entry={i}
            aria-current={i === finder.current}
            tabindex={i === tabStop ? 0 : -1}
            onclick={() => ((focused = i), finder.go(i))}
          >
            <span class="where">{h.line}:{h.column}</span>
            <span class="text">{p.before}{#if p.becomes === null}<mark>{p.match}</mark>{:else}<del>{p.match}</del><ins>{p.becomes}</ins>{/if}{p.after}</span>
          </button>
        {/each}
      {:else}
        <p class="quiet">{t.notFound}</p>
      {/each}
      <p class="quiet summary">
        {r.replaced ? t.replacedSummary(thousands(r.entries.length), thousands(r.files.length)) : t.findSummary(thousands(lines), thousands(r.files.length), thousands(r.searched))}
        {#if r.more}{t.moreHits(thousands(MOST_HITS))}{/if}
      </p>
    {:else}
      <p class="quiet">{t.noResults}</p>
    {/if}
  </div>
</div>

<style>
  .results { height: 100%; display: flex; flex-direction: column; }
  .bar { display: flex; align-items: center; gap: 2px; padding: 0 8px 2px; flex: none; }
  .bar button { padding: 2px 6px; display: grid; place-items: center; }
  .title { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--quiet); font-size: 12px; padding-left: 6px; }
  .list { flex: 1; min-height: 0; padding: 0 8px 8px; }
  .file { padding: 4px 8px 1px; font-weight: 600; font-size: 12px; overflow-wrap: anywhere; }
  .hit { display: flex; gap: 10px; width: 100%; text-align: left; padding: 1px 8px 1px 22px; }
  .hit[aria-current="true"] { background: var(--hover); }
  .where { flex: none; min-width: 64px; color: var(--quiet); font: 12px var(--mono); }
  .text { overflow: hidden; text-overflow: ellipsis; white-space: pre; font: 12px var(--mono); }
  mark { background: #6b591d; color: inherit; border-radius: 2px; }
  del { background: #6b2a30; color: inherit; }
  ins { background: #2c5a32; text-decoration: none; }
  p { padding: 4px 8px; }
  .summary { font-size: 12px; }
</style>

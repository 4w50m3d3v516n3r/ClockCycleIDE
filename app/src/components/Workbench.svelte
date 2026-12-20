<script lang="ts">
  import { selected } from "../lib/cycles.svelte";
  import { debug } from "../lib/debug.svelte";
  import { ide } from "../lib/ide.svelte";
  import { language } from "../lib/language.svelte";
  import { count } from "../lib/problems";
  import { t } from "../lib/strings";
  import { TileDesigner } from "../lib/tiles.svelte";
  import { PictureDesigner } from "../lib/picture.svelte";
  import Picture from "./Picture.svelte";
  import Music from "./Music.svelte";
  import SidPlayer from "./SidPlayer.svelte";
  import { baseName, hostPath } from "../lib/format";
  import { MusicDesigner } from "../lib/music.svelte";
  import Bookmarks from "./Bookmarks.svelte";
  import Breakpoints from "./Breakpoints.svelte";
  import CallStack from "./CallStack.svelte";
  import Disassembly from "./Disassembly.svelte";
  import Editor from "./Editor.svelte";
  import FindResults from "./FindResults.svelte";
  import FileTree from "./FileTree.svelte";
  import Chips from "./Chips.svelte";
  import Graphics from "./Graphics.svelte";
  import History from "./History.svelte";
  import Locals from "./Locals.svelte";
  import Modules from "./Modules.svelte";
  import Markdown from "./Markdown.svelte";
  import Memory from "./Memory.svelte";
  import Output from "./Output.svelte";
  import MemoryMap from "./MemoryMap.svelte";
  import Problems from "./Problems.svelte";
  import Registers from "./Registers.svelte";
  import Size from "./Size.svelte";
  import Sprites from "./Sprites.svelte";
  import Splitter from "./Splitter.svelte";
  import Tiles from "./Tiles.svelte";
  import Watch from "./Watch.svelte";
  import Lessons from "./Lessons.svelte";
  import Review from "./Review.svelte";
  import { learn } from "../lib/learn.svelte";
  import { bookmarks } from "../lib/bookmarks.svelte";
  import { finder } from "../lib/find.svelte";
  import type { Doc } from "../lib/ide.svelte";
  import type { Command, Item } from "../lib/menu";
  import ContextMenu from "./ContextMenu.svelte";

  let side = $state(230);
  let bottom = $state(230);
  let right = $state(340);
  const errors = $derived(count(ide.problems, "error"));
  const warnings = $derived(count(ide.problems, "warning"));
  const data = [
    { id: "locals", label: t.locals },
    { id: "watch", label: t.watch },
    { id: "registers", label: t.registers },
    { id: "memory", label: t.memoryWindow },
    { id: "history", label: t.historyWindow },
    { id: "chips", label: t.chips },
  ] as const;
  const panels = $derived([
    ...(debug.on ? ([{ id: "stack", label: t.stack }, { id: "graphics", label: t.graphics }, { id: "modules", label: t.modulesWindow }] as const) : []),
    { id: "breakpoints", label: debug.breakpoints.length ? `${t.breakpoints} (${debug.breakpoints.length})` : t.breakpoints },
    { id: "problems", label: ide.problems.length ? `${t.problems} (${ide.problems.length})` : t.problems },
    { id: "output", label: t.output },
    // As Visual Studio's, they are there once they are used.
    ...(finder.results || ide.panel === "find" ? ([{ id: "find", label: t.findResults }] as const) : []),
    ...(bookmarks.all.length || ide.panel === "bookmarks" ? ([{ id: "bookmarks", label: t.bookmarkWindow }] as const) : []),
    { id: "size", label: t.size },
    { id: "map", label: t.map },
  ] as const);

  const panel = $derived(panels.some((p) => p.id === ide.panel) ? ide.panel : "problems");
  /** A file's tab is in front: not the disassembly's, nor the player's. */
  const fileInFront = $derived(ide.code !== "front" && !ide.player?.front);

  /** A tab's menu, as Visual Studio's. */
  let tabMenu = $state.raw<{ x: number; y: number; doc: Doc } | null>(null);
  const tabItems = (d: Doc): Item[] => [
    { label: t.closeTab, keys: ["ctrl+f4"], run: () => ide.closeTab(d) },
    { label: t.closeOthers, enabled: () => ide.tabs.length > 1, run: () => ide.closeOthers(d) },
    { label: t.closeAllTabs, run: () => ide.closeAll() },
    "-",
    { label: t.copyFullPath, run: () => ide.copyPath(ide.fullPath(d)) },
    { label: t.openContainingFolder, run: () => ide.reveal(d.path ?? ide.fullPath(d)) },
  ];
  function closeTabMenu(chosen: Command | null) {
    tabMenu = null;
    void chosen?.run();
  }

  /** The arrows go from tab to tab. */
  function arrows<T extends string>(e: KeyboardEvent, all: readonly { id: T }[], now: T): T {
    const step = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    const next = all[(all.findIndex((p) => p.id === now) + step + all.length) % all.length]!.id;
    if (step) document.getElementById(`tab-${next}`)?.focus();
    return next;
  }
</script>

<div
  class="window"
  style:--side={ide.view.files ? `${side}px 5px` : "0 0"}
  style:--right={ide.view.lessons ? `5px ${right}px` : "0 0"}
  style:--bottom={ide.view.panels ? `5px minmax(0, ${bottom}px)` : "0 0"}
>
  {#if ide.view.files}
    <aside><FileTree /></aside>
    <div class="split-side"><Splitter bind:size={side} min={140} max={500} vertical label={t.files} /></div>
  {/if}

  <div class="middle">
    <div class="tabs">
      {#each ide.tabs as d (d)}
        <div class={["tab", ide.active === d && fileInFront && "active"]}>
          <button
            aria-current={ide.active === d && fileInFront}
            title={d.path ?? hostPath(d.model.uri)}
            onclick={() => ide.choose(d)}
            onauxclick={(e) => e.button === 1 && ide.closeTab(d)}
            oncontextmenu={(e) => (e.preventDefault(), (tabMenu = { x: e.clientX, y: e.clientY, doc: d }))}
          >{d.name}{#if d.path === null}<span class="quiet">&nbsp;({t.readOnly})</span>{/if}</button>
          <button class="close" aria-label="{t.close} {d.name}" onclick={() => ide.closeTab(d)}>{d.dirty ? "●" : "×"}</button>
        </div>
      {/each}
      {#if ide.code !== "closed"}
        <div class={["tab", ide.code === "front" && "active"]}>
          <button aria-current={ide.code === "front"} onclick={() => ide.showCode()}>{t.disassembly}</button>
          <button class="close" aria-label="{t.close} {t.disassembly}" onclick={() => ide.closeCode()}>×</button>
        </div>
      {/if}
      {#if ide.player}
        <div class={["tab", ide.player.front && "active"]}>
          <button aria-current={ide.player.front} title={ide.player.file} onclick={() => ide.openSid(ide.player!.file)}>{baseName(ide.player.file)}<span class="quiet">&nbsp;({t.sidPlayer})</span></button>
          <button class="close" aria-label="{t.close} {t.sidPlayer}" onclick={() => ide.closeSid()}>×</button>
        </div>
      {/if}
    </div>
    {#if tabMenu}<ContextMenu items={tabItems(tabMenu.doc)} label={t.tabs} at={tabMenu} onclose={closeTabMenu} />{/if}
    <div class="documents">
      <Editor />
      {#if ide.player?.front}
        {#key ide.player.file}<SidPlayer file={ide.player.file} />{/key}
      {:else if ide.code === "front"}<Disassembly />{:else if ide.active?.reading}
        {#key ide.active}<Markdown p={ide.active.page!} path={ide.active.path} />{/key}
      {:else if ide.active?.designing}
        {#key ide.active}
          {#if ide.active.designer instanceof TileDesigner}<Tiles d={ide.active.designer} />{:else if ide.active.designer instanceof PictureDesigner}<Picture
              d={ide.active.designer}
            />{:else if ide.active.designer instanceof MusicDesigner}<Music d={ide.active.designer} />{:else}<Sprites d={ide.active.designer!} />{/if}
        {/key}
      {/if}
    </div>
    {#if !ide.active && fileInFront}<p class="empty quiet">{t.noFile}</p>{/if}
    {#if learn.review}{#key learn.review.proposal.id}<Review r={learn.review} />{/key}{/if}
  </div>

  {#if ide.view.lessons}
    <div class="split-right"><Splitter bind:size={right} min={240} max={700} vertical reverse label={t.lessons} /></div>
    <aside class="right"><Lessons /></aside>
  {/if}

  {#if ide.view.panels}
    <div class="split-bottom"><Splitter bind:size={bottom} min={90} max={700} label={t.output} /></div>
    <section class="lower">
      {#if debug.on}
        <div class="bottom data">
          <div class="panels" role="tablist" tabindex="-1" aria-label={t.data} onkeydown={(e) => (ide.data = arrows(e, data, ide.data))}>
            {#each data as p (p.id)}
              <button role="tab" id="tab-{p.id}" aria-selected={ide.data === p.id} tabindex={ide.data === p.id ? 0 : -1} class="plain" onclick={() => (ide.data = p.id)}>{p.label}</button>
            {/each}
          </div>
          <div class="content" role="tabpanel" aria-labelledby="tab-{ide.data}">
            {#if ide.data === "locals"}<Locals />{:else if ide.data === "watch"}<Watch />{:else if ide.data === "registers"}<Registers />{:else if ide.data === "history"}<History
              />{:else if ide.data === "chips"}<Chips />{:else}<Memory />{/if}
          </div>
        </div>
      {/if}
      <div class="bottom">
        <div class="strip">
          <div class="panels" role="tablist" tabindex="-1" onkeydown={(e) => (ide.panel = arrows(e, panels, panel))}>
            {#each panels as p (p.id)}
              <button role="tab" id="tab-{p.id}" aria-selected={panel === p.id} tabindex={panel === p.id ? 0 : -1} class="plain" onclick={() => (ide.panel = p.id)}>{p.label}</button>
            {/each}
          </div>
          <!-- Beside the tabs, not among them: it isn't one. -->
          <button class="plain close" title={t.close} aria-label="{t.close} {t.panels}" onclick={() => ide.changeView({ panels: false })}>×</button>
        </div>
        <div class="content" role="tabpanel" aria-labelledby="tab-{panel}">
          {#if panel === "problems"}<Problems />{:else if panel === "output"}<Output />{:else if panel === "find"}<FindResults />{:else if panel === "bookmarks"}<Bookmarks />{:else if panel === "stack"}<CallStack />{:else if panel === "breakpoints"}<Breakpoints
            />{:else if panel === "map"}<MemoryMap />{:else if panel === "graphics"}<Graphics />{:else if panel === "modules"}<Modules />{:else}<Size />{/if}
        </div>
      </div>
    </section>
  {/if}

  <footer class={[debug.on && "debugging"]}>
    <span role="status" id="status">{ide.status}</span>
    {#if selected.sum}<output id="cycles" title={t.cycleTip}>{t.cycleSum(selected.sum.least, selected.sum.most, selected.sum.lines)}</output>{/if}
    <button class="plain" id="rust" title={language.message || t.rustTip} onclick={() => language.restart()}>{language.label}</button>
    <button class="plain" onclick={() => ide.showPanel("problems")}>✕ {errors}&ensp;⚠ {warnings}</button>
  </footer>
</div>

<style>
  .window { height: 100%; display: grid; grid-template: minmax(0, 1fr) var(--bottom) 26px / var(--side) minmax(0, 1fr) var(--right); }
  .split-right { grid-row: 1 / 4; grid-column: 4; }
  .right { grid-row: 1 / 4; grid-column: 5; min-height: 0; min-width: 0; border-left: 1px solid var(--line); }
  aside { grid-row: 1 / 4; grid-column: 1; min-height: 0; min-width: 0; }
  .split-side { grid-row: 1 / 4; grid-column: 2; }
  .middle { grid-column: 3; grid-row: 1; display: flex; flex-direction: column; min-height: 0; min-width: 0; position: relative; }
  .split-bottom { grid-column: 3; grid-row: 2; }
  .documents { flex: 1; min-height: 0; display: flex; flex-direction: column; position: relative; }
  .lower { grid-column: 3; grid-row: 3; display: flex; min-height: 0; min-width: 0; }
  .bottom { flex: 1 1 0; display: flex; flex-direction: column; min-height: 0; min-width: 0; }
  .data { border-right: 1px solid var(--line); }
  footer { grid-column: 1 / -1; grid-row: 4; display: flex; align-items: center; gap: 4px; padding: 0 10px; background: var(--raised); border-top: 1px solid var(--line); font-size: 12px; }
  footer.debugging { background: #8a4a12; border-color: #a65c1c; }
  footer span { margin-right: auto; }
  footer button { padding: 1px 8px; }
  footer output { padding: 0 8px; }
  .tabs { display: flex; background: var(--raised); overflow-x: auto; flex: none; scrollbar-width: none; min-height: 32px; }
  .tab { display: flex; border-right: 1px solid var(--line); border-top: 2px solid transparent; flex: none; }
  .tab button { border: 0; border-radius: 0; background: none; padding: 5px 6px 6px 12px; color: var(--quiet); }
  .tab.active { background: var(--ground); border-top-color: var(--accent); }
  .tab.active button { color: var(--text); }
  .tab .close { padding: 0 10px 0 4px; }
  .tab .close:hover { color: #fff; }
  .empty { position: absolute; inset: 40% 0 auto; text-align: center; }
  /* Narrow, the tabs take a second row: each stays reachable, and the × beside them too. */
  .panels { display: flex; flex: none; flex-wrap: wrap; gap: 2px; padding: 3px 8px; }
  .panels button { padding: 2px 8px; white-space: nowrap; color: var(--quiet); }
  .strip { display: flex; flex: none; }
  .strip .panels { flex: 1; min-width: 0; }
  .strip .close { align-self: flex-start; padding: 2px 8px; margin: 3px 8px 3px 0; color: var(--quiet); }
  .panels button[aria-selected="true"] { color: var(--text); background: var(--hover); }
  .content { flex: 1; min-height: 0; }
</style>

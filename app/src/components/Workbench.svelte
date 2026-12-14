<script lang="ts">
  import { ide } from "../lib/ide.svelte";
  import { language } from "../lib/language.svelte";
  import { count } from "../lib/problems";
  import { t } from "../lib/strings";
  import Editor from "./Editor.svelte";
  import FileTree from "./FileTree.svelte";
  import Output from "./Output.svelte";
  import Problems from "./Problems.svelte";
  import Size from "./Size.svelte";
  import Splitter from "./Splitter.svelte";

  let side = $state(230);
  let bottom = $state(230);
  const errors = $derived(count(ide.problems, "error"));
  const warnings = $derived(count(ide.problems, "warning"));
  const panels = $derived([
    { id: "problems", label: ide.problems.length ? `${t.problems} (${ide.problems.length})` : t.problems },
    { id: "output", label: t.output },
    { id: "size", label: t.size },
  ] as const);

  function panelKeys(e: KeyboardEvent) {
    const step = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!step) return;
    ide.panel = panels[(panels.findIndex((p) => p.id === ide.panel) + step + panels.length) % panels.length]!.id;
    document.getElementById(`tab-${ide.panel}`)?.focus();
  }
</script>

<div class="window" style:--side="{side}px" style:--bottom="{bottom}px">
  <header>
    {#if ide.busy === "building"}
      <button class="run" title={t.stopTip} onclick={() => ide.cancel()}>■ {t.stop}</button>
    {:else}
      <button class="primary run" title={t.runTip} disabled={!!ide.busy} onclick={() => ide.build(true)}>▶ {t.run}</button>
    {/if}
    <button class="plain" title={t.buildTip} disabled={!!ide.busy} onclick={() => ide.build(false)}>{t.build}</button>
    <strong class="name">{ide.project!.name}</strong>
    <button class="plain" onclick={() => (ide.page = "setup")}>{t.setup}</button>
    <button class="plain" onclick={() => ide.closeProject()}>{t.closeProject}</button>
  </header>

  <aside><FileTree /></aside>
  <div class="split-side"><Splitter bind:size={side} min={140} max={500} vertical label={t.files} /></div>

  <div class="middle">
    <div class="tabs">
      {#each ide.tabs as d (d)}
        <div class={["tab", ide.active === d && "active"]}>
          <button
            aria-current={ide.active === d}
            title={d.path ?? d.model.uri.path}
            onclick={() => (ide.active = d)}
            onauxclick={(e) => e.button === 1 && ide.closeTab(d)}
          >{d.name}{#if d.path === null}<span class="quiet">&nbsp;({t.readOnly})</span>{/if}</button>
          <button class="close" aria-label="{t.close} {d.name}" onclick={() => ide.closeTab(d)}>{d.dirty ? "●" : "×"}</button>
        </div>
      {/each}
    </div>
    <Editor />
    {#if !ide.active}<p class="empty quiet">{t.noFile}</p>{/if}
  </div>

  <div class="split-bottom"><Splitter bind:size={bottom} min={90} max={700} label={t.output} /></div>
  <section class="bottom">
    <div class="panels" role="tablist" tabindex="-1" onkeydown={panelKeys}>
      {#each panels as p (p.id)}
        <button role="tab" id="tab-{p.id}" aria-selected={ide.panel === p.id} tabindex={ide.panel === p.id ? 0 : -1} class="plain" onclick={() => (ide.panel = p.id)}>{p.label}</button>
      {/each}
    </div>
    <div class="content" role="tabpanel" aria-labelledby="tab-{ide.panel}">
      {#if ide.panel === "problems"}<Problems />{:else if ide.panel === "output"}<Output />{:else}<Size />{/if}
    </div>
  </section>

  <footer>
    <span role="status" id="status">{ide.status}</span>
    <button class="plain" id="rust" title={language.message || t.rustTip} onclick={() => language.restart()}>{language.label}</button>
    <button class="plain" onclick={() => (ide.panel = "problems")}>✕ {errors}&ensp;⚠ {warnings}</button>
  </footer>
</div>

<style>
  .window { height: 100%; display: grid; grid-template: 42px minmax(0, 1fr) 5px minmax(0, var(--bottom)) 26px / var(--side) 5px minmax(0, 1fr); }
  header { grid-column: 1 / -1; display: flex; align-items: center; gap: 6px; padding: 0 10px; background: var(--raised); border-bottom: 1px solid var(--line); }
  .run { min-width: 84px; }
  .name { margin: 0 auto; font-weight: 600; }
  aside { grid-row: 2 / 5; grid-column: 1; min-height: 0; min-width: 0; }
  .split-side { grid-row: 2 / 5; grid-column: 2; }
  .middle { grid-column: 3; grid-row: 2; display: flex; flex-direction: column; min-height: 0; min-width: 0; position: relative; }
  .split-bottom { grid-column: 3; grid-row: 3; }
  .bottom { grid-column: 3; grid-row: 4; display: flex; flex-direction: column; min-height: 0; min-width: 0; }
  footer { grid-column: 1 / -1; grid-row: 5; display: flex; align-items: center; gap: 4px; padding: 0 10px; background: var(--raised); border-top: 1px solid var(--line); font-size: 12px; }
  footer span { margin-right: auto; }
  footer button { padding: 1px 8px; }
  .tabs { display: flex; background: var(--raised); overflow-x: auto; flex: none; scrollbar-width: none; min-height: 32px; }
  .tab { display: flex; border-right: 1px solid var(--line); border-top: 2px solid transparent; flex: none; }
  .tab button { border: 0; border-radius: 0; background: none; padding: 5px 6px 6px 12px; color: var(--quiet); }
  .tab.active { background: var(--ground); border-top-color: var(--accent); }
  .tab.active button { color: var(--text); }
  .tab .close { padding: 0 10px 0 4px; }
  .tab .close:hover { color: #fff; }
  .empty { position: absolute; inset: 40% 0 auto; text-align: center; }
  .panels { display: flex; flex: none; gap: 2px; padding: 3px 8px; }
  .panels button { padding: 2px 10px; color: var(--quiet); }
  .panels button[aria-selected="true"] { color: var(--text); background: var(--hover); }
  .content { flex: 1; min-height: 0; }
</style>

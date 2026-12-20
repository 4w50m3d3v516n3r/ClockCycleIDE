<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { onMount } from "svelte";
  import type { EditorSettings } from "../lib/api";
  import { debug } from "../lib/debug.svelte";
  import { ide } from "../lib/ide.svelte";
  import { plain } from "../lib/menu";
  import { LANGUAGES, t } from "../lib/strings";

  type Page = keyof typeof t.optionPages;
  const PAGES: Page[] = ["environment", "fonts", "editor", "tabs", "projects", "debugging"];
  const FONTS = ["Cascadia Code", "Cascadia Mono", "Consolas", "Courier New", "Lucida Console"];
  const USUAL: EditorSettings = { font: null, fontSize: 14, tabSize: 4, insertSpaces: true, adaptive: true, wordWrap: false, lineNumbers: true, whitespace: false, map: false, guide: 100 };

  let dialog: HTMLDialogElement;
  let page = $state<Page>("environment");
  // The dialog has a copy: it counts when OK is pressed, as in Visual Studio.
  // svelte-ignore state_referenced_locally
  const c = ide.config!;
  let form = $state({
    editor: { ...USUAL, ...c.editor },
    openLast: c.openLast,
    language: c.language ?? "",
    projects: c.projects ?? "",
    onlyOurs: debug.options.onlyOurs,
    interrupts: debug.options.interrupts,
    cycles: ide.view.cycles,
  });
  const e = form.editor;
  const sizeOk = $derived(Number.isInteger(e.fontSize) && e.fontSize >= 6 && e.fontSize <= 48);
  const tabOk = $derived(Number.isInteger(e.tabSize) && e.tabSize >= 1 && e.tabSize <= 16);
  const guideOk = $derived(Number.isInteger(e.guide) && e.guide >= 0 && e.guide <= 400);
  const good = $derived(sizeOk && tabOk && guideOk);

  onMount(() => {
    dialog.showModal();
    document.getElementById(`options-${page}`)?.focus();
  });

  async function chooseProjects() {
    const dir = await open({ directory: true, title: t.projectsFolder, ...(form.projects && { defaultPath: form.projects }) });
    if (typeof dir === "string") form.projects = dir;
  }

  async function ok(ev: SubmitEvent) {
    ev.preventDefault();
    if (!good) return;
    const font = e.font?.trim() || null;
    dialog.close();
    debug.change({ onlyOurs: form.onlyOurs, interrupts: form.interrupts });
    ide.changeView({ cycles: form.cycles });
    await ide.setOptions({ editor: { ...e, font }, openLast: form.openLast, language: form.language || null, projects: form.projects || null });
  }

  /** The pages, one under the other: the arrows go from one to the next. */
  function pageKey(ev: KeyboardEvent) {
    const step = ev.key === "ArrowDown" ? 1 : ev.key === "ArrowUp" ? -1 : 0;
    if (!step) return;
    ev.preventDefault();
    page = PAGES[(PAGES.indexOf(page) + step + PAGES.length) % PAGES.length]!;
    document.getElementById(`options-${page}`)?.focus();
  }
</script>

<dialog bind:this={dialog} onclose={() => (ide.options = false)} aria-labelledby="options-title">
  <form onsubmit={ok}>
    <h2 id="options-title">{plain(t.menu.options)}</h2>
    <div class="body">
      <div class="pages" role="tablist" aria-orientation="vertical" tabindex="-1" onkeydown={pageKey}>
        {#each PAGES as p (p)}
          <button type="button" role="tab" id="options-{p}" aria-selected={page === p} aria-controls="options-page" tabindex={page === p ? 0 : -1} class="plain" onclick={() => (page = p)}
            >{t.optionPages[p]}</button
          >
        {/each}
      </div>
      <div class="page" id="options-page" role="tabpanel" aria-labelledby="options-{page}">
        {#if page === "environment"}
          <label class="check"><input type="checkbox" bind:checked={form.openLast} /> {t.openLast}</label>
          <div class="field">
            <label for="options-language">{t.language}</label>
            <select id="options-language" bind:value={form.language}>
              <option value="">{t.languageAuto}</option>
              {#each LANGUAGES as l (l)}<option value={l}>{t.languageNames[l]}</option>{/each}
            </select>
            <p class="quiet">{t.languageAbout}</p>
          </div>
        {:else if page === "fonts"}
          <div class="grid">
            <label for="options-font">{t.font}</label>
            <input id="options-font" list="options-fonts" placeholder={t.fontUsual} value={e.font ?? ""} oninput={(x) => (e.font = x.currentTarget.value || null)} />
            <label for="options-size">{t.fontSize}</label>
            <input id="options-size" type="number" min="6" max="48" bind:value={e.fontSize} aria-invalid={!sizeOk} />
          </div>
          <pre class="sample" style:font-family={e.font ? `"${e.font.replaceAll('"', "")}", "Cascadia Code", Consolas, monospace` : `"Cascadia Code", Consolas, monospace`} style:font-size="{sizeOk ? e.fontSize : 14}px">{t.fontSample}</pre>
          <datalist id="options-fonts">{#each FONTS as f (f)}<option value={f}></option>{/each}</datalist>
        {:else if page === "editor"}
          <label class="check"><input type="checkbox" bind:checked={e.wordWrap} /> {t.wordWrap}</label>
          <label class="check"><input type="checkbox" bind:checked={e.lineNumbers} /> {t.lineNumbers}</label>
          <label class="check"><input type="checkbox" bind:checked={e.whitespace} /> {t.showWhitespace}</label>
          <label class="check"><input type="checkbox" bind:checked={e.map} /> {t.showMap}</label>
          <label class="check"><input type="checkbox" bind:checked={form.cycles} /> {t.showCycles}</label>
          <div class="grid">
            <label for="options-guide">{t.guideColumn}</label>
            <input id="options-guide" type="number" min="0" max="400" bind:value={e.guide} aria-invalid={!guideOk} aria-describedby="options-guide-hint" />
          </div>
          <p class="quiet" id="options-guide-hint">{t.guideHint}</p>
        {:else if page === "tabs"}
          <div class="grid">
            <label for="options-tab">{t.tabSize}</label>
            <input id="options-tab" type="number" min="1" max="16" bind:value={e.tabSize} aria-invalid={!tabOk} />
          </div>
          <fieldset>
            <legend>{t.indenting}</legend>
            <label class="check"><input type="radio" name="spaces" value={true} bind:group={e.insertSpaces} /> {t.insertSpaces}</label>
            <label class="check"><input type="radio" name="spaces" value={false} bind:group={e.insertSpaces} /> {t.keepTabs}</label>
          </fieldset>
          <label class="check"><input type="checkbox" bind:checked={e.adaptive} /> {t.adaptive}</label>
        {:else if page === "projects"}
          <div class="field">
            <span class="label" id="options-projects-label">{t.projectsFolder}</span>
            <p class="path" aria-labelledby="options-projects-label">{form.projects || t.projectsFolderNone}</p>
            <div class="row"><button type="button" onclick={chooseProjects}>{t.choose}</button></div>
            <p class="quiet">{t.projectsFolderAbout}</p>
          </div>
        {:else}
          <label class="check"><input type="checkbox" bind:checked={form.onlyOurs} /> {plain(t.menu.onlyOurs)}</label>
          <p class="quiet indent">{t.onlyOursAbout}</p>
          <label class="check"><input type="checkbox" bind:checked={form.interrupts} /> {plain(t.menu.interrupts)}</label>
          <p class="quiet indent">{t.interruptsAbout}</p>
        {/if}
      </div>
    </div>
    <div class="buttons">
      <button type="button" onclick={() => Object.assign(e, USUAL)}>{t.resetEditor}</button>
      <span class="gap"></span>
      <button type="submit" class="primary" disabled={!good}>{t.ok}</button>
      <button type="button" onclick={() => dialog.close()}>{t.cancel}</button>
    </div>
  </form>
</dialog>

<style>
  dialog { background: var(--raised); color: var(--text); border: 1px solid var(--line); border-radius: 8px; padding: 18px 20px; width: 700px; max-width: calc(100vw - 40px); }
  dialog::backdrop { background: #0006; }
  form { display: flex; flex-direction: column; gap: 14px; }
  h2 { margin: 0; }
  .body { display: grid; grid-template-columns: 170px 1fr; gap: 18px; min-height: 300px; }
  .pages { display: flex; flex-direction: column; gap: 2px; border-right: 1px solid var(--line); padding-right: 10px; }
  .pages button { text-align: left; padding: 5px 10px; color: var(--quiet); }
  .pages button[aria-selected="true"] { color: var(--text); background: var(--hover); }
  .page { display: flex; flex-direction: column; gap: 10px; min-width: 0; }
  .grid { display: grid; grid-template-columns: 150px 1fr; gap: 8px 14px; align-items: center; }
  .grid input[type="number"] { width: 90px; }
  .field { display: grid; gap: 6px; }
  .field select { justify-self: start; }
  .check { display: flex; gap: 8px; align-items: center; }
  .indent { margin: -6px 0 4px 26px; }
  fieldset { border: 1px solid var(--line); border-radius: 6px; padding: 8px 12px 10px; display: grid; gap: 6px; margin: 0; }
  legend { padding: 0 4px; color: var(--quiet); font-size: 12px; }
  .sample { margin: 0; padding: 10px 12px; background: var(--ground); border: 1px solid var(--line); border-radius: 6px; overflow: hidden; white-space: pre; }
  .path { font-family: var(--mono); font-size: 12px; overflow-wrap: anywhere; margin: 0; }
  .label { font-weight: 600; }
  .row { display: flex; gap: 8px; }
  p { margin: 0; }
  .buttons { display: flex; gap: 8px; }
  .gap { flex: 1; }
</style>

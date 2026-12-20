<script lang="ts">
  import { onMount } from "svelte";
  import { finder, TYPES, type Mode, type Where } from "../lib/find.svelte";
  import { t } from "../lib/strings";

  let dialog: HTMLDialogElement;
  const f = finder.form;
  const replacing = $derived(finder.mode === "replace");
  const places: Where[] = ["project", "document", "open", "sdk"];

  onMount(() => {
    dialog.showModal();
    const text = dialog.querySelector<HTMLInputElement>("#find-text");
    text?.focus();
    text?.select();
  });

  /** Find in Files and Replace in Files are one dialog, as in Visual Studio. */
  function mode(m: Mode) {
    finder.mode = m;
    if (m === "replace" && f.where === "sdk") f.where = "project";
  }

  function tabKey(e: KeyboardEvent) {
    if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
    mode(replacing ? "find" : "replace");
    document.getElementById(`find-tab-${finder.mode}`)?.focus();
  }

  function submit(e: SubmitEvent) {
    e.preventDefault();
    void (replacing ? finder.replaceAll() : finder.findAll());
  }
</script>

<dialog bind:this={dialog} onclose={() => finder.close()} aria-labelledby="find-tab-{finder.mode}">
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div class="modes" role="tablist" onkeydown={tabKey}>
    {#each [["find", t.findInFiles], ["replace", t.replaceInFiles]] as const as [id, label] (id)}
      <button type="button" role="tab" id="find-tab-{id}" aria-selected={finder.mode === id} tabindex={finder.mode === id ? 0 : -1} class="plain" onclick={() => mode(id)}>{label}</button>
    {/each}
  </div>
  <form onsubmit={submit}><div class="panel" role="tabpanel" aria-labelledby="find-tab-{finder.mode}">
    <div class="grid">
      <label for="find-text">{t.findWhat}</label>
      <input id="find-text" bind:value={f.text} list="find-texts" spellcheck="false" autocomplete="off" />
      {#if replacing}
        <label for="replace-text">{t.replaceWith}</label>
        <input id="replace-text" bind:value={f.replace} list="replace-texts" spellcheck="false" autocomplete="off" />
      {/if}
      <label for="look-in">{t.lookIn}</label>
      <select id="look-in" bind:value={f.where}>
        {#each places as w (w)}
          {#if !(replacing && w === "sdk")}<option value={w}>{t.lookIns[w]}</option>{/if}
        {/each}
      </select>
      <label for="file-types">{t.fileTypes}</label>
      <input id="file-types" bind:value={f.types} list="file-types-list" spellcheck="false" autocomplete="off" aria-describedby="types-hint" />
    </div>
    <p class="quiet hint" id="types-hint">{t.typesHint}</p>
    <fieldset>
      <legend>{t.findOptions}</legend>
      <label><input type="checkbox" bind:checked={f.matchCase} /> {t.matchCase}</label>
      <label><input type="checkbox" bind:checked={f.wholeWord} /> {t.wholeWord}</label>
      <label><input type="checkbox" bind:checked={f.regex} /> {t.regularExpressions}</label>
      {#if replacing}<label><input type="checkbox" bind:checked={f.keepOpen} /> {t.keepOpen}</label>{/if}
    </fieldset>
    {#if replacing && f.regex}<p class="quiet hint">{t.groupsHint}</p>{/if}
    <div class="buttons">
      {#if replacing}
        <button type="button" disabled={!f.text} onclick={() => finder.findAll()}>{t.findAll}</button>
        <button type="submit" class="primary" disabled={!f.text}>{t.replaceAll}</button>
      {:else}
        <button type="submit" class="primary" disabled={!f.text}>{t.findAll}</button>
      {/if}
      <button type="button" onclick={() => dialog.close()}>{t.close}</button>
    </div>
  </div></form>
  <datalist id="find-texts">{#each finder.texts as x (x)}<option value={x}></option>{/each}</datalist>
  <datalist id="replace-texts">{#each finder.replacements as x (x)}<option value={x}></option>{/each}</datalist>
  <datalist id="file-types-list">{#each TYPES as x (x)}<option value={x}></option>{/each}</datalist>
</dialog>

<style>
  dialog { background: var(--raised); color: var(--text); border: 1px solid var(--line); border-radius: 8px; padding: 0; width: 560px; }
  dialog::backdrop { background: #0006; }
  .modes { display: flex; gap: 2px; padding: 10px 14px 0; border-bottom: 1px solid var(--line); }
  .modes button { padding: 6px 12px; border-radius: 4px 4px 0 0; color: var(--quiet); border-bottom: 2px solid transparent; }
  .modes button[aria-selected="true"] { color: var(--text); border-bottom-color: var(--accent); }
  .panel { display: flex; flex-direction: column; gap: 12px; padding: 16px 20px 18px; }
  .grid { display: grid; grid-template-columns: 110px 1fr; gap: 8px 14px; align-items: center; }
  .grid input { font-family: var(--mono); }
  .hint { margin: -6px 0 0 124px; font-size: 12px; }
  fieldset { border: 1px solid var(--line); border-radius: 6px; padding: 8px 12px 10px; display: grid; gap: 6px; margin: 0; }
  legend { padding: 0 4px; color: var(--quiet); font-size: 12px; }
  fieldset label { display: flex; gap: 8px; align-items: center; }
  .buttons { display: flex; gap: 8px; justify-content: flex-end; }
</style>

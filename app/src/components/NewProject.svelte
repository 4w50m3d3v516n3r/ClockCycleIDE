<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { api } from "../lib/api";
  import { dialogs } from "../lib/dialog.svelte";
  import { isProjectName } from "../lib/format";
  import { ide } from "../lib/ide.svelte";
  import { t } from "../lib/strings";

  const templates = $derived(ide.environment?.templates ?? []);
  let chosen = $state("hello");
  let name = $state("hello-c64");
  let folder = $state(ide.config?.projects ?? "");
  let working = $state(false);
  const good = $derived(isProjectName(name));

  async function choose() {
    const d = await open({ directory: true, title: t.folder, ...(folder && { defaultPath: folder }) });
    if (d) folder = d;
  }

  async function create() {
    if (!good || working) return;
    if (!folder) await choose();
    if (!folder) return;
    working = true;
    try {
      await ide.openProject(await api.createProject(folder, name, chosen));
    } catch (e) {
      await dialogs.tell(t.newProject, e);
    } finally {
      working = false;
    }
  }
</script>

<main class="scroll">
  <form onsubmit={(e) => (e.preventDefault(), void create())}>
    <h1>{t.newProject}</h1>
    <fieldset>
      <legend>{t.template}</legend>
      <div class="templates">
        {#each templates as x (x.name)}
          <label class={{ chosen: chosen === x.name }}>
            <input type="radio" name="template" value={x.name} bind:group={chosen} />
            {#if x.picture}<img src="data:image/png;base64,{x.picture}" alt="" />{/if}
            <strong>{x.name}</strong>
            <span class="quiet">{x.about}</span>
          </label>
        {/each}
      </div>
    </fieldset>
    <label class="field">
      <span>{t.name}</span>
      <input id="project-name" bind:value={name} spellcheck="false" autocomplete="off" aria-invalid={!good} aria-describedby="name-hint" />
      <small id="name-hint" class={good ? "quiet" : "wrong"}>{good ? t.nameHint : t.badName}</small>
    </label>
    <div class="field">
      <label for="project-folder">{t.folder}</label>
      <div class="row">
        <input id="project-folder" bind:value={folder} spellcheck="false" autocomplete="off" />
        <button type="button" onclick={choose}>{t.choose}</button>
      </div>
    </div>
    <div class="row">
      <button class="primary" type="submit" disabled={!good || working}>{working ? t.creating : t.create}</button>
      <button type="button" onclick={() => (ide.page = "main")}>{t.cancel}</button>
    </div>
  </form>
</main>

<style>
  main { height: 100%; }
  form { max-width: 900px; margin: 5vh auto 40px; padding: 0 24px; display: grid; gap: 22px; }
  fieldset { border: 0; padding: 0; margin: 0; }
  legend { padding: 0 0 8px; }
  .templates { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: 12px; }
  .templates label { display: grid; gap: 4px; align-content: start; padding: 10px; border: 1px solid var(--line); border-radius: 8px; background: var(--raised); cursor: pointer; position: relative; }
  .templates label:hover { background: var(--hover); }
  .templates label.chosen { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }
  .templates label:has(:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
  .templates input { position: absolute; opacity: 0; }
  img { width: 100%; image-rendering: pixelated; border-radius: 4px; }
  .field { display: grid; gap: 5px; }
  .row { display: flex; gap: 8px; }
  .row input { flex: 1; }
  .wrong { color: var(--bad); }
</style>

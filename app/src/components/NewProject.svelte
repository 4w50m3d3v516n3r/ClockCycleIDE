<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { api, type ExampleInfo } from "../lib/api";
  import { dialogs } from "../lib/dialog.svelte";
  import { isProjectName } from "../lib/format";
  import { ide } from "../lib/ide.svelte";
  import { t } from "../lib/strings";

  const templates = $derived(ide.environment?.templates ?? []);
  let examples = $state<ExampleInfo[]>([]);
  /** "template:hello" or "example:sprites". */
  let chosen = $state("template:hello");
  let name = $state("hello-c64");
  /** The person has typed a name: choosing doesn't change it any more. */
  let named = $state(false);
  let folder = $state(ide.config?.projects ?? "");
  let working = $state(false);
  /** For an example: build it and start it in VICE once it is open, as Ctrl+F5 does. */
  let runIt = $state(true);
  const good = $derived(isProjectName(name));
  const groups = $derived([
    { title: t.basicExamples, items: examples.filter((e) => e.group === "basics") },
    { title: t.effectExamples, items: examples.filter((e) => e.group === "effects") },
    { title: t.uiExamples, items: examples.filter((e) => e.group === "ui") },
  ]);

  $effect(() => {
    api.examples().then((e) => (examples = e)).catch(() => (examples = []));
  });

  function choose(kind: "template" | "example", value: string) {
    chosen = `${kind}:${value}`;
    if (!named) name = kind === "template" ? `${value}-c64` : value;
  }

  async function chooseFolder() {
    const d = await open({ directory: true, title: t.folder, ...(folder && { defaultPath: folder }) });
    if (d) folder = d;
  }

  async function create() {
    if (!good || working) return;
    if (!folder) await chooseFolder();
    if (!folder) return;
    working = true;
    try {
      const [kind, value] = chosen.split(":") as [string, string];
      if (kind === "example") {
        await ide.openProject(await api.createExample(folder, name, value));
        await ide.open("README.md");
        if (runIt) void ide.build("run");
      } else {
        await ide.openProject(await api.createProject(folder, name, value));
      }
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
      <legend>{t.templates}</legend>
      <div class="templates">
        {#each templates as x (x.name)}
          <label class={{ chosen: chosen === `template:${x.name}` }}>
            <input type="radio" name="start" value={x.name} checked={chosen === `template:${x.name}`} onchange={() => choose("template", x.name)} />
            {#if x.picture}<img src="data:image/png;base64,{x.picture}" alt="" />{/if}
            <strong>{x.name}</strong>
            <span class="quiet">{x.about}</span>
          </label>
        {/each}
      </div>
    </fieldset>
    {#each groups as g (g.title)}
      {#if g.items.length}
        <fieldset>
          <legend>{g.title}</legend>
          <div class="templates">
            {#each g.items as x (x.name)}
              <label class={{ chosen: chosen === `example:${x.name}` }} title={t.readmeTip}>
                <input type="radio" name="start" value="example:{x.name}" checked={chosen === `example:${x.name}`} onchange={() => choose("example", x.name)} />
                {#if x.picture}<img src="data:image/png;base64,{x.picture}" alt="" />{/if}
                <strong>{x.title}</strong>
                <span class="quiet">{x.about}</span>
                <span class="level" aria-label={t.levels[x.level]} title={t.levels[x.level]}>{"●".repeat(x.level)}{"○".repeat(3 - x.level)}</span>
              </label>
            {/each}
          </div>
        </fieldset>
      {/if}
    {/each}
    <label class="field">
      <span>{t.name}</span>
      <input id="project-name" bind:value={name} oninput={() => (named = true)} spellcheck="false" autocomplete="off" aria-invalid={!good} aria-describedby="name-hint" />
      <small id="name-hint" class={good ? "quiet" : "wrong"}>{good ? t.nameHint : t.badName}</small>
    </label>
    <div class="field">
      <label for="project-folder">{t.folder}</label>
      <div class="row">
        <input id="project-folder" bind:value={folder} spellcheck="false" autocomplete="off" />
        <button type="button" onclick={chooseFolder}>{t.choose}</button>
      </div>
    </div>
    {#if chosen.startsWith("example:")}
      <label class="check"><input type="checkbox" bind:checked={runIt} /> {t.runExample}</label>
    {/if}
    <div class="row">
      <button class="primary" type="submit" disabled={!good || working}>{working ? t.creating : t.create}</button>
      <button type="button" onclick={() => (ide.page = "main")}>{t.cancel}</button>
    </div>
  </form>
</main>

<style>
  main { height: 100%; }
  form { max-width: 1000px; margin: 5vh auto 40px; padding: 0 24px; display: grid; gap: 22px; }
  fieldset { border: 0; padding: 0; margin: 0; }
  legend { padding: 0 0 8px; }
  .templates { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: 12px; }
  .templates label { display: grid; gap: 4px; align-content: start; padding: 10px; border: 1px solid var(--line); border-radius: 8px; background: var(--raised); cursor: pointer; position: relative; }
  .templates label:hover { background: var(--hover); }
  .templates label.chosen { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }
  .templates label:has(:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
  .templates input { position: absolute; opacity: 0; }
  .level { color: var(--accent); letter-spacing: 2px; font-size: 11px; }
  img { width: 100%; image-rendering: pixelated; border-radius: 4px; }
  .field { display: grid; gap: 5px; }
  .row { display: flex; gap: 8px; }
  .row input { flex: 1; }
  .wrong { color: var(--bad); }
  .check { display: flex; gap: 6px; align-items: center; }
</style>

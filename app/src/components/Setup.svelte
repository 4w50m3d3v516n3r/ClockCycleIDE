<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import type { Snippet } from "svelte";
  import { ide } from "../lib/ide.svelte";
  import { LANGUAGES, t } from "../lib/strings";

  const e = $derived(ide.environment);
  const version = $derived(e?.vice ? e.vice.version.join(".") : "");

  /** The row whose install ran last shows its output. */
  let shown = $state<"compiler" | "vice" | "tools" | null>(null);

  async function choose(what: "sdk" | "vice" | "courses") {
    const dir = await open({ directory: true, title: what === "sdk" ? t.sdkChoose : what === "vice" ? t.viceChoose : t.coursesChoose });
    if (dir) await ide.configure({ [what]: dir });
  }
</script>

{#snippet item(title: string, good: boolean, body: Snippet)}
  <section>
    <span class={["mark", good ? "good" : "bad"]} aria-hidden="true">{good ? "✓" : "!"}</span>
    <div>
      <h2>{title} <small class={good ? "good" : "bad"}>{good ? t.ready : t.missing}</small></h2>
      {@render body()}
    </div>
  </section>
{/snippet}

{#snippet compilerBody()}
  {#if e?.problem}
    <p class="bad">{e.problem}</p>
  {:else if e?.compiler}
    <p class="quiet">{t.compilerOk}</p>
  {:else}
    <p>{t.compilerNone}</p>
    <div class="row">
      <button class="primary" disabled={!!ide.busy} onclick={() => ((shown = "compiler"), ide.install())}>{ide.busy === "installing" ? t.installing : t.install}</button>
      {#if ide.busy === "installing"}<button onclick={() => ide.cancel()}>{t.cancel}</button>{/if}
    </div>
    {@render output("compiler")}
  {/if}
{/snippet}

{#snippet output(row: typeof shown)}
  {#if shown === row && ide.output.length}<pre>{ide.output.slice(-6).join("\n")}</pre>{/if}
{/snippet}

{#snippet toolsBody()}
  {#if e?.buildTools}
    <p class="quiet">{t.buildToolsOk}</p>
  {:else}
    <p>{t.buildToolsNone}</p>
    <div class="row">
      <button id="install-tools" class="primary" disabled={!!ide.busy} onclick={() => ((shown = "tools"), ide.installBuildTools())}>
        {ide.busy === "installingTools" ? t.installing : t.installTools}
      </button>
    </div>
    {@render output("tools")}
  {/if}
{/snippet}

{#snippet sdkBody()}
  <p class={{ quiet: e?.sdk && !e.sdkProblem }}>
    {e?.sdkProblem ?? (e?.sdk && e.sdk === e.sdkOwn ? t.sdkOwn(e.sdkRelease, e.sdk) : (e?.sdk ?? t.sdkNone))}
  </p>
  <div class="row">
    <button id="choose-sdk" onclick={() => choose("sdk")}>{t.choose}</button>
    {#if e?.sdkOwn && e.sdk !== e.sdkOwn}<button onclick={() => ide.configure({ sdk: null })}>{t.sdkOwnButton}</button>{/if}
  </div>
{/snippet}

{#snippet viceBody()}
  <p class={{ quiet: e?.viceOk }}>{!e?.vice ? t.viceNone : e.viceOk ? t.viceOk(version, e.vice.path) : t.viceOld(version, e.vice.path)}</p>
  <div class="row">
    {#if !e?.viceOk}
      <button id="download-vice" class="primary" disabled={!!ide.busy} onclick={() => ((shown = "vice"), ide.installVice())}>
        {ide.busy === "installingVice" ? t.downloading : t.downloadVice}
      </button>
      {#if ide.busy === "installingVice"}<button onclick={() => ide.cancel()}>{t.cancel}</button>{/if}
    {/if}
    <button id="choose-vice" disabled={ide.busy === "installingVice"} onclick={() => choose("vice")}>{t.choose}</button>
  </div>
  {@render output("vice")}
{/snippet}

<main class="scroll">
  <div class="page">
    <header>
      <h1>{t.setup}</h1>
      <p class="quiet">{t.setupIntro}</p>
    </header>
    {#if e}
      {@render item(t.compiler, e.compiler && !e.problem, compilerBody)}
      {@render item(t.buildTools, e.buildTools, toolsBody)}
      {@render item(t.sdk, !!e.sdk && !e.sdkProblem, sdkBody)}
      {@render item(t.vice, e.viceOk, viceBody)}
      <section class="option">
        <div>
          <h2><label for="language">{t.language}</label></h2>
          <p class="quiet">{t.languageAbout}</p>
          <div class="row">
            <select id="language" value={ide.config?.language ?? ""} onchange={(x) => ide.configure({ language: x.currentTarget.value || null })}>
              <option value="">{t.languageAuto}</option>
              {#each LANGUAGES as l (l)}<option value={l}>{t.languageNames[l]}</option>{/each}
            </select>
          </div>
        </div>
      </section>
      <section class="option">
        <div>
          <h2>{t.coursesFolder}</h2>
          <p class="quiet">{t.coursesAbout}</p>
          <p id="courses-folder">{ide.config?.courses ?? t.coursesOwn}</p>
          <div class="row">
            <button id="choose-courses" onclick={() => choose("courses")}>{t.choose}</button>
            {#if ide.config?.courses}<button onclick={() => ide.configure({ courses: null })}>{t.coursesOwnButton}</button>{/if}
          </div>
        </div>
      </section>
    {:else}
      <p role="status">{t.checking}</p>
    {/if}
    <div class="row">
      <button class={{ primary: ide.ready }} onclick={() => (ide.page = "main")}>{t.close}</button>
      <button disabled={!e || !!ide.busy} onclick={() => ide.check()}>{t.checkAgain}</button>
    </div>
  </div>
</main>

<style>
  main { height: 100%; }
  .page { max-width: 720px; margin: 6vh auto 40px; padding: 0 24px; display: grid; gap: 14px; }
  header { margin-bottom: 8px; }
  section { display: flex; gap: 14px; background: var(--raised); border: 1px solid var(--line); border-radius: 8px; padding: 14px 16px; }
  .option { padding-left: 52px; }
  section > div { display: grid; gap: 8px; min-width: 0; flex: 1; }
  p { overflow-wrap: anywhere; }
  small { font-weight: 400; font-size: 12px; margin-left: 6px; }
  .mark { flex: none; width: 22px; height: 22px; border-radius: 50%; display: grid; place-items: center; font-weight: 700; border: 1.5px solid; }
  .good { color: var(--good); }
  .bad { color: var(--warning); }
  .row { display: flex; gap: 8px; }
  pre { margin: 0; font: 11px/1.5 var(--mono); color: var(--quiet); overflow: hidden; }
</style>

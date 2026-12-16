<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import type { Snippet } from "svelte";
  import { ide } from "../lib/ide.svelte";
  import { LANGUAGES, t } from "../lib/strings";

  const e = $derived(ide.environment);
  const linux = $derived(!!e?.linux?.length);
  const version = $derived(e?.vice ? e.vice.version.join(".") : "");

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

{#snippet linuxBody()}
  {#if !linux}
    <p>{e?.linux === null ? t.wslNone : t.wslEmpty}</p>
    <code class="command">wsl --install -d Ubuntu-24.04</code>
  {:else}
    <p class="quiet">{e?.distro ? t.wslOk(e.distro) : t.linuxHere}</p>
    {#if e!.linux!.length > 1}
      <label>
        {t.linuxChoice}
        <select value={e!.distro} onchange={(x) => ide.configure({ distro: x.currentTarget.value })}>
          {#each e!.linux! as d (d)}<option>{d}</option>{/each}
        </select>
      </label>
    {/if}
  {/if}
  {#if e?.problem}<p class="bad">{e.problem}</p>{/if}
{/snippet}

{#snippet compilerBody()}
  {#if e?.compiler}
    <p class="quiet">{t.compilerOk}</p>
  {:else if !linux || e?.problem}
    <p class="quiet">{t.compilerWaits}</p>
  {:else}
    <p>{t.compilerNone}</p>
    <div class="row">
      <button class="primary" disabled={!!ide.busy} onclick={() => ide.install()}>{ide.busy === "installing" ? t.installing : t.install}</button>
      {#if ide.busy === "installing"}<button onclick={() => ide.cancel()}>{t.cancel}</button>{/if}
    </div>
    {#if ide.output.length}<pre>{ide.output.slice(-6).join("\n")}</pre>{/if}
  {/if}
{/snippet}

{#snippet sdkBody()}
  <p class={{ quiet: e?.sdk && !e.sdkProblem }}>{e?.sdkProblem ?? e?.sdk ?? t.sdkNone}</p>
  <div class="row"><button id="choose-sdk" onclick={() => choose("sdk")}>{t.choose}</button></div>
{/snippet}

{#snippet viceBody()}
  <p class={{ quiet: e?.viceOk }}>{!e?.vice ? t.viceNone : e.viceOk ? t.viceOk(version, e.vice.path) : t.viceOld(version, e.vice.path)}</p>
  <div class="row"><button id="choose-vice" onclick={() => choose("vice")}>{t.choose}</button></div>
{/snippet}

<main class="scroll">
  <div class="page">
    <header>
      <h1>{t.setup}</h1>
      <p class="quiet">{t.setupIntro}</p>
    </header>
    {#if e}
      {@render item(t.linux, linux && !e.problem, linuxBody)}
      {@render item(t.compiler, e.compiler, compilerBody)}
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
  .command { background: var(--field); padding: 8px 10px; border-radius: 5px; user-select: all; }
  pre { margin: 0; font: 11px/1.5 var(--mono); color: var(--quiet); overflow: hidden; }
</style>

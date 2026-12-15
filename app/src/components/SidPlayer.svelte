<script lang="ts">
  // A SID file of any player: what its header says, its tunes to play, what the SID does, and what the analyser hears.
  import { save } from "@tauri-apps/plugin-dialog";
  import { api, type Analysis, type SidShown } from "../lib/api";
  import { dialogs } from "../lib/dialog.svelte";
  import { baseName } from "../lib/format";
  import { sound } from "../lib/music.svelte";
  import { t } from "../lib/strings";
  import SidView from "./SidView.svelte";

  let { file }: { file: string } = $props();
  let header = $state.raw<SidShown | null>(null);
  let problem = $state<string | null>(null);
  let tune = $state(0);
  let seconds = $state(60);
  let analysis = $state.raw<Analysis | null>(null);
  let analysing = $state(false);

  const status = $derived(sound.owner === file ? sound.status : null);
  const playing = $derived(sound.owner === file && sound.playing);
  const hex = (v: number, n = 4) => "$" + v.toString(16).toUpperCase().padStart(n, "0");

  $effect(() => {
    const f = file;
    header = null;
    analysis = null;
    api.music
      .readSid(f)
      .then((h) => {
        header = h;
        tune = h.start;
        problem = null;
      })
      .catch((e) => (problem = String(e)));
  });

  async function play() {
    sound.owner = file;
    await sound.run(api.music.playSid(file, tune));
  }

  async function analyse() {
    analysing = true;
    try {
      analysis = await api.music.analyseSid(file, tune, seconds);
    } catch (e) {
      await dialogs.tell(t.analyse, String(e));
    } finally {
      analysing = false;
    }
  }

  async function wav() {
    const to = await save({ title: t.exportWav, defaultPath: `${baseName(file).replace(/\.(sid|sf2|ct)$/i, "")}-${tune + 1}.wav`, filters: [{ name: t.songFormats.wav, extensions: ["wav"] }] });
    if (!to) return;
    try {
      await api.music.exportSid(file, tune, seconds, to);
    } catch (e) {
      await dialogs.tell(t.exportWav, String(e));
    }
  }

  const percent = (a: number, b: number) => (b ? Math.round((a / b) * 100) : 0);
</script>

<div class="player">
  {#if problem}
    <p class="bad">{file}: {problem}</p>
  {:else if header}
    {@const h = header}
    <section class="info">
      <h2>{h.name || baseName(file)}</h2>
      <p>{h.author}{h.released ? ` · ${h.released}` : ""}</p>
      <dl>
        <dt>{t.sidFormat}</dt>
        <dd>{h.rsid ? "RSID" : "PSID"} {t.sidVersion(h.version)}</dd>
        <dt>{t.sidMemory}</dt>
        <dd class="mono">{hex(h.load)}–{hex(h.end - 1)}</dd>
        <dt>{t.sidCalls}</dt>
        <dd class="mono">init {hex(h.init)}, play {h.play ? hex(h.play) : t.ownInterrupt}</dd>
        <dt>{t.chip}</dt>
        <dd>{h.model === "Mos8580" ? "8580" : h.model === "Mos6581" ? "6581" : t.either}{h.secondSid ? `, ${t.moreSids(hex(h.secondSid), h.thirdSid ? hex(h.thirdSid) : "")}` : ""}</dd>
        <dt>{t.video}</dt>
        <dd>{h.video === "Ntsc" ? "NTSC" : h.video === "Pal" ? "PAL" : t.either}{h.timer[tune] ? ` · ${t.timerTune}` : ""}</dd>
      </dl>
      {#if h.problem}<p class="bad">{h.problem}</p>{/if}
      {#if h.secondSid}<p class="quiet small">{t.onlyFirstSid}</p>{/if}
      <div class="controls">
        <label>{t.tune}
          <select bind:value={tune}>
            {#each { length: h.tunes } as _, i (i)}<option value={i}>{i + 1}{i === h.start ? ` (${t.startTune})` : ""}</option>{/each}
          </select>
        </label>
        <button onclick={play} disabled={!!h.problem}>{t.menu.playTune.replace("&", "")}</button>
        <button onclick={() => sound.stop()} disabled={!playing}>{t.menu.stopMusic.replace("&", "")}</button>
        <label title={t.secondsTip}>{t.seconds}<input type="number" min="1" max="600" bind:value={seconds} /></label>
        <button onclick={analyse} disabled={analysing || !!h.problem}>{analysing ? t.analysing : t.analyse}</button>
        <button onclick={wav} disabled={!!h.problem}>{t.exportWav}…</button>
      </div>
      {#if sound.error && sound.owner === file}<p class="bad small">{sound.error}</p>{/if}
    </section>
    <section class="state">
      <SidView s={status} video={h.video ?? "Pal"} />
    </section>
    {#if analysis}
      {@const a = analysis}
      <section class="analysis" aria-label={t.analysisTitle}>
        <h3>{t.analysisTitle}</h3>
        <p class="quiet small">
          {t.analysisSummary(a.frames, a.speed, a.notes)}
        </p>
        {#if !a.found.length}<p>{t.nothingFound}</p>{/if}
        <ul>
          {#each a.found as f (f.kind)}
            <li>
              <strong>{t.techniques[f.kind].name}</strong>
              <span class="quiet small">
                {[0, 1, 2]
                  .filter((v) => f.voices[v])
                  .map((v) => t.inVoice(v + 1, percent(f.voices[v]!, f.of[v]!), f.unit))
                  .join(", ")}
              </span>
              <p>{t.techniques[f.kind].text}</p>
            </li>
          {/each}
        </ul>
        <p class="quiet small">{t.analysisNote}</p>
      </section>
    {/if}
  {:else}
    <p class="quiet">{t.reading}</p>
  {/if}
</div>

<style>
  .player { position: absolute; inset: 0; overflow: auto; background: var(--ground); padding: 16px 20px; display: grid; grid-template-columns: minmax(0, 1fr) 300px; align-content: start; gap: 16px 24px; }
  h2 { margin: 0; font-size: 18px; }
  h3 { margin: 0 0 6px; font-size: 12px; font-weight: 600; color: var(--quiet); text-transform: uppercase; letter-spacing: 0.04em; }
  p { margin: 0; }
  .info { display: grid; gap: 8px; align-content: start; }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 2px 12px; margin: 0; font-size: 13px; }
  dt { color: var(--quiet); }
  dd { margin: 0; }
  .mono { font-family: var(--mono, monospace); }
  .small { font-size: 12px; }
  .controls { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  .controls label { display: flex; gap: 4px; align-items: center; }
  .controls input { width: 60px; }
  .analysis { grid-column: 1 / -1; }
  ul { list-style: none; padding: 0; margin: 8px 0; display: grid; gap: 8px; }
  li p { font-size: 13px; color: var(--quiet); }
  .bad { color: var(--bad); }
</style>

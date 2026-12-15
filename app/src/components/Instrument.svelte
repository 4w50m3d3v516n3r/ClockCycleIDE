<script lang="ts">
  import { noteName, options, sound, INSTRUMENTS, type InstrumentShown, type MusicDesigner, type LibrarySound } from "../lib/music.svelte";
  import { t } from "../lib/strings";

  let { d }: { d: MusicDesigner } = $props();
  /** Mistakes beside the fields: of the tables, and of the rest. */
  let wrong = $state<Record<string, string | null>>({});

  const ins = $derived(d.song?.instruments[d.instrument - 1]);
  const hex = (v: number) => v.toString(16).toUpperCase().padStart(2, "0");

  function set(field: string, change: Partial<InstrumentShown>) {
    wrong[field] = d.setInstrument(change);
  }

  /** One of the envelope's four values, 0 to 15. */
  function nibble(which: "attack" | "decay" | "sustain" | "release", v: number) {
    if (!ins) return;
    const n = Math.max(0, Math.min(15, Math.round(v)));
    const [ad, sr] = [ins.attackDecay, ins.sustainRelease];
    const change =
      which === "attack"
        ? { attackDecay: (n << 4) | (ad & 15) }
        : which === "decay"
          ? { attackDecay: (ad & 0xf0) | n }
          : which === "sustain"
            ? { sustainRelease: (n << 4) | (sr & 15) }
            : { sustainRelease: (sr & 0xf0) | n };
    set("envelope", change);
  }

  let preset = $state<LibrarySound>("hardRestartBass");
  const listening = $derived(sound.owner === `preset:${preset}` && sound.playing);

  const table = (field: "wave" | "pulse" | "filter", text: string) => set(field, { [field]: text.split("\n").map((l) => l.trim()).filter(Boolean) });

  // The on-screen piano: two octaves from the tracker's.
  const KEYS = Array.from({ length: 25 }, (_, i) => i);
  const black = (i: number) => [1, 3, 6, 8, 10].includes(i % 12);
  let down = $state<number | null>(null);
  function press(n: number) {
    down = n;
    d.jam(n);
  }
  function lift() {
    if (down === null) return;
    down = null;
    d.release();
  }
</script>

{#if d.song && ins}
  <section class="instrument" aria-label={t.instrument}>
    <div class="head">
      <select aria-label={t.instrument} value={d.instrument} onchange={(e) => (d.instrument = Number(e.currentTarget.value))}>
        {#each d.song.instruments as x, i (i)}<option value={i + 1}>{hex(i + 1)} {x.name}</option>{/each}
      </select>
      <button title={t.newInstrumentTip} onclick={() => d.newInstrument(false)}>+</button>
    </div>
    <label>{t.name}<input value={ins.name} spellcheck="false" onchange={(e) => set("name", { name: e.currentTarget.value.trim().toUpperCase() })} /></label>
    {#if wrong.name}<p class="bad">{wrong.name}</p>{/if}
    <div class="adsr" title={t.adsrTip}>
      {#each [["attack", ins.attackDecay >> 4], ["decay", ins.attackDecay & 15], ["sustain", ins.sustainRelease >> 4], ["release", ins.sustainRelease & 15]] as const as [which, v] (which)}
        <label>
          <span>{t.adsr[which]}</span>
          <input type="range" min="0" max="15" value={v} onchange={(e) => nibble(which, Number(e.currentTarget.value))} />
          <span class="mono">{v.toString(16).toUpperCase()}</span>
        </label>
      {/each}
    </div>
    <div class="pair">
      <label title={t.gateTip}>{t.gate}<input type="number" min="0" max="15" value={ins.gate} onchange={(e) => set("gate", { gate: Number(e.currentTarget.value) })} /></label>
      <label class="check" title={t.hardRestartTip}><input type="checkbox" checked={ins.hardRestart} onchange={(e) => set("gate", { hardRestart: e.currentTarget.checked })} />{t.hardRestart}</label>
    </div>
    <label title={t.firstWaveTip}>{t.firstWave}
      <input
        class="mono"
        value={hex(ins.firstWave)}
        spellcheck="false"
        onchange={(e) => {
          const v = parseInt(e.currentTarget.value || "0", 16);
          if (v >= 0 && v < 256) set("gate", { firstWave: v });
        }}
      />
    </label>
    {#if wrong.gate}<p class="bad">{wrong.gate}</p>{/if}
    <div class="vibrato" title={t.vibratoTip}>
      <span>{t.vibrato}</span>
      {#each ["delay", "speed", "depth"] as const as k (k)}
        <label>{t.vibratoParts[k]}<input type="number" min="0" max={k === "depth" ? 15 : 255} value={ins.vibrato[k]} onchange={(e) => set("vibrato", { vibrato: { ...ins.vibrato, [k]: Number(e.currentTarget.value) } })} /></label>
      {/each}
    </div>
    {#if wrong.vibrato}<p class="bad">{wrong.vibrato}</p>{/if}
    {#each ["wave", "pulse", "filter"] as const as field (field)}
      <label class="table" title={t.tableTips[field]}>
        <span>{t.tables[field]}</span>
        <textarea class="mono" rows={Math.max(2, Math.min(8, ins[field].length + 1))} spellcheck="false" value={ins[field].join("\n")} onchange={(e) => table(field, e.currentTarget.value)}></textarea>
      </label>
      {#if wrong[field]}<p class="bad">{wrong[field]}</p>{/if}
    {/each}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="piano" aria-label={t.piano} onpointerup={lift} onpointerleave={lift}>
      {#each KEYS as i (i)}
        {@const n = Math.min(95, options.octave * 12 + i)}
        <button
          class={[black(i) ? "black" : "white", down === n && "down"]}
          title={noteName(n)}
          aria-label={noteName(n)}
          tabindex="-1"
          onpointerdown={(e) => (e.preventDefault(), press(n))}
          onpointerenter={(e) => e.buttons === 1 && down !== null && down !== n && press(n)}
        ></button>
      {/each}
    </div>
    <p class="quiet small">{t.pianoHelp}</p>
    <div class="library" title={t.libraryTip}>
      <label>{t.library}
        <select bind:value={preset}>
          {#each INSTRUMENTS as s (s)}<option value={s}>{t.menu.sounds[s].replace("&", "")}</option>{/each}
        </select>
      </label>
      <p class="quiet small">{t.soundNotes[preset]}</p>
      <div class="buttons">
        <button onclick={() => (listening ? sound.stop() : d.listen(preset))} disabled={d.playing}>{listening ? t.menu.stopMusic.replace("&", "") : t.listen}</button>
        <button onclick={() => d.newPresetInstrument(preset, false)}>{t.addInstrument}</button>
        <button title={t.addWithDemoTip} onclick={() => d.newPresetInstrument(preset, true)}>{t.addWithDemo}</button>
      </div>
    </div>
  </section>
{/if}

<style>
  .instrument { display: flex; flex-direction: column; gap: 6px; font-size: 13px; }
  .head { display: flex; gap: 4px; }
  .head select { flex: 1; min-width: 0; }
  .head button { padding: 0 10px; }
  label { display: grid; grid-template-columns: 64px 1fr; align-items: center; gap: 6px; }
  input:not([type="checkbox"]), select, textarea { min-width: 0; width: 100%; }
  .adsr { display: grid; gap: 2px; }
  .adsr label { grid-template-columns: 64px 1fr 14px; }
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .pair label { grid-template-columns: auto 1fr; }
  .check { display: flex; gap: 6px; }
  .vibrato { display: grid; grid-template-columns: 64px repeat(3, 1fr); gap: 4px; align-items: center; }
  .vibrato label { display: grid; grid-template-columns: 1fr; font-size: 11px; color: var(--quiet); gap: 1px; }
  .table { align-items: start; }
  .table span { padding-top: 3px; }
  textarea { resize: vertical; font-size: 12px; line-height: 1.4; }
  .mono { font-family: var(--mono, monospace); }
  .bad { color: var(--bad); margin: 0; font-size: 12px; }
  .small { font-size: 12px; margin: 0; }
  .piano { position: relative; display: flex; height: 64px; margin-top: 4px; user-select: none; touch-action: none; }
  .piano button { padding: 0; border-radius: 0 0 3px 3px; }
  .white { flex: 1; background: #e8e8e8; border: 1px solid #555; height: 100%; }
  .black { width: 0; z-index: 1; position: relative; background: none; border: 0; }
  .black::after { content: ""; position: absolute; left: -6px; top: 0; width: 12px; height: 38px; background: #222; border: 1px solid #000; border-radius: 0 0 2px 2px; }
  .library { display: grid; gap: 4px; border-top: 1px solid var(--line); padding-top: 8px; }
  .buttons { display: flex; gap: 4px; flex-wrap: wrap; }
  .white.down { background: var(--accent); }
  .black.down::after { background: var(--accent); }
</style>

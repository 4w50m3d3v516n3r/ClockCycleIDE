<script lang="ts">
  // The sound effects' designer: one column for each frame, with its frequency, waveform and pulse width.
  import { NOTES, noteName, PRESETS, type MusicDesigner, type Preset } from "../lib/music.svelte";
  import { t } from "../lib/strings";

  let { d }: { d: MusicDesigner } = $props();
  let canvas = $state<HTMLCanvasElement>();
  let wrong = $state<string | null>(null);
  /** While the mouse draws: the steps as they would be. */
  let drawing = $state.raw<[number, number, number][] | null>(null);
  let hover = $state<number | null>(null);
  let last: { step: number; lane: Lane; value: number } | null = null;

  const fx = $derived(d.song?.effects[d.effect]);
  const steps = $derived(drawing ?? fx?.steps ?? []);
  const clock = $derived(d.song?.video === "Ntsc" ? 1022727 : 985248);
  const hex = (v: number, n = 2) => v.toString(16).toUpperCase().padStart(n, "0");

  /** Width of a frame, and the lanes' heights. */
  const W = 12;
  const FREQ = 150;
  const BITS = [
    [0x80, "noise"],
    [0x40, "pulse"],
    [0x20, "saw"],
    [0x10, "triangle"],
    [0x04, "ring"],
    [0x02, "sync"],
    [0x01, "gate"],
  ] as const;
  const BIT = 13;
  const PULSE = 40;
  const TOP = { freq: 0, bits: FREQ + 6, pulse: FREQ + 12 + BITS.length * BIT };
  const HEIGHT = TOP.pulse + PULSE;
  type Lane = "freq" | "pulse" | number;

  /** Frequencies from $0100 to $FFFF, on a scale where each octave is as high. */
  const yOf = (f: number) => FREQ - (Math.max(0, Math.log2(Math.max(f, 256)) - 8) / 8) * FREQ;
  const freqOf = (y: number) => Math.round(Math.min(65535, 2 ** (8 + ((FREQ - Math.max(0, Math.min(FREQ, y))) / FREQ) * 8)));
  /** The note nearest to a frequency. */
  const nearest = (f: number) => {
    const n = Math.round(57 + 12 * Math.log2(((f * clock) / 16777216) / 440));
    return n >= 0 && n < NOTES ? noteName(n) : "–";
  };

  $effect(() => {
    if (!canvas) return;
    const n = Math.max(steps.length + 8, 40);
    canvas.width = n * W;
    canvas.height = HEIGHT;
    const g = canvas.getContext("2d")!;
    g.fillStyle = "#101418";
    g.fillRect(0, 0, canvas.width, canvas.height);
    // Octaves, and every 10th frame.
    g.strokeStyle = "#ffffff12";
    g.beginPath();
    for (let o = 9; o < 16; o++) g.moveTo(0, yOf(2 ** o) + 0.5), g.lineTo(canvas.width, yOf(2 ** o) + 0.5);
    for (let i = 10; i < n; i += 10) g.moveTo(i * W + 0.5, 0), g.lineTo(i * W + 0.5, HEIGHT);
    g.stroke();
    steps.forEach(([wave, f, pulse], i) => {
      const x = i * W;
      const gate = wave & 1;
      g.fillStyle = gate ? "#5fd17a" : "#3d7a4a";
      const y = yOf(f);
      g.fillRect(x + 1, y, W - 2, FREQ - y);
      BITS.forEach(([bit], b) => {
        g.fillStyle = wave & bit ? "#9cdcfe" : "#ffffff0c";
        g.fillRect(x + 1, TOP.bits + b * BIT + 1, W - 2, BIT - 2);
      });
      g.fillStyle = pulse ? "#dcdcaa" : "#ffffff0c";
      const ph = pulse ? (pulse / 255) * PULSE : PULSE;
      g.fillRect(x + 1, TOP.pulse + PULSE - ph, W - 2, ph);
    });
    if (hover !== null) {
      g.strokeStyle = "#ffffff80";
      g.strokeRect(hover * W + 0.5, 0.5, W - 1, HEIGHT - 1);
    }
  });

  const at = (e: PointerEvent) => {
    const r = canvas!.getBoundingClientRect();
    const [x, y] = [e.clientX - r.left, e.clientY - r.top];
    const step = Math.floor(x / W);
    const lane: Lane | null = y < FREQ ? "freq" : y >= TOP.bits && y < TOP.bits + BITS.length * BIT ? Math.floor((y - TOP.bits) / BIT) : y >= TOP.pulse ? "pulse" : null;
    return { step, lane, y };
  };

  /** What the mouse puts into a step. */
  function apply(all: [number, number, number][], step: number, lane: Lane, value: number) {
    const s = all[step];
    if (!s) return;
    if (lane === "freq") s[1] = value;
    else if (lane === "pulse") s[2] = value;
    else s[0] = value ? s[0] | BITS[lane]![0] : s[0] & ~BITS[lane]![0];
  }

  function down(e: PointerEvent) {
    if (!fx) return;
    const { step, lane, y } = at(e);
    if (lane === null || step >= fx.steps.length) return;
    canvas!.setPointerCapture(e.pointerId);
    const all = fx.steps.map((s) => [...s] as [number, number, number]);
    const value =
      lane === "freq" ? freqOf(y) : lane === "pulse" ? Math.round(Math.max(0, Math.min(1, (TOP.pulse + PULSE - y) / PULSE)) * 255) : all[step]![0] & BITS[lane]![0] ? 0 : 1;
    apply(all, step, lane, value);
    last = { step, lane, value };
    drawing = all;
  }

  function move(e: PointerEvent) {
    const { step, lane, y } = at(e);
    hover = step < steps.length ? step : null;
    if (!drawing || !last) return;
    const all = drawing.map((s) => [...s] as [number, number, number]);
    const value = last.lane === "freq" ? freqOf(y) : last.lane === "pulse" ? Math.round(Math.max(0, Math.min(1, (TOP.pulse + PULSE - y) / PULSE)) * 255) : last.value;
    // Every frame between the last place and this one.
    const [a, b] = [Math.min(last.step, step), Math.max(last.step, step)];
    for (let i = a; i <= b; i++) {
      const v = typeof last.lane === "number" || b === a ? value : Math.round(last.value + ((value - last.value) * (i - last.step)) / (step - last.step));
      apply(all, i, last.lane, v);
    }
    last = { ...last, step, value };
    void lane;
    drawing = all;
  }

  function up() {
    if (drawing) wrong = d.setEffect({ steps: drawing });
    drawing = null;
    last = null;
  }

  function frames(n: number) {
    if (!fx) return;
    const all = fx.steps.slice(0, Math.max(1, Math.min(250, n)));
    while (all.length < n && all.length < 250) all.push([...all[all.length - 1]!]);
    wrong = d.setEffect({ steps: all });
  }

  let preset = $state<Preset>("laser");
</script>

<div class="effects">
  <div class="list">
    {#each d.song?.effects ?? [] as e, i (i)}
      <button class={["plain", i === d.effect && "chosen"]} onclick={() => (d.effect = i)}>{i + 1}: {e.name}</button>
    {/each}
    {#if !d.song?.effects.length}<p class="quiet small">{t.noEffects}</p>{/if}
    <div class="add">
      <select aria-label={t.preset} bind:value={preset}>
        {#each PRESETS as p (p)}<option value={p}>{t.menu.presets[p].replace("&", "")}</option>{/each}
      </select>
      <button onclick={() => d.newEffect(preset)}>{t.addEffect}</button>
      <button title={t.randomTip} onclick={() => d.randomEffect()}>{t.random}</button>
    </div>
  </div>
  {#if fx}
    <div class="main">
      <div class="fields">
        <label>{t.name}<input value={fx.name} spellcheck="false" onchange={(e) => (wrong = d.setEffect({ name: e.currentTarget.value.trim().toUpperCase() }))} /></label>
        <label title={t.effectVoiceTip}>{t.voiceLabel}
          <select value={fx.voice} onchange={(e) => (wrong = d.setEffect({ voice: Number(e.currentTarget.value) }))}>
            {#each [1, 2, 3] as v (v)}<option value={v}>{v}</option>{/each}
          </select>
        </label>
        <label title={t.priorityTip}>{t.priority}<input type="number" min="0" max="255" value={fx.priority} onchange={(e) => (wrong = d.setEffect({ priority: Number(e.currentTarget.value) }))} /></label>
        <label title={t.adsrTip}>{t.attackDecay}<input class="mono" value={hex(fx.attackDecay)} onchange={(e) => (wrong = d.setEffect({ attackDecay: parseInt(e.currentTarget.value, 16) & 255 }))} /></label>
        <label title={t.adsrTip}>{t.sustainRelease}<input class="mono" value={hex(fx.sustainRelease)} onchange={(e) => (wrong = d.setEffect({ sustainRelease: parseInt(e.currentTarget.value, 16) & 255 }))} /></label>
        <label title={t.framesTip}>{t.frames}<input type="number" min="1" max="250" value={fx.steps.length} onchange={(e) => frames(Number(e.currentTarget.value))} /></label>
        <button onclick={() => d.playEffect()}>{t.playEffectButton}</button>
        <button title={t.mutateTip} onclick={() => d.mutateEffect()}>{t.mutate}</button>
        <button onclick={() => d.removeEffect()}>{t.remove}</button>
      </div>
      {#if wrong}<p class="bad small">{wrong}</p>{/if}
      <div class="timeline scroll">
        <div class="names">
          <span style:height="{FREQ}px">{t.frequency}</span>
          {#each BITS as [, name] (name)}<span style:height="{BIT}px" class="bit">{t.waveBits[name]}</span>{/each}
          <span style:height="{PULSE}px">{t.pulseWidth}</span>
        </div>
        <canvas
          bind:this={canvas}
          aria-label={t.effectSteps}
          onpointerdown={down}
          onpointermove={move}
          onpointerup={up}
          onpointercancel={() => ((drawing = null), (last = null))}
          onpointerleave={() => (hover = null)}
        ></canvas>
      </div>
      <p class="small" role="status">
        {#if hover !== null && steps[hover]}
          {@const [w, f, p] = steps[hover]!}
          {t.stepInfo(hover, hex(w), hex(f, 4), nearest(f), p ? hex(p) : t.keep)}
        {:else}<span class="quiet">{t.effectsHelp}</span>{/if}
      </p>
      <p class="quiet small">{t.effectsCode(d.song?.effects[d.effect]?.name ?? "")}</p>
    </div>
  {/if}
</div>

<style>
  .effects { grid-column: 1 / -1; grid-row: 2; display: grid; grid-template-columns: 200px minmax(0, 1fr); min-height: 0; }
  .list { border-right: 1px solid var(--line); padding: 8px; display: flex; flex-direction: column; gap: 2px; overflow: auto; }
  .list > button { text-align: left; padding: 3px 8px; }
  .list .chosen { background: var(--hover); outline: 1px solid var(--accent); }
  .add { display: grid; gap: 4px; margin-top: 8px; }
  .main { padding: 8px 12px; display: flex; flex-direction: column; gap: 8px; min-width: 0; min-height: 0; }
  .fields { display: flex; flex-wrap: wrap; gap: 8px 14px; align-items: center; font-size: 13px; }
  .fields label { display: flex; gap: 6px; align-items: center; }
  .fields input { width: 70px; }
  .fields input:first-child { width: 140px; }
  .mono { font-family: var(--mono, monospace); }
  .timeline { display: flex; overflow-x: auto; border: 1px solid var(--line); flex: none; }
  .names { display: flex; flex-direction: column; flex: none; width: 76px; font-size: 11px; color: var(--quiet); position: sticky; left: 0; background: var(--ground); z-index: 1; }
  .names span { display: flex; align-items: center; padding-left: 4px; box-sizing: border-box; }
  .names span:first-child { align-items: start; padding-top: 4px; margin-bottom: 6px; }
  .names .bit { line-height: 1; }
  .names span:last-child { margin-top: 6px; }
  canvas { display: block; cursor: crosshair; touch-action: none; }
  .small { font-size: 12px; margin: 0; }
  .bad { color: var(--bad); }
</style>

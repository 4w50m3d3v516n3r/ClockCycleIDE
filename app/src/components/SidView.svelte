<script lang="ts">
  // What the SID does now: the sound, the voices' loudness, the registers, and the time the player needs.
  import type { MusicStatus } from "../lib/api";
  import type { Video } from "../lib/music.svelte";
  import { t } from "../lib/strings";
  import { decimal } from "../lib/format";

  let { s, video, mute = 0 }: { s: MusicStatus | null; video: Video; mute?: number } = $props();
  let scope = $state<HTMLCanvasElement>();

  /** Cycles of a frame, and of a raster line. */
  const frame = $derived(video === "Ntsc" ? 263 * 65 : 312 * 63);
  const line = $derived(video === "Ntsc" ? 65 : 63);
  const lines = (c: number) => decimal(c / line);
  const hex = (v: number) => v.toString(16).toUpperCase().padStart(2, "0");
  const NAMES = ["FL", "FH", "PL", "PH", "CR", "AD", "SR"];
  /** 25 registers for each SID: one, or two. */
  const chips = $derived(Math.max(1, Math.floor((s?.registers.length ?? 25) / 25)));
  const voices = $derived(Array.from({ length: chips * 3 }, (_, v) => v));
  /** Where a voice's registers begin. */
  const base = (v: number) => Math.floor(v / 3) * 25 + (v % 3) * 7;

  $effect(() => {
    if (!scope) return;
    const g = scope.getContext("2d")!;
    const [w, h] = [scope.width, scope.height];
    g.fillStyle = "#101418";
    g.fillRect(0, 0, w, h);
    g.strokeStyle = "#ffffff18";
    g.beginPath();
    g.moveTo(0, h / 2 + 0.5);
    g.lineTo(w, h / 2 + 0.5);
    g.stroke();
    const samples = s?.scope ?? [];
    if (!samples.length) return;
    // Around the middle of what was heard: the SID's sound isn't centred on 0.
    const mean = samples.reduce((a, b) => a + b, 0) / samples.length;
    g.strokeStyle = "#5fd17a";
    g.beginPath();
    samples.forEach((v, i) => {
      const [x, y] = [(i / samples.length) * w, h / 2 - ((v - mean) / 32768) * h * 1.6];
      if (i) g.lineTo(x, y);
      else g.moveTo(x, y);
    });
    g.stroke();
  });
</script>

<section class="sid" aria-label={t.sidState}>
  <canvas bind:this={scope} width="276" height="56" aria-label={t.scope}></canvas>
  <div class="levels" title={t.envelopesTip}>
    {#each voices as v (v)}
      <span><i style:width="{((s?.envelopes[v] ?? 0) / 255) * 100}%" class:muted={(mute >> v) & 1}></i></span>
    {/each}
  </div>
  <dl>
    <dt title={t.rasterTip}>{t.rasterTime}</dt>
    <dd>
      {#if s && s.raster.last}
        {t.rasterValues(s.raster.average, lines(s.raster.average), s.raster.peak, lines(s.raster.peak), ((s.raster.peak / frame) * 100).toFixed(1))}
      {:else}<span class="quiet">{t.notPlaying}</span>{/if}
    </dd>
    {#if (s?.calls ?? 1) > 1}<dt title={t.callsTip}>{t.calls}</dt><dd>{s!.calls}</dd>{/if}
    {#if s?.size[0]}<dt title={t.sizeTip}>{t.memoryUse}</dt><dd>{t.sizeValues(s.size[0], s.size[1])}</dd>{/if}
  </dl>
  <table class="registers" aria-label={t.registers}>
    <tbody>
      {#each voices as v (v)}
        <tr>
          <th>{v + 1}</th>
          {#each NAMES as n, i (n)}<td title={n}>{hex(s?.registers[base(v) + i] ?? 0)}</td>{/each}
        </tr>
        {#if v % 3 === 2}
          <tr>
            <th>{chips > 1 ? `F${Math.floor(v / 3) + 1}` : "F"}</th>
            {#each ["CL", "CH", "RF", "MV"] as n, i (n)}<td title={n}>{hex(s?.registers[Math.floor(v / 3) * 25 + 21 + i] ?? 0)}</td>{/each}
          </tr>
        {/if}
      {/each}
    </tbody>
  </table>
</section>

<style>
  .sid { display: grid; gap: 6px; font-size: 12px; border-top: 1px solid var(--line); padding-top: 8px; }
  canvas { width: 100%; height: 56px; border: 1px solid var(--line); }
  .levels { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; }
  .levels span { height: 6px; background: #ffffff10; }
  .levels i { display: block; height: 100%; background: var(--good); }
  .levels i.muted { background: var(--quiet); }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 2px 8px; margin: 0; }
  dt { color: var(--quiet); }
  dd { margin: 0; }
  .registers { border-collapse: collapse; font-family: var(--mono, monospace); }
  .registers th { color: var(--quiet); font-weight: normal; padding-right: 6px; text-align: left; }
  .registers td { padding: 0 4px; }
</style>

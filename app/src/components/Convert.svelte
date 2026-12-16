<script lang="ts">
  import PaletteSelect from "./PaletteSelect.svelte";
  // A photo, or the picture itself, becomes a picture of the C64: the photo on the left, what the C64
  // shows on the right. Each change of a setting converts it again; a newer one stops the older.
  import { onMount } from "svelte";
  import { api, type ConvertSettings, type Dither } from "../lib/api";
  import { ask } from "../lib/engine";
  import { palette, render, rom, type PictureDesigner, type Shown } from "../lib/picture.svelte";
  import { shared } from "../lib/sprites.svelte";
  import { t } from "../lib/strings";

  let { d }: { d: PictureDesigner } = $props();
  let box: HTMLDialogElement;
  let photo = $state<HTMLCanvasElement>();
  let result = $state<HTMLCanvasElement>();
  // svelte-ignore state_referenced_locally
  let settings = $state<ConvertSettings>({
    target: (
      {
        Hires: "hires",
        Petscii: "petscii",
        Fli: "fli",
        Afli: "afli",
        Ifli: "ifli",
        Multicolor: "multicolor",
        Characters: "characters",
        MulticolorCharacters: "multicolorCharacters",
        Ecm: "ecm",
      } as const
    )[d.mode],
    fit: "fill",
    brightness: 0,
    contrast: 0,
    saturation: 0,
    dither: "bayer4",
    strength: 1,
    background: null,
    lower: d.picture?.lower ?? false,
  });
  let shown = $state.raw<Shown | null>(null);
  let busy = $state(false);
  let problem = $state<string | null>(null);

  onMount(() => {
    box.showModal();
    void api.photo(320, 240).then((buffer) => {
      const view = new DataView(buffer);
      const [w, h] = [view.getUint16(0, true), view.getUint16(2, true)];
      if (!photo) return;
      [photo.width, photo.height] = [w, h];
      photo.getContext("2d")!.putImageData(new ImageData(new Uint8ClampedArray(buffer, 4, w * h * 4), w, h), 0, 0);
    });
  });

  // Converted again a little after the last change: sliders change often.
  $effect(() => {
    const s: ConvertSettings = $state.snapshot(settings);
    const p = palette();
    const timer = setTimeout(async () => {
      busy = true;
      try {
        const text = await api.convert(s, p);
        // null: a newer one is on its way.
        if (text === null) return;
        shown = ask<Shown>({ ask: "readPicture", text });
        problem = null;
      } catch (e) {
        problem = String(e);
      }
      busy = false;
    }, 60);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    if (!result || !shown) return;
    [result.width, result.height] = [320, 200];
    result.getContext("2d")!.putImageData(render(shown, shared.colors, rom.bytes), 0, 0);
  });

  const take = () => d.takePhoto($state.snapshot(settings));
  const percent = (v: number) => `${v > 0 ? "+" : ""}${Math.round(v * 100)} %`;
</script>

<dialog bind:this={box} oncancel={(e) => (e.preventDefault(), void d.stopConverting())} aria-labelledby="convert-title">
  <form onsubmit={(e) => (e.preventDefault(), void take())}>
    <h2 id="convert-title">{t.convertTitle}</h2>
    <div class="pictures">
      <figure><canvas class="photo" bind:this={photo}></canvas><figcaption class="quiet">{t.photo}</figcaption></figure>
      <figure>
        <canvas bind:this={result} class:busy></canvas>
        <figcaption class="quiet" role="status">{busy ? t.converting : t.result}</figcaption>
      </figure>
    </div>
    {#if problem}<p class="bad">{problem}</p>{/if}
    <div class="settings">
      <label>{t.target}
        <select bind:value={settings.target}>
          <option value="multicolor">{t.modeNames.Multicolor}</option>
          <option value="hires">{t.modeNames.Hires}</option>
          <option value="petscii">{t.modeNames.Petscii}</option>
          <option value="fli">{t.modeNames.Fli}</option>
          <option value="afli">{t.modeNames.Afli}</option>
          <option value="ifli">{t.modeNames.Ifli}</option>
          <option value="characters">{t.modeNames.Characters}</option>
          <option value="multicolorCharacters">{t.modeNames.MulticolorCharacters}</option>
          <option value="ecm">{t.modeNames.Ecm}</option>
        </select>
      </label>
      {#if ["characters", "multicolorCharacters", "ecm"].includes(settings.target)}<p class="quiet small">{t.charactersHint}</p>{/if}
      <label>{t.fit}
        <select bind:value={settings.fit}>
          {#each Object.entries(t.fits) as [id, name] (id)}<option value={id}>{name}</option>{/each}
        </select>
      </label>
      {#if settings.target !== "petscii"}
        <label>{t.dither}
          <select bind:value={settings.dither}>
            {#each Object.entries(t.dithers) as [id, name] (id)}<option value={id as Dither}>{name}</option>{/each}
          </select>
        </label>
        <label>{t.strength} <span class="quiet">{Math.round(settings.strength * 100)} %</span>
          <input type="range" min="0" max="1" step="0.05" bind:value={settings.strength} disabled={settings.dither === "none"} />
        </label>
      {:else}
        <label class="check" title={t.lowerTip}><input type="checkbox" bind:checked={settings.lower} />{t.lower}</label>
      {/if}
      {#if settings.target !== "hires" && settings.target !== "afli"}
        <label>{t.background}
          <select value={settings.background ?? -1} onchange={(e) => (settings.background = Number(e.currentTarget.value) < 0 ? null : Number(e.currentTarget.value))}>
            <option value={-1}>{t.automatic}</option>
            {#each t.colorNames as n, i (i)}<option value={i}>{n}</option>{/each}
          </select>
        </label>
      {/if}
      <label>{t.brightness} <span class="quiet">{percent(settings.brightness)}</span>
        <input type="range" min="-1" max="1" step="0.05" bind:value={settings.brightness} />
      </label>
      <label>{t.contrast} <span class="quiet">{percent(settings.contrast)}</span>
        <input type="range" min="-1" max="1" step="0.05" bind:value={settings.contrast} />
      </label>
      <label>{t.saturation} <span class="quiet">{percent(settings.saturation)}</span>
        <input type="range" min="-1" max="1" step="0.05" bind:value={settings.saturation} />
      </label>
      <PaletteSelect />
    </div>
    <p class="quiet">{t.convertHint}</p>
    <div class="buttons">
      <button type="submit" class="primary" disabled={!shown}>{t.takeIt}</button>
      <button type="button" onclick={() => d.stopConverting()}>{t.cancel}</button>
    </div>
  </form>
</dialog>

<style>
  dialog { background: var(--raised); color: inherit; border: 1px solid var(--line); border-radius: 9px; padding: 20px; width: min(760px, 96vw); box-shadow: 0 12px 40px #0009; }
  dialog::backdrop { background: #0a091299; }
  form { display: grid; gap: 14px; }
  .pictures { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  figure { margin: 0; display: grid; gap: 4px; justify-items: center; align-content: start; }
  /* As a PAL screen shows it: its dots are a little narrower than high. */
  canvas { width: 100%; max-width: 352px; aspect-ratio: 3 / 2; background: #000; image-rendering: pixelated; }
  .photo { object-fit: contain; image-rendering: auto; }
  canvas.busy { opacity: 0.7; }
  .settings { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 20px; }
  .settings label { display: grid; gap: 2px; }
  .settings .check { display: flex; align-items: center; gap: 6px; }
  .bad { color: var(--bad); }
  .buttons { display: flex; gap: 8px; justify-content: flex-end; }
</style>

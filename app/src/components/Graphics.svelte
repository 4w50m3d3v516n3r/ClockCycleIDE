<script lang="ts">
  import { scrolls } from "../lib/scrolls";
  // What the C64 shows at the stop: VICE's picture, the eight sprites and the characters, from its memory.
  import { save } from "@tauri-apps/plugin-dialog";
  import { api, type Graphics, type Screen } from "../lib/api";
  import { debug } from "../lib/debug.svelte";
  import { dialogs } from "../lib/dialog.svelte";
  import { hex } from "../lib/format";
  import { palette } from "../lib/picture.svelte";
  import { shared } from "../lib/sprites.svelte";
  import { t } from "../lib/strings";

  let screen = $state.raw<Screen | null>(null);
  let g = $state.raw<Graphics | null>(null);
  let problem = $state<string | null>(null);
  let picture = $state<HTMLCanvasElement>();
  let sprites = $state<HTMLCanvasElement[]>([]);
  let characters = $state<HTMLCanvasElement>();
  const colours = $derived(shared.colors);
  void shared.loadPalettes();
  const rgb = (c: number) => {
    const h = colours[c & 15]!;
    return [parseInt(h.slice(1, 3), 16), parseInt(h.slice(3, 5), 16), parseInt(h.slice(5, 7), 16)];
  };

  $effect(() => {
    void debug.round;
    if (!debug.isStopped) return;
    let late = false;
    const pictureToo = debug.abilities.screen;
    Promise.all([api.debug.graphics(), pictureToo ? api.debug.screen() : Promise.resolve(null)]).then(
      ([x, s]) => !late && ([g, screen, problem] = [x, s, null]),
      (e) => !late && (problem = String(e)),
    );
    return () => (late = true);
  });

  // VICE's picture, dot for dot.
  $effect(() => {
    if (!picture || !screen) return;
    const s = screen;
    [picture.width, picture.height] = [s.width, s.height];
    const image = new ImageData(s.width, s.height);
    s.dots.forEach((c, i) => {
      const [r, gr, b] = rgb(c);
      image.data.set([r!, gr!, b!, 255], i * 4);
    });
    picture.getContext("2d")!.putImageData(image, 0, 0);
  });

  // The sprites: 24 × 21 dots, or 12 × 21 wide ones in multicolour.
  $effect(() => {
    if (!g) return;
    const x = g;
    x.sprites.forEach((s, n) => {
      const canvas = sprites[n];
      if (!canvas) return;
      const c = canvas.getContext("2d")!;
      c.clearRect(0, 0, 24, 21);
      for (let row = 0; row < 21; row++) {
        for (let col = 0; col < 24; col += s.multicolour ? 2 : 1) {
          const byte = s.bytes[row * 3 + (col >> 3)] ?? 0;
          const shift = 7 - (col & 7);
          const bits = s.multicolour ? (byte >> (shift - 1)) & 3 : (byte >> shift) & 1;
          if (!bits) continue;
          const ink = s.multicolour ? [0, x.spriteMulticolours[0], s.colour, x.spriteMulticolours[1]][bits]! : s.colour;
          c.fillStyle = colours[ink]!;
          c.fillRect(col, row, s.multicolour ? 2 : 1, 1);
        }
      }
    });
  });

  // The characters: 16 × 16 of 8 × 8 dots, light on the background.
  $effect(() => {
    if (!characters || !g || g.bitmap) return;
    const c = characters.getContext("2d")!;
    c.fillStyle = colours[g.background[0]]!;
    c.fillRect(0, 0, 128, 128);
    c.fillStyle = colours[g.background[0] === 1 ? 0 : 1]!;
    for (let n = 0; n < 256; n++) {
      for (let row = 0; row < 8; row++) {
        const byte = g.characterBytes[n * 8 + row] ?? 0;
        for (let col = 0; col < 8; col++) if (byte & (0x80 >> col)) c.fillRect((n % 16) * 8 + col, Math.floor(n / 16) * 8 + row, 1, 1);
      }
    }
  });

  async function saveScreen() {
    const file = await save({ defaultPath: "screen.png", filters: [{ name: "PNG", extensions: ["png"] }] });
    if (file) await api.debug.saveScreen(file, palette()).catch((e) => dialogs.tell(t.debugger, e));
  }
</script>

<div class={["scroll all", !debug.isStopped && "old"]} use:scrolls>
  {#if problem}
    <p class="quiet">{problem}</p>
  {:else if !g}
    <p class="quiet">{t.noRegisters}</p>
  {:else}
    <section class="screen" aria-label={t.c64Screen}>
      {#if screen}
        <canvas bind:this={picture} class="picture" aria-label={t.c64Screen}></canvas>
        <button onclick={saveScreen}>{t.saveScreen}</button>
      {:else}
        <p class="quiet">{t.noScreen}</p>
      {/if}
      <p class="quiet">{t.vicMemory(g.mode, hex(g.screen), (g.bitmap ? t.bitmapAt : t.charactersAt)(hex(g.characters)), hex(g.bank))}</p>
    </section>
    <section aria-label={t.spritesShown}>
      <h3>{t.spritesShown}</h3>
      <div class="sprites">
        {#each g.sprites as s, n (n)}
          <figure class={[!s.on && "off"]} title={t.spriteTip(s.pointer, hex(s.address), s.behind)}>
            <canvas bind:this={sprites[n]} width="24" height="21" class="sprite" style:width="{s.wide ? 96 : 48}px" style:height="{s.high ? 84 : 42}px"></canvas>
            <figcaption>{n}: {s.on ? `${s.x}, ${s.y}` : t.spriteOff}<br /><span class="quiet">${hex(s.address)}</span></figcaption>
          </figure>
        {/each}
      </div>
    </section>
    <section aria-label={t.charactersShown}>
      <h3>{t.charactersShown}</h3>
      {#if g.bitmap}
        <p class="quiet">{t.noCharacters}</p>
      {:else}
        <canvas bind:this={characters} width="128" height="128" class="characters" aria-label={t.charactersShown}></canvas>
        <p class="quiet">${hex(g.characters)}{g.rom ? ` ${t.fromRom}` : ""}</p>
      {/if}
      {#if g.note}<p class="quiet">{g.note}</p>{/if}
    </section>
  {/if}
</div>

<style>
  .all { height: 100%; padding: 6px 12px 12px; display: flex; flex-wrap: wrap; gap: 20px; align-items: flex-start; font-size: 12px; }
  .old { opacity: 0.6; }
  section { display: flex; flex-direction: column; gap: 6px; flex: none; }
  h3 { font-size: 12px; margin: 0; text-transform: uppercase; letter-spacing: 0.04em; color: var(--quiet); }
  canvas { image-rendering: pixelated; }
  .picture { width: 384px; height: auto; background: #000; }
  .screen p { max-width: 384px; }
  .screen button { align-self: flex-start; }
  .sprites { display: grid; grid-template-columns: repeat(4, auto); gap: 8px 12px; }
  figure { margin: 0; display: flex; flex-direction: column; gap: 2px; }
  .sprite { background: repeating-conic-gradient(#2a2f36 0 25%, #22262c 0 50%) 0 0 / 8px 8px; }
  /* Faded: only the picture. A text that fades becomes hard to read (WCAG contrast). */
  .off .sprite { opacity: 0.45; }
  .off figcaption { color: var(--quiet); }
  figcaption { font-family: var(--mono); font-size: 11px; }
  .characters { width: 256px; height: 256px; }
</style>

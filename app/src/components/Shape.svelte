<script lang="ts">
  // A sprite as the C64 shows it, small.
  import { paint } from "../lib/c64";
  import { shared, type Frame, type Look, type Sheet } from "../lib/sprites.svelte";

  let { sheet, look, frame, size = 2, expand = false }: { sheet: Sheet; look: Look; frame: Frame; size?: number; expand?: boolean } = $props();
  let canvas: HTMLCanvasElement;
  const x = $derived(expand && look.wide ? 2 : 1);
  const y = $derived(expand && look.tall ? 2 : 1);

  $effect(() => {
    const g = canvas.getContext("2d")!;
    const colors = shared.colors;
    // Setting the size also empties it.
    canvas.width = 24 * size * x;
    canvas.height = 21 * size * y;
    g.fillStyle = colors[sheet.background]!;
    g.fillRect(0, 0, canvas.width, canvas.height);
    const inks = look.multicolor ? [0, sheet.multicolor0, look.color, sheet.multicolor1] : [0, look.color];
    paint(g, frame[0], look.multicolor ? 12 : 24, size, look.multicolor ? 2 * x : x, y, (i) => colors[inks[i]!]!);
    if (look.overlay !== null) paint(g, frame[1], 24, size, x, y, () => colors[look.overlay!]!);
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas { display: block; image-rendering: pixelated; }
</style>

<script lang="ts">
  // A plan of the screen: which sprites are there together, and whether the chip can show them.
  import { paint } from "../lib/c64";
  import { shared, type Sheet, type Sprite, type SpriteDesigner } from "../lib/sprites.svelte";
  import { t } from "../lib/strings";

  let { d, sheet }: { d: SpriteDesigner; sheet: Sheet } = $props();

  // The screen and the border around it, as much as a TV shows.
  const [LEFT, TOP, WIDTH, HEIGHT] = [32, 40, 384, 280];
  let room = $state({ width: 0, height: 0 });
  let canvas = $state<HTMLCanvasElement>();
  let chosen = $state<number | null>(null);
  /** Where one is while it is being dragged. */
  // From where the mouse was pressed, at the size then: the stage may change its size while the message below it changes.
  let moving = $state.raw<{ i: number; x: number; y: number; from: { x: number; y: number; ax: number; ay: number; size: number } } | null>(null);

  const size = $derived(Math.max(1, Math.min((room.width - 16) / WIDTH, (room.height - 16) / HEIGHT)));
  const look = (name: string): Sprite => sheet.sprites.find((s) => s.name === name)!;
  const actors = $derived(sheet.stage.map((a, i) => (moving?.i === i ? { ...a, x: moving.x, y: moving.y } : a)));
  const picked = $derived(chosen !== null && chosen < actors.length ? chosen : null);

  $effect(() => {
    if (!canvas) return;
    const g = canvas.getContext("2d")!;
    const colors = shared.colors;
    const scale = devicePixelRatio * size;
    canvas.width = WIDTH * scale;
    canvas.height = HEIGHT * scale;
    g.scale(scale, scale);
    g.fillStyle = "#3b3850";
    g.fillRect(0, 0, WIDTH, HEIGHT);
    g.fillStyle = colors[sheet.background]!;
    g.fillRect(LEFT, TOP, 320, 200);
    g.translate(LEFT, TOP);
    // The first one is in front, as sprite 0 is.
    for (const a of [...actors].reverse()) {
      const s = look(a.sprite);
      const [wide, tall] = [s.wide ? 2 : 1, s.tall ? 2 : 1];
      const own = s.multicolor ? [0, sheet.multicolor0, s.color, sheet.multicolor1] : [0, s.color];
      g.save();
      g.translate(a.x, a.y);
      paint(g, s.frames[0]![0], s.multicolor ? 12 : 24, 1, (s.multicolor ? 2 : 1) * wide, tall, (i) => colors[own[i]!]!);
      if (s.overlay !== null) paint(g, s.frames[0]![1], 24, 1, wide, tall, () => colors[s.overlay!]!);
      g.restore();
    }
    g.fillStyle = "#f0706f55";
    for (const c of sheet.crowded) g.fillRect(-LEFT, c.first, WIDTH, c.last - c.first + 1);
    if (picked !== null) {
      const a = actors[picked]!;
      const s = look(a.sprite);
      g.strokeStyle = "#fff";
      g.lineWidth = 1 / size;
      g.strokeRect(a.x - 0.5, a.y - 0.5, (s.wide ? 48 : 24) + 1, (s.tall ? 42 : 21) + 1);
    }
  });

  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    const r = canvas!.getBoundingClientRect();
    const [x, y] = [(e.clientX - r.left) / size - LEFT, (e.clientY - r.top) / size - TOP];
    const i = sheet.stage.findIndex((a) => {
      const s = look(a.sprite);
      return x >= a.x && y >= a.y && x < a.x + (s.wide ? 48 : 24) && y < a.y + (s.tall ? 42 : 21);
    });
    chosen = i < 0 ? null : i;
    if (i < 0) return;
    canvas!.setPointerCapture(e.pointerId);
    const a = sheet.stage[i]!;
    moving = { i, x: a.x, y: a.y, from: { x: e.clientX, y: e.clientY, ax: a.x, ay: a.y, size } };
  }
  function move(e: PointerEvent) {
    if (!moving) return;
    const f = moving.from;
    moving = { ...moving, ...inside(f.ax + (e.clientX - f.x) / f.size, f.ay + (e.clientY - f.y) / f.size) };
  }
  function up() {
    if (!moving) return;
    const { i, x, y } = moving;
    moving = null;
    put(i, x, y);
  }

  const inside = (x: number, y: number) => ({ x: Math.round(Math.max(-48, Math.min(343, x))), y: Math.round(Math.max(-50, Math.min(229, y))) });
  function put(i: number, x: number, y: number) {
    d.setStage(sheet.stage.map((a, n) => (n === i ? { ...a, ...inside(x, y) } : a)));
  }
  function add() {
    const n = sheet.stage.length;
    if (d.setStage([...sheet.stage, { sprite: d.now!.name, x: 20 + ((n * 30) % 280), y: 20 + Math.floor(n / 9) * 30 }])) chosen = n;
  }
  function remove(i: number) {
    d.setStage(sheet.stage.filter((_, n) => n !== i));
    chosen = null;
  }

  function key(e: KeyboardEvent) {
    const step: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
    const by = step[e.key];
    if (picked === null || (!by && e.key !== "Delete") || e.ctrlKey || e.altKey) return;
    const a = sheet.stage[picked]!;
    if (by) put(picked, a.x + by[0] * (e.shiftKey ? 8 : 1), a.y + by[1] * (e.shiftKey ? 8 : 1));
    else remove(picked);
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<div class="stage">
  <div class="room" bind:clientWidth={room.width} bind:clientHeight={room.height}>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_no_interactive_element_to_noninteractive_role -->
    <canvas
      bind:this={canvas}
      tabindex="0"
      role="application"
      aria-label={picked === null ? t.stage : t.stageAt(actors[picked]!.sprite, actors[picked]!.x, actors[picked]!.y)}
      style:width="{WIDTH * size}px"
      style:height="{HEIGHT * size}px"
      onpointerdown={down}
      onpointermove={move}
      onpointerup={up}
      onpointercancel={() => (moving = null)}
      onkeydown={key}
    ></canvas>
  </div>
  <div class="row">
    <button onclick={add} disabled={!d.now}>{t.toStage(d.now?.name ?? "")}</button>
    <button onclick={() => remove(picked!)} disabled={picked === null}>{t.fromStage}</button>
    {#if picked !== null}<span class="mono">{t.stageAt(actors[picked]!.sprite, actors[picked]!.x, actors[picked]!.y)}</span>{/if}
    <span class="says" role="status">
      {#if sheet.crowded.length}
        <strong class="bad">{sheet.crowded.map((c) => t.crowded(c.first, c.last, c.sprites)).join(" ")}</strong>
      {:else if sheet.needed > 8}
        <span class="warning">{t.manySprites(sheet.needed)}</span>
      {:else}
        <span class="quiet">{sheet.stage.length ? t.spritesNeeded(sheet.needed) : t.stageHint}</span>
      {/if}
    </span>
  </div>
</div>

<style>
  .stage { display: grid; grid-template-rows: minmax(0, 1fr) auto; min-width: 0; min-height: 0; background: var(--field); }
  .room { display: grid; place-items: center; overflow: hidden; min-width: 0; min-height: 0; }
  canvas { touch-action: none; }
  .row { display: flex; align-items: center; gap: 8px; padding: 6px 10px; border-top: 1px solid var(--line); background: var(--ground); }
  .row button { white-space: nowrap; }
  .mono { font-family: var(--mono); font-size: 12px; white-space: nowrap; }
  .says { margin-left: auto; text-align: right; }
  .bad { color: var(--bad); font-weight: 600; }
  .warning { color: var(--warning); }
</style>

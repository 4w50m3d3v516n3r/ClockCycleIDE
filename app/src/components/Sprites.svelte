<script lang="ts">
  import PaletteSelect from "./PaletteSelect.svelte";
  import { onMount } from "svelte";
  import { spriteKeys, spriteTools } from "../lib/commands";
  import { decimal } from "../lib/format";
  import { paint, PICTURES } from "../lib/c64";
  import { bytes, byteOf, inside, split } from "../lib/dots";
  import { keyText, plain, strokeOf } from "../lib/menu";
  import { shared, type Point, type SpriteDesigner } from "../lib/sprites.svelte";
  import { t } from "../lib/strings";
  import Icon from "./Icon.svelte";
  import Shape from "./Shape.svelte";
  import Stage from "./Stage.svelte";

  let { d }: { d: SpriteDesigner } = $props();
  let root: HTMLElement;
  let canvas = $state<HTMLCanvasElement>();
  let room = $state({ width: 0, height: 0 });
  /** The dot under the mouse, or that the arrow keys have chosen. */
  let cursor = $state<Point | null>(null);
  let points: Point[] = [];
  let drawing = $state<number | null>(null);
  /** Select: where a new part began, or where the part that moves was taken, from its corner. */
  let anchor: Point | null = null;
  let grab: Point | null = null;

  const wide = $derived(d.multi ? 2 : 1);
  /** The board in the C64's small dots: 24 for each sprite side by side, 21 for each row. */
  const across = $derived(24 * (d.joined ? d.columns : 1));
  const high = $derived(21 * (d.joined ? d.rows : 1));
  const size = $derived(Math.max(3, Math.floor(Math.min((room.width - 24 - (shared.options.bytes ? 150 : 0)) / across, (room.height - 24) / high))));
  const inks = $derived(Array.from({ length: d.multi ? 4 : 2 }, (_, i) => i));

  onMount(() => root.querySelector<HTMLElement>("canvas.main")?.focus());
  // Another tool puts a part that moves down.
  $effect(() => {
    if (shared.tool !== "select") d.drop();
  });

  $effect(() => {
    if (!canvas || !d.now || !d.sheet) return;
    const g = canvas.getContext("2d")!;
    const colors = shared.colors;
    const { now, sheet } = d;
    canvas.width = across * size;
    canvas.height = high * size;
    g.fillStyle = colors[sheet.background]!;
    g.fillRect(0, 0, canvas.width, canvas.height);
    const look = (s: typeof now) => (s.multicolor ? [0, sheet.multicolor0, s.color, sheet.multicolor1] : [0, s.color]);
    const layer = (s: typeof now, dots: string) => paint(g, dots, s.multicolor ? 12 : 24, size, s.multicolor ? 2 : 1, 1, (i) => colors[look(s)[i]!]!);
    if (d.joined) {
      const parts = split(d.dots, d.width, d.columns, d.rows);
      d.group.forEach((i, k) => {
        g.save();
        g.translate((k % d.columns) * 24 * size, Math.floor(k / d.columns) * 21 * size);
        if (i === null) {
          // No sprite there: the list ends.
          g.fillStyle = "#0006";
          g.fillRect(0, 0, 24 * size, 21 * size);
        } else {
          const s = sheet.sprites[i]!;
          if (shared.options.onion && d.frame > 0 && s.frames[d.frame - 1]) {
            g.globalAlpha = 0.3;
            layer(s, s.frames[d.frame - 1]![0]);
            g.globalAlpha = 1;
          }
          layer(s, parts[k]!);
        }
        g.restore();
      });
    } else {
      const frame = now.frames[d.frame]!;
      const below = d.overlay ? frame[0] : d.dots;
      const above = d.overlay ? d.dots : frame[1];
      if (shared.options.onion && d.frame > 0) {
        g.globalAlpha = 0.3;
        layer(now, now.frames[d.frame - 1]![0]);
        g.globalAlpha = 1;
      }
      // While the overlay is being drawn, what is below it steps back.
      g.globalAlpha = d.overlay ? 0.55 : 1;
      layer(now, below);
      g.globalAlpha = 1;
      if (now.overlay !== null) paint(g, above, 24, size, 1, 1, () => colors[now.overlay!]!);
    }
    const lines = (style: string, xs: number[], ys: number[]) => {
      g.strokeStyle = style;
      g.beginPath();
      for (const x of xs) g.moveTo(x * size + 0.5, 0), g.lineTo(x * size + 0.5, high * size);
      for (const y of ys) g.moveTo(0, y * size + 0.5), g.lineTo(across * size, y * size + 0.5);
      g.stroke();
    };
    const every = (step: number, most: number) => Array.from({ length: Math.ceil(most / step) - 1 }, (_, i) => (i + 1) * step);
    if (shared.options.grid && size >= 6) {
      lines("#8884", every(wide, across), every(1, high));
      // Where a byte begins.
      lines("#aaa9", every(8, across), []);
    }
    // Where one sprite ends and the next begins.
    if (d.joined) lines("#fffc", every(24, across), every(21, high));
    // The mirror's axes.
    g.setLineDash([4, 3]);
    lines("#ff6a", shared.options.across ? [across / 2] : [], shared.options.down ? [high / 2] : []);
    if (d.selection) {
      const [x0, y0, x1, y1] = inside(d.selection, d.boardWidth, d.boardHeight);
      const r = [x0 * size * wide + 0.5, y0 * size + 0.5, (x1 - x0 + 1) * size * wide - 1, (y1 - y0 + 1) * size - 1] as const;
      g.strokeStyle = "#000";
      g.setLineDash([]);
      g.strokeRect(...r);
      g.strokeStyle = "#fff";
      g.setLineDash([4, 4]);
      g.strokeRect(...r);
    }
    g.setLineDash([]);
    if (cursor) {
      g.strokeStyle = "#fff";
      g.strokeRect(cursor[0] * size * wide + 0.5, cursor[1] * size + 0.5, size * wide, size);
    }
  });

  // --- drawing

  const at = (e: PointerEvent): Point => {
    const r = canvas!.getBoundingClientRect();
    return [Math.floor((e.clientX - r.left) / size / wide), Math.floor((e.clientY - r.top) / size)];
  };
  const within = (p: Point, s: [number, number, number, number] | null) => {
    if (!s) return false;
    const [x0, y0, x1, y1] = inside(s, d.boardWidth, d.boardHeight);
    return p[0] >= x0 && p[0] <= x1 && p[1] >= y0 && p[1] <= y1;
  };

  function down(e: PointerEvent) {
    if (drawing !== null || (e.button !== 0 && e.button !== 2) || d.mixed) return;
    canvas!.setPointerCapture(e.pointerId);
    d.playing = false;
    const p = at(e);
    if (shared.tool === "select") {
      if (e.button !== 0) return;
      // In the part: it comes loose and moves. Outside: a new part.
      if (within(p, d.selection)) {
        d.lift();
        grab = [p[0] - d.floating!.x, p[1] - d.floating!.y];
      } else {
        anchor = p;
        d.select([p[0], p[1], p[0], p[1]]);
      }
      return;
    }
    // The right button takes dots away.
    drawing = e.button === 2 ? 0 : d.ink;
    points = [p];
    d.draw(points, drawing);
  }
  function move(e: PointerEvent) {
    cursor = at(e);
    if (grab) d.moveTo(cursor[0] - grab[0], cursor[1] - grab[1]);
    if (anchor) d.selection = inside([anchor[0], anchor[1], cursor[0], cursor[1]], d.boardWidth, d.boardHeight);
    if (drawing === null) return;
    // Quick movements come as several points in one message.
    const all = e.getCoalescedEvents?.().map(at) ?? [];
    points.push(...(all.length ? all : [cursor]));
    d.draw(points, drawing);
  }
  function up() {
    anchor = null;
    // A part that was moved counts where it was let go: one step to undo.
    if (grab) d.drop();
    grab = null;
    if (drawing === null) return;
    drawing = null;
    d.finish();
  }
  function cancel() {
    drawing = null;
    anchor = grab = null;
    d.preview = null;
    d.cancelMove();
  }

  // --- what the status line and the bytes show

  /** Which of the joined sprites the dot is in, from 0, and the dot in it. */
  const where = $derived.by(() => {
    if (!cursor || !d.joined) return { k: 0, x: cursor?.[0] ?? 0, y: cursor?.[1] ?? 0 };
    const [c, r] = [Math.floor(cursor[0] / d.width), Math.floor(cursor[1] / 21)];
    return { k: r * d.columns + c, x: cursor[0] % d.width, y: cursor[1] % 21 };
  });
  /** The frame that the bytes are of: the chosen one, or that of the joined sprite under the mouse. */
  const mine = $derived(d.joined ? (split(d.dots, d.width, d.columns, d.rows)[where.k] ?? "") : d.dots);
  const values = $derived(mine.length === d.width * 21 ? bytes(mine, d.multi) : []);
  const pointed = $derived(cursor ? byteOf(where.x, where.y, d.multi) : null);
  const hex = (v: number) => v.toString(16).toUpperCase().padStart(2, "0");
  const spriteOf = $derived(d.joined ? d.group[where.k] : d.sprite);

  /** Where Space was pressed first, for tools that need two points. */
  let from = $state<Point | null>(null);

  function key(e: KeyboardEvent) {
    const target = e.target as HTMLElement;
    const typing = target.matches("input:not([type=checkbox]), select");
    // On some keyboards signs like > need Shift, on others they don't.
    const stroke = strokeOf(e).replace(/^shift\+([^a-z])$/, "$1");
    const onCanvas = target === canvas;
    const step: Record<string, Point> = { arrowleft: [-1, 0], arrowright: [1, 0], arrowup: [0, -1], arrowdown: [0, 1] };
    let used = true;
    if (onCanvas && step[stroke]) {
      const [x, y] = cursor ?? [0, 0];
      const [dx, dy] = cursor ? step[stroke] : [0, 0];
      cursor = [Math.max(0, Math.min(d.boardWidth - 1, x + dx)), Math.max(0, Math.min(d.boardHeight - 1, y + dy))];
      if (from && shared.tool === "select") d.selection = inside([from[0], from[1], cursor[0], cursor[1]], d.boardWidth, d.boardHeight);
      else if (from) d.draw([from, cursor], d.ink);
    } else if (onCanvas && stroke === " " && cursor && shared.tool === "select") {
      // The first corner, then the second.
      if (from) from = null;
      else (from = cursor), d.select([cursor[0], cursor[1], cursor[0], cursor[1]]);
    } else if (onCanvas && stroke === " " && cursor) {
      const two = !["pencil", "fill"].includes(shared.tool);
      if (two && !from) {
        from = cursor;
        d.draw([from], d.ink);
      } else {
        d.draw(from ? [from, cursor] : [cursor], d.ink);
        from = null;
        d.finish();
      }
    } else if (stroke === "escape" && (from || drawing !== null)) {
      from = null;
      cancel();
    } else if (stroke === "escape" && (d.floating || d.selection)) {
      cancel();
      d.selection = null;
    } else if (stroke === "enter" && d.floating) {
      d.drop();
    } else if (target.matches("button") && (stroke === "enter" || stroke === " ")) {
      used = false;
    } else if (stroke === "delete" && target.closest(".list")) {
      d.removeSprite();
    } else if (stroke === "delete" && target.closest(".frames")) {
      d.removeFrame();
    } else if (!typing) {
      const c = spriteKeys().find((c) => c.keys?.includes(stroke));
      if (c && (c.enabled?.() ?? true)) void c.run();
      else used = /^[1-4]$/.test(stroke);
      if (/^[1-4]$/.test(stroke)) d.chooseInk(Number(stroke) - 1);
    } else used = false;
    if (!used) return;
    e.preventDefault();
    e.stopPropagation();
  }

  // --- the animation

  let pictures = $state(0);
  $effect(() => {
    if (!d.playing) return;
    const start = performance.now();
    let next = 0;
    const show = () => {
      pictures = Math.floor(((performance.now() - start) / 1000) * PICTURES);
      next = requestAnimationFrame(show);
    };
    show();
    return () => cancelAnimationFrame(next);
  });
  const shown = $derived(d.playing ? d.frameAt(pictures) : d.frame);

  function rename(e: Event & { currentTarget: HTMLInputElement }) {
    const field = e.currentTarget;
    if (!d.look({ name: field.value.trim().toUpperCase() })) field.value = d.now!.name;
  }
  const number = (e: Event & { currentTarget: HTMLInputElement }) => Math.max(1, Math.min(255, Math.round(Number(e.currentTarget.value)) || 1));
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="designer" bind:this={root} onkeydown={key}>
  {#if !d.sheet}
    <div class="message">
      <p>{t.badSprites}</p>
      <p><code>{d.problem?.line ? `${d.problem.line}: ` : ""}{d.problem?.message}</code></p>
      <p class="quiet">{t.viewCodeHint}</p>
    </div>
  {:else}
    <div class="bar" role="toolbar" aria-label={t.spriteTools}>
      {#each spriteTools() as c, i (i)}
        {#if c === "-"}<span class="gap"></span>{:else}
          {@const name = plain(c.label)}
          <button
            class="plain"
            title={c.keys?.[0] ? `${name} (${keyText(c.keys[0])})` : name}
            aria-label={name}
            aria-pressed={c.checked?.()}
            disabled={!(c.enabled?.() ?? true)}
            onpointerdown={(e) => e.preventDefault()}
            onclick={() => c.run()}
          ><Icon name={c.icon!} /></button>
        {/if}
      {/each}
    </div>

    <div class="list scroll">
      <div class="items" role="listbox" aria-label={t.sprites}>
        {#each d.sheet.sprites as s, i (i)}
          <button role="option" aria-selected={d.sprite === i} class="plain" onclick={() => d.choose(i)}>
            <Shape sheet={d.sheet} look={s} frame={s.frames[0]!} size={1} /><span>{s.name}</span>
          </button>
        {/each}
      </div>
      <button class="plain add" onclick={() => d.addSprite(false)}>+ {t.newSprite}</button>
    </div>

    {#if d.now}
      {#if d.staging}<Stage {d} sheet={d.sheet} />{:else}
      <div class="middle">
        <div class="paper" bind:clientWidth={room.width} bind:clientHeight={room.height}>
          <div class="board">
            <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_no_interactive_element_to_noninteractive_role -->
            <canvas
              class="main"
              class:moving={shared.tool === "select"}
              bind:this={canvas}
              tabindex="0"
              role="application"
              aria-label={cursor ? t.dotAt(where.x, where.y) : d.now.name}
              onpointerdown={down}
              onpointermove={move}
              onpointerup={up}
              onpointercancel={cancel}
              onpointerleave={() => drawing === null && (cursor = null)}
              oncontextmenu={(e) => e.preventDefault()}
            ></canvas>
            {#if shared.options.bytes}
              <div class="bytes" role="table" aria-label={t.bytesOf(d.sheet.sprites[spriteOf ?? d.sprite]?.name ?? "")} title={t.bytesTip}>
                {#each Array.from({ length: 21 }, (_, r) => r) as r (r)}
                  <div role="row">
                    <span class="offset" role="rowheader">{r * 3}</span>
                    {#each [0, 1, 2] as b (b)}
                      <span role="cell" class:pointed={pointed === r * 3 + b}>{hex(values[r * 3 + b] ?? 0)}</span>
                    {/each}
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        </div>
        <p class="status" aria-live="polite">
          {#if d.mixed}
            <span class="bad">{t.joinedMixed}</span>
          {:else if cursor && cursor[0] < d.boardWidth && cursor[1] < d.boardHeight}
            {@const ink = Number(d.dots[cursor[1] * d.boardWidth + cursor[0]] ?? 0)}
            <span>{t.dotAt(where.x, where.y)}</span>
            {#if d.joined && spriteOf !== null}<span>{d.sheet.sprites[spriteOf!]!.name}</span>{/if}
            <span>{t.inks(d.multi)[ink]}</span>
            {#if pointed !== null}<span>{t.byteAt(pointed, hex(values[pointed] ?? 0), (values[pointed] ?? 0).toString(2).padStart(8, "0"))}</span>{/if}
          {/if}
          {#if d.selection}
            {@const [x0, y0, x1, y1] = inside(d.selection, d.boardWidth, d.boardHeight)}
            <span>{t.selectionSize(x1 - x0 + 1, y1 - y0 + 1)}</span>
          {/if}
        </p>
      </div>
      {/if}

      <div class="look scroll">
        <label>{t.name}<input value={d.now.name} onchange={rename} spellcheck="false" /></label>
        <div class="checks">
          <label><input type="checkbox" checked={d.now.multicolor} onchange={(e) => d.look({ multicolor: e.currentTarget.checked })} />{t.multicolor}</label>
          <label><input type="checkbox" checked={d.now.wide} onchange={(e) => d.look({ wide: e.currentTarget.checked })} />{t.wide}</label>
          <label><input type="checkbox" checked={d.now.tall} onchange={(e) => d.look({ tall: e.currentTarget.checked })} />{t.tall}</label>
          <label title={t.overlayTip}><input type="checkbox" checked={d.now.overlay !== null} onchange={(e) => d.setOverlay(e.currentTarget.checked)} />{t.overlay}</label>
        </div>
        {#if d.now.overlay !== null}
          <div class="layers" role="radiogroup" aria-label={t.layer}>
            <button role="radio" aria-checked={!d.overlay} onclick={() => d.chooseLayer(false)}>{t.spriteLayer}</button>
            <button role="radio" aria-checked={d.overlay} onclick={() => d.chooseLayer(true)}>{t.overlay}</button>
          </div>
        {/if}

        <div class="inks" role="radiogroup" aria-label={t.ink}>
          {#each inks as i (i)}
            <button role="radio" aria-checked={d.ink === i} title="{t.inks(d.multi)[i]} ({i + 1})" aria-label={t.inks(d.multi)[i]} onclick={() => d.chooseInk(i)}>
              <i style:background={shared.colors[d.colorOf(i)]}></i>
            </button>
          {/each}
        </div>
        <p class="quiet ink">{t.inks(d.multi)[d.ink]}</p>
        <div class="colors" aria-label={t.colors} role="group">
          {#each shared.colors as c, i (i)}
            <button style:background={c} class={{ chosen: d.colorOf(d.ink) === i }} title={t.colorNames[i]} aria-label={t.colorNames[i]} aria-pressed={d.colorOf(d.ink) === i} onclick={() => d.setColor(i)}></button>
          {/each}
        </div>
        <PaletteSelect />

        <div class="preview" style:background={shared.colors[d.sheet.background]}>
          <Shape sheet={d.sheet} look={d.now} frame={d.now.frames[shown]!} size={2} expand />
        </div>
        <label title={t.holdTip}>{t.hold}<input type="number" min="1" max="255" value={d.now.hold} onchange={(e) => d.look({ hold: number(e) })} /></label>
        <p class="quiet">{t.perSecond(decimal(PICTURES / d.now.hold))}</p>
        <label title={t.frameHoldTip}>{t.frameHold(d.frame + 1)}<input
            type="number"
            min="1"
            max="255"
            placeholder={String(d.now.hold)}
            value={d.now.holds[d.frame] ?? ""}
            onchange={(e) => d.setFrameHold(e.currentTarget.value.trim() === "" ? null : number(e))}
          /></label>
        <label>{t.play}
          <select value={d.now.play} onchange={(e) => d.look({ play: e.currentTarget.value as "Loop" })}>
            {#each Object.entries(t.plays) as [id, name] (id)}<option value={id}>{name}</option>{/each}
          </select>
        </label>
      </div>

      <div class="frames scroll">
        <div class="items" role="listbox" aria-label={t.frames} aria-orientation="horizontal">
          {#each d.now.frames as f, i (i)}
            {@const own = d.now.holds[i]}
            <button role="option" aria-selected={shown === i} class="plain" title={own ? t.framePictures(own) : undefined} onclick={() => d.choose(d.sprite, i)}>
              <Shape sheet={d.sheet} look={d.now} frame={i === d.frame && d.preview && !d.joined ? (d.overlay ? [f[0], d.preview] : [d.preview, f[1]]) : f} size={2} /><span
                >{i + 1}{#if own}<b> · {own}</b>{/if}</span
              >
            </button>
          {/each}
        </div>
        <button class="plain add" title={t.newFrameTip} onclick={() => d.addFrame(true)}>+ {t.newFrame}</button>
      </div>
    {:else}
      <div class="message"><p class="quiet">{t.noSprites}</p></div>
    {/if}
  {/if}
</div>

<style>
  .designer { position: absolute; inset: 0; background: var(--ground); display: grid; grid-template: auto minmax(0, 1fr) auto / 168px minmax(0, 1fr) 220px; }
  .bar { grid-column: 1 / -1; display: flex; gap: 1px; padding: 2px 8px; border-bottom: 1px solid var(--line); align-items: center; }
  .bar button { padding: 5px 6px; border-radius: 3px; }
  .bar button[aria-pressed="true"] { background: var(--hover); border-color: var(--accent); }
  .gap { width: 1px; height: 18px; background: var(--line); margin: 0 5px; }
  .list { grid-row: 2 / 4; border-right: 1px solid var(--line); padding: 6px; display: flex; flex-direction: column; gap: 2px; }
  .list .items { display: flex; flex-direction: column; gap: 2px; }
  .list button { display: flex; align-items: center; gap: 8px; padding: 4px 6px; text-align: left; flex: none; }
  .list span { overflow: hidden; text-overflow: ellipsis; font-family: var(--mono); font-size: 12px; }
  [role="option"][aria-selected="true"] { background: var(--hover); border-color: var(--accent); }
  .add { color: var(--quiet); }
  .middle { display: grid; grid-template-rows: minmax(0, 1fr) auto; min-width: 0; min-height: 0; }
  .paper { display: grid; place-items: center; min-width: 0; min-height: 0; overflow: hidden; background: var(--field); }
  .board { display: flex; gap: 12px; align-items: flex-start; }
  .main { cursor: crosshair; touch-action: none; }
  .main.moving { cursor: default; }
  .bytes { font-family: var(--mono); font-size: 11px; line-height: 1.35; display: grid; color: var(--quiet); }
  .bytes [role="row"] { display: flex; gap: 6px; }
  .bytes .offset { width: 18px; text-align: right; opacity: 0.7; }
  .bytes [role="cell"] { color: var(--text); }
  .bytes .pointed { background: var(--accent); color: #fff; }
  /* Always as high: else the dots above it move when the mouse comes. */
  .status { margin: 0; height: 24px; padding: 3px 10px; align-items: center; border-top: 1px solid var(--line); display: flex; gap: 18px; font-size: 12px; color: var(--quiet); white-space: nowrap; overflow: hidden; }
  .status .bad { color: var(--bad); }
  .frames b { font-weight: normal; color: var(--quiet); }
  .look { border-left: 1px solid var(--line); padding: 8px 12px; display: flex; flex-direction: column; gap: 8px; }
  .look > label { display: grid; grid-template-columns: 74px 1fr; align-items: center; gap: 6px; }
  .look input:not([type="checkbox"]), .look select { width: 100%; padding: 2px 6px; min-width: 0; }
  .checks { display: grid; grid-template-columns: 1fr 1fr; gap: 2px 8px; }
  .checks label { display: flex; align-items: center; gap: 6px; }
  .layers, .inks { display: flex; gap: 4px; }
  .layers button { flex: 1; padding: 2px; }
  .inks button { flex: 1; padding: 3px; }
  .inks i { display: block; height: 18px; border-radius: 2px; }
  .layers [aria-checked="true"], .inks [aria-checked="true"] { border-color: #fff; box-shadow: 0 0 0 1px #fff; }
  .ink { margin-top: -4px; font-size: 12px; }
  .colors { display: grid; grid-template-columns: repeat(8, 1fr); gap: 3px; }
  .colors button { padding: 0; height: 20px; border-radius: 2px; }
  .colors button:hover { filter: brightness(1.15); }
  .colors .chosen { box-shadow: 0 0 0 2px #fff; }
  .preview { display: grid; place-items: center; height: 96px; border: 1px solid var(--line); border-radius: 4px; flex: none; }
  .frames { grid-column: 2 / 4; border-top: 1px solid var(--line); display: flex; gap: 4px; padding: 6px 8px; align-items: center; }
  .frames .items { display: flex; gap: 4px; align-items: center; }
  .frames [role="option"] { display: grid; justify-items: center; gap: 2px; padding: 4px; flex: none; font-size: 11px; line-height: 1.2; }
  .message { grid-column: 2 / -1; grid-row: 2; align-self: center; justify-self: center; text-align: center; display: grid; gap: 8px; padding: 20px; }
</style>

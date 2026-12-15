<script lang="ts">
  import { onMount } from "svelte";
  import { imageKeys, imageToolbar } from "../lib/commands";
  import { keyText, plain, strokeOf } from "../lib/menu";
  import { options, render, rom, tallOf, wideOf, type PictureDesigner, type Put } from "../lib/picture.svelte";
  import { shared, type Point } from "../lib/sprites.svelte";
  import { t } from "../lib/strings";
  import Convert from "./Convert.svelte";
  import Icon from "./Icon.svelte";

  let { d }: { d: PictureDesigner } = $props();
  let root: HTMLElement;
  let canvas = $state<HTMLCanvasElement>();
  let overview = $state<HTMLCanvasElement>();
  let characters = $state<HTMLCanvasElement>();
  /** The dot under the mouse, or that the arrow keys have chosen. */
  let cursor = $state<Point | null>(null);
  let pressed = $state<{ right: boolean } | null>(null);
  /** Where a rectangle selection began. */
  let selectFrom = $state<Point | null>(null);
  let points: Point[] = [];
  let places: Point[] = [];
  const base = document.createElement("canvas");
  [base.width, base.height] = [320, 200];

  const p = $derived(d.shown);
  const wide = $derived(wideOf(d.mode));
  const tall = $derived(tallOf(d.mode));
  const z = $derived(options.zoom);
  /** The dots as the C64 shows them. */
  const image = $derived(p ? render(p, shared.colors, rom.bytes) : null);

  onMount(() => root.querySelector<HTMLElement>("canvas.main")?.focus());

  $effect(() => {
    if (!canvas || !image || !p) return;
    base.getContext("2d")!.putImageData(image, 0, 0);
    canvas.width = 320 * z;
    canvas.height = 200 * z;
    const g = canvas.getContext("2d")!;
    g.imageSmoothingEnabled = false;
    g.drawImage(base, 0, 0, 320 * z, 200 * z);
    if (options.grid) {
      // Each dot when it is big enough, and each field of 8 x 8.
      if (z * wide >= 4 && !d.petscii) {
        g.strokeStyle = "#8883";
        g.beginPath();
        for (let x = wide; x < 320; x += wide) g.moveTo(x * z + 0.5, 0), g.lineTo(x * z + 0.5, 200 * z);
        for (let y = 1; y < 200; y++) g.moveTo(0, y * z + 0.5), g.lineTo(320 * z, y * z + 0.5);
        g.stroke();
      }
      g.strokeStyle = "#aaa8";
      g.beginPath();
      for (let x = 8; x < 320; x += 8) g.moveTo(x * z + 0.5, 0), g.lineTo(x * z + 0.5, 200 * z);
      for (let y = 8; y < 200; y += 8) g.moveTo(0, y * z + 0.5), g.lineTo(320 * z, y * z + 0.5);
      g.stroke();
    }
    if (options.clashes && p.clashes.length) {
      g.fillStyle = "#ff303040";
      g.strokeStyle = "#ff3030";
      for (const c of p.clashes) {
        const [x, y] = [(c % 40) * 8 * z, Math.floor(c / 40) * 8 * z];
        g.fillRect(x, y, 8 * z, 8 * z);
        g.strokeRect(x + 0.5, y + 0.5, 8 * z - 1, 8 * z - 1);
      }
    }
    if (selectFrom && cursor) {
      const [x0, x1] = [Math.min(selectFrom[0], cursor[0]), Math.max(selectFrom[0], cursor[0]) + 1];
      const [y0, y1] = [Math.min(selectFrom[1], cursor[1]), Math.max(selectFrom[1], cursor[1]) + 1];
      g.setLineDash([4, 3]);
      g.strokeStyle = "#fff";
      g.strokeRect(x0 * wide * z + 0.5, y0 * tall * z + 0.5, (x1 - x0) * wide * z - 1, (y1 - y0) * tall * z - 1);
      g.setLineDash([]);
    } else if (cursor && !d.brush) {
      g.strokeStyle = "#fff";
      g.strokeRect(cursor[0] * wide * z + 0.5, cursor[1] * tall * z + 0.5, wide * z - 1, tall * z - 1);
    }
  });

  $effect(() => {
    if (!overview || !image) return;
    overview.width = 320;
    overview.height = 200;
    overview.getContext("2d")!.putImageData(image, 0, 0);
  });

  // The PETSCII characters to choose from, in the colors of the left button and the background.
  $effect(() => {
    if (!characters || !d.petscii || !p) return;
    const g = characters.getContext("2d")!;
    const [s, half] = [2, p.lower ? 2048 : 0];
    characters.width = 16 * 8 * s;
    characters.height = 16 * 8 * s;
    g.fillStyle = shared.colors[p.background]!;
    g.fillRect(0, 0, characters.width, characters.height);
    g.fillStyle = shared.colors[d.ink]!;
    const r = rom.bytes;
    for (let code = 0; code < 256; code++) {
      const [cx, cy] = [(code % 16) * 8 * s, Math.floor(code / 16) * 8 * s];
      for (let y = 0; y < 8; y++) {
        const row = r ? r[half + (code & 127) * 8 + y]! ^ (code >= 128 ? 255 : 0) : code === 32 ? 0 : 255;
        for (let x = 0; x < 8; x++) if ((row >> (7 - x)) & 1) g.fillRect(cx + x * s, cy + y * s, s, s);
      }
    }
    g.strokeStyle = "#fff";
    g.lineWidth = 2;
    g.strokeRect((d.code % 16) * 8 * s + 1, Math.floor(d.code / 16) * 8 * s + 1, 8 * s - 2, 8 * s - 2);
  });

  function chooseCharacter(e: MouseEvent) {
    const r = characters!.getBoundingClientRect();
    const [x, y] = [Math.floor(((e.clientX - r.left) / r.width) * 16), Math.floor(((e.clientY - r.top) / r.height) * 16)];
    d.code = Math.max(0, Math.min(255, y * 16 + x));
  }

  // --- drawing

  const at = (e: PointerEvent): Point => {
    const r = canvas!.getBoundingClientRect();
    return [Math.floor((e.clientX - r.left) / z / wide), Math.floor((e.clientY - r.top) / z / tall)];
  };
  /** Where the brush's top left corner goes: the mouse is in its middle. */
  const anchor = (c: Point): Point => {
    const b = d.brush;
    return b ? [c[0] - Math.floor(b.width / 2), c[1] - Math.floor(b.dots.length / b.width / 2)] : c;
  };
  const same = (a: Point, b: Point) => a[0] === b[0] && a[1] === b[1];

  function start(c: Point, right: boolean) {
    if (d.brush) {
      pressed = { right };
      places = [anchor(c)];
      d.stamp(places);
    } else if (options.tool === "picker") {
      d.pick(c, right);
    } else if (options.tool === "select") {
      pressed = { right };
      selectFrom = c;
    } else {
      pressed = { right };
      points = [c];
      d.draw(points, right);
    }
  }

  function down(e: PointerEvent) {
    if (pressed || (e.button !== 0 && e.button !== 2)) return;
    canvas!.setPointerCapture(e.pointerId);
    cursor = at(e);
    start(cursor, e.button === 2);
  }
  function move(e: PointerEvent) {
    const c = at(e);
    const moved = !cursor || !same(c, cursor);
    cursor = c;
    if (!pressed) {
      if (d.brush && moved) d.stamp([anchor(c)]);
      return;
    }
    if (d.brush) {
      const a = anchor(c);
      if (!places.some((x) => same(x, a))) {
        places.push(a);
        d.stamp(places);
      }
    } else if (options.tool !== "select") {
      // Quick movements come as several points in one message.
      const all = e.getCoalescedEvents?.().map(at) ?? [];
      points.push(...(all.length ? all : [c]));
      d.draw(points, pressed.right);
    }
  }
  function finish() {
    if (!pressed) return;
    const right = pressed.right;
    pressed = null;
    if (d.brush) d.finishStamp(places);
    else if (options.tool === "select") {
      if (selectFrom && cursor) d.take(selectFrom, cursor);
      selectFrom = null;
    } else d.finish(points, right);
    points = [];
    places = [];
  }
  function cancel() {
    pressed = null;
    selectFrom = null;
    d.cancel();
  }
  function leave() {
    if (pressed) return;
    cursor = null;
    if (d.brush) d.cancel();
  }
  function wheel(e: WheelEvent) {
    if (!e.ctrlKey) return;
    e.preventDefault();
    options.zoom = Math.max(1, Math.min(8, options.zoom + (e.deltaY < 0 ? 1 : -1)));
  }

  function key(e: KeyboardEvent) {
    const target = e.target as HTMLElement;
    const typing = target.matches("input:not([type=checkbox]):not([type=range]), select");
    const stroke = strokeOf(e);
    const onCanvas = target === canvas;
    const step: Record<string, Point> = { arrowleft: [-1, 0], arrowright: [1, 0], arrowup: [0, -1], arrowdown: [0, 1] };
    let used = true;
    if (onCanvas && step[stroke]) {
      const [x, y] = cursor ?? [0, 0];
      const [dx, dy] = cursor ? step[stroke] : [0, 0];
      cursor = [Math.max(0, Math.min(d.width - 1, x + dx)), Math.max(0, Math.min(d.height - 1, y + dy))];
      if (pressed && !d.brush && options.tool !== "select") {
        points.push(cursor);
        d.draw(points, pressed.right);
      } else if (d.brush) d.stamp([anchor(cursor)]);
    } else if (onCanvas && stroke === " " && cursor) {
      // Space: like a click; for tools with two points the first and the second.
      const two = ["line", "rectangle", "box", "ellipse", "disc", "select"].includes(options.tool) && !d.brush;
      if (!pressed) {
        start(cursor, false);
        if (!two) finish();
      } else finish();
    } else if (stroke === "escape" && (pressed || selectFrom)) {
      cancel();
    } else if (stroke === "escape" && d.brush) {
      d.dropBrush();
    } else if (target.matches("button") && (stroke === "enter" || stroke === " ")) {
      used = false;
    } else if (!typing) {
      const c = imageKeys().find((c) => c.keys?.includes(stroke));
      if (c && (c.enabled?.() ?? true)) void c.run();
      else used = false;
    } else used = false;
    if (!used) return;
    e.preventDefault();
    e.stopPropagation();
  }

  const colorName = (i: number) => t.colorNames[i] ?? "";
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="designer" bind:this={root} onkeydown={key}>
  {#if !d.picture || !p}
    <div class="message">
      <p>{t.badPicture}</p>
      <p><code>{d.problem?.line ? `${d.problem.line}: ` : ""}{d.problem?.message}</code></p>
      <p class="quiet">{t.viewCodeHint}</p>
    </div>
  {:else}
    <div class="bar" role="toolbar" aria-label={t.imageTools}>
      {#each imageToolbar() as c, i (i)}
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
      <span class="zoom quiet">{z * 100} %</span>
    </div>

    <div class="paper scroll" onwheel={wheel}>
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_no_interactive_element_to_noninteractive_role -->
      <canvas
        class="main"
        class:brush={!!d.brush}
        bind:this={canvas}
        tabindex="0"
        role="application"
        aria-label={cursor ? t.dotAtCell(cursor[0], cursor[1], Math.floor((cursor[0] * wide) / 8), Math.floor((cursor[1] * tall) / 8)) : t.imageEditor}
        onpointerdown={down}
        onpointermove={move}
        onpointerup={finish}
        onpointercancel={cancel}
        onpointerleave={leave}
        oncontextmenu={(e) => e.preventDefault()}
      ></canvas>
    </div>

    <div class="side scroll">
      <p class="mode" title={t.modes[p.mode]}>
        <strong>{t.modeNames[p.mode]}</strong>
        <span class="quiet">{d.width} x {d.height}</span>
        <button title={t.convertModeTip} onclick={() => d.convertSelf()}>{t.convertMode}</button>
      </p>

      <div class="buttons" title={t.buttonsTip}>
        <span><i style:background={shared.colors[d.ink]}></i>{t.leftButton}: {colorName(d.ink)}</span>
        <span><i style:background={shared.colors[d.paper]}></i>{t.rightButton}: {colorName(d.paper)}</span>
      </div>
      <div class="colors" aria-label={t.colors} role="group">
        {#each shared.colors as c, i (i)}
          <button
            style:background={c}
            class={{ ink: d.ink === i, paper: d.paper === i }}
            title={colorName(i)}
            aria-label={colorName(i)}
            aria-pressed={d.ink === i}
            onclick={() => d.chooseColor(i, false)}
            oncontextmenu={(e) => (e.preventDefault(), d.chooseColor(i, true))}
          ></button>
        {/each}
      </div>

      {#if p.mode !== "Hires"}
        <label>{t.background}
          <select value={p.background} onchange={(e) => d.setColors({ background: Number(e.currentTarget.value) })}>
            {#each t.colorNames as n, i (i)}<option value={i}>{n}</option>{/each}
          </select>
        </label>
      {/if}
      <label>{t.border}
        <select value={p.border} onchange={(e) => d.setColors({ border: Number(e.currentTarget.value) })}>
          {#each t.colorNames as n, i (i)}<option value={i}>{n}</option>{/each}
        </select>
      </label>
      <label>{t.palette}
        <select value={shared.options.palette} onchange={(e) => shared.change({ palette: e.currentTarget.value as "colodore" })}>
          <option value="colodore">Colodore</option>
          <option value="pepto">Pepto</option>
        </select>
      </label>

      {#if d.petscii}
        <label class="check" title={t.lowerTip}><input type="checkbox" checked={p.lower} onchange={(e) => d.setLower(e.currentTarget.checked)} />{t.lower}</label>
        <label>{t.put}
          <select value={options.put} onchange={(e) => (options.put = e.currentTarget.value as Put)}>
            {#each Object.entries(t.puts) as [id, name] (id)}<option value={id}>{name}</option>{/each}
          </select>
        </label>
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions, a11y_no_interactive_element_to_noninteractive_role -->
        <canvas class="characters" bind:this={characters} role="img" aria-label={t.characterOf(d.code)} title={t.characterOf(d.code)} onclick={chooseCharacter}></canvas>
        {#if !rom.bytes}<p class="quiet small">{t.noRom}</p>{/if}
      {/if}

      {#if options.tool === "spray" && !d.petscii}
        <label>{t.sprayRadius}<input type="range" min="2" max="24" value={options.radius} oninput={(e) => (options.radius = Number(e.currentTarget.value))} /></label>
      {/if}

      <div class="state" role="status">
        {#if p.clashes.length}
          <p class="bad">{t.clashes(p.clashes.length)} {t.clashesHint}</p>
          <button onclick={() => d.fix()}>{t.fixNow}</button>
        {:else if !d.petscii}<p class="quiet">{t.noClashes}</p>{/if}
      </div>

      <p class="quiet small">{d.brush ? t.brushHint : t.imageHelp}</p>
      <figure>
        <canvas class="overview" bind:this={overview} style:border-color={shared.colors[p.border]}></canvas>
        <figcaption class="quiet small">{t.realSize}</figcaption>
      </figure>
    </div>
  {/if}
  {#if d.converting}<Convert {d} />{/if}
</div>

<style>
  .designer { position: absolute; inset: 0; background: var(--ground); display: grid; grid-template: auto minmax(0, 1fr) / minmax(0, 1fr) 240px; }
  .bar { grid-column: 1 / -1; display: flex; gap: 1px; padding: 2px 8px; border-bottom: 1px solid var(--line); align-items: center; }
  .bar button { padding: 5px 6px; border-radius: 3px; }
  .bar button[aria-pressed="true"] { background: var(--hover); border-color: var(--accent); }
  .gap { width: 1px; height: 18px; background: var(--line); margin: 0 5px; }
  .zoom { margin-left: auto; font-size: 12px; }
  .paper { min-width: 0; min-height: 0; overflow: auto; background: var(--field); display: grid; place-items: center; padding: 12px; }
  .main { cursor: crosshair; touch-action: none; image-rendering: pixelated; }
  .main.brush { cursor: none; }
  .side { border-left: 1px solid var(--line); padding: 8px 12px; display: flex; flex-direction: column; gap: 8px; }
  .side > label { display: grid; grid-template-columns: 84px 1fr; align-items: center; gap: 6px; }
  .side select, .side input[type="range"] { width: 100%; min-width: 0; }
  .side .check { display: flex; align-items: center; gap: 6px; }
  .mode { display: flex; align-items: center; gap: 8px; }
  .mode button { margin-left: auto; padding: 2px 8px; }
  .buttons { display: grid; gap: 2px; font-size: 12px; }
  .buttons span { display: flex; align-items: center; gap: 6px; }
  .buttons i { display: inline-block; width: 14px; height: 14px; border-radius: 2px; border: 1px solid var(--line); }
  .colors { display: grid; grid-template-columns: repeat(8, 1fr); gap: 3px; }
  .colors button { padding: 0; height: 22px; border-radius: 2px; position: relative; }
  .colors button:hover { filter: brightness(1.15); }
  .colors .ink { box-shadow: 0 0 0 2px #fff; }
  .colors .paper::after { content: ""; position: absolute; inset: 5px; border: 2px dashed #fff; border-radius: 2px; mix-blend-mode: difference; }
  .characters { width: 100%; image-rendering: pixelated; cursor: pointer; border: 1px solid var(--line); }
  .state { display: grid; gap: 6px; }
  .state .bad { color: var(--bad); }
  .small { font-size: 12px; }
  figure { margin: 0; display: grid; gap: 4px; justify-items: start; }
  .overview { width: 200px; border: 6px solid; image-rendering: pixelated; }
  .message { grid-column: 1 / -1; grid-row: 2; align-self: center; justify-self: center; text-align: center; display: grid; gap: 8px; padding: 20px; }
</style>

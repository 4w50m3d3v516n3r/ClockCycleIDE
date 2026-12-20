<script lang="ts">
  import PaletteSelect from "./PaletteSelect.svelte";
  import { onMount } from "svelte";
  import { imageKeys, imageToolbar } from "../lib/commands";
  import { keyText, plain, strokeOf } from "../lib/menu";
  import {
    CLEAR_INK,
    CORNERS,
    hasBug,
    lineBackgrounds,
    mostShapes,
    options,
    PATTERNS,
    render,
    rom,
    tallOf,
    TWO_POINTS,
    wideOf,
    type GradientDither,
    type GradientShape,
    type Pattern,
    type PictureDesigner,
    type PictureTool,
    type Put,
  } from "../lib/picture.svelte";
  import { shared, type Point } from "../lib/sprites.svelte";
  import { t } from "../lib/strings";
  import Convert from "./Convert.svelte";
  import Icon from "./Icon.svelte";

  let { d }: { d: PictureDesigner } = $props();
  let root: HTMLElement;
  let canvas = $state<HTMLCanvasElement>();
  let overview = $state<HTMLCanvasElement>();
  let magnifier = $state<HTMLCanvasElement>();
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
    if (hasBug(d.mode)) {
      // The FLI bug: lines over the 24 dots on the left, where the C64 shows its own colors.
      g.save();
      g.beginPath();
      g.rect(0, z, 24 * z, 199 * z);
      g.clip();
      g.strokeStyle = "#ffffff50";
      g.beginPath();
      for (let k = -200 * z; k < 24 * z; k += 6) g.moveTo(k, z), g.lineTo(k + 200 * z, 201 * z);
      g.stroke();
      g.restore();
    }
    if (options.clashes && p.clashes.length) {
      g.fillStyle = "#ff303040";
      g.strokeStyle = "#ff3030";
      const tallField = p.clashHeight || 8;
      for (const c of p.clashes) {
        // IFLI: the second picture's pieces come after the first's, at the same places.
        const at = c % 8000;
        const [x, y] = [(at % 40) * 8 * z, Math.floor(at / 40) * tallField * z];
        g.fillRect(x, y, 8 * z, tallField * z);
        g.strokeRect(x + 0.5, y + 0.5, 8 * z - 1, tallField * z - 1);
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

  // The magnifier: 40 x 25 small dots around the mouse, 5 times as big.
  $effect(() => {
    if (!magnifier || !options.magnifier || !image) return;
    const [mw, mh, by] = [40, 25, 5];
    magnifier.width = mw * by;
    magnifier.height = mh * by;
    const g = magnifier.getContext("2d")!;
    g.imageSmoothingEnabled = false;
    g.fillStyle = shared.colors[p?.border ?? 0]!;
    g.fillRect(0, 0, magnifier.width, magnifier.height);
    base.getContext("2d")!.putImageData(image, 0, 0);
    const [cx, cy] = cursor ? [cursor[0] * wide + wide / 2, cursor[1] * tall + tall / 2] : [160, 100];
    const [x0, y0] = [Math.round(cx - mw / 2), Math.round(cy - mh / 2)];
    g.drawImage(base, x0, y0, mw, mh, 0, 0, mw * by, mh * by);
    g.strokeStyle = "#fff8";
    g.strokeRect(Math.floor(mw / 2) * by + 0.5, Math.floor(mh / 2) * by + 0.5, by - 1, by - 1);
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
    } else if (CORNERS.includes(options.tool)) {
      // A corner with each click; the last point follows the mouse.
      if (!pressed) {
        pressed = { right };
        points = [c, c];
      } else points.push(c);
      d.draw(points, pressed.right);
    } else {
      pressed = { right };
      points = [c];
      d.draw(points, right);
    }
  }

  function down(e: PointerEvent) {
    if (e.button !== 0 && e.button !== 2) return;
    if (pressed && CORNERS.includes(options.tool) && !d.brush) {
      cursor = at(e);
      if (e.detail >= 2) finishCorners();
      else start(cursor, pressed.right);
      return;
    }
    if (pressed) return;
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
    } else if (CORNERS.includes(options.tool)) {
      points[points.length - 1] = c;
      d.draw(points, pressed.right);
    } else if (options.tool !== "select") {
      // Quick movements come as several points in one message.
      const all = e.getCoalescedEvents?.().map(at) ?? [];
      points.push(...(all.length ? all : [c]));
      d.draw(points, pressed.right);
    }
  }
  /** The polygon is complete: the point under the mouse is its last corner. */
  function finishCorners() {
    if (!pressed) return;
    const right = pressed.right;
    pressed = null;
    // A double click puts the same corner twice.
    const corners = points.filter((q, i) => i === 0 || !same(q, points[i - 1]!));
    d.finish(corners, right);
    points = [];
  }
  function finish() {
    if (!pressed || (CORNERS.includes(options.tool) && !d.brush)) return;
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
      if (pressed && !d.brush && CORNERS.includes(options.tool)) {
        points[points.length - 1] = cursor;
        d.draw(points, pressed.right);
      } else if (pressed && !d.brush && options.tool !== "select") {
        points.push(cursor);
        d.draw(points, pressed.right);
      } else if (d.brush) d.stamp([anchor(cursor)]);
    } else if (onCanvas && stroke === " " && cursor) {
      // Space: like a click; for tools with two points the first and the second, for polygons a corner.
      const two = (TWO_POINTS.includes(options.tool) || options.tool === "curve") && !d.brush;
      if (CORNERS.includes(options.tool) && !d.brush) start(cursor, false);
      else if (!pressed) {
        start(cursor, false);
        if (!two) finish();
      } else finish();
    } else if (onCanvas && stroke === "enter" && pressed && CORNERS.includes(options.tool)) {
      finishCorners();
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

  /** Tools that draw with the pen: its size and its pattern. A fill takes only the pattern. */
  const PEN: PictureTool[] = ["pencil", "line", "curve", "rectangle", "box", "ellipse", "disc", "polygon", "filledPolygon", "fill"];

  /** The field under the mouse: its column and row, and the colours its dots have now. */
  const field = $derived.by(() => {
    if (!cursor || !p || cursor[0] < 0 || cursor[1] < 0 || cursor[0] >= d.width || cursor[1] >= d.height) return null;
    const [column, row] = [Math.floor((cursor[0] * wide) / 8), Math.floor((cursor[1] * tall) / 8)];
    if (d.petscii) return { column, row, colors: [parseInt(p.colors[row * 40 + column] ?? "0", 16)], code: parseInt(p.dots.substr((row * 40 + column) * 2, 2), 16) };
    const seen = new Set<number>();
    for (let y = row * 8; y < row * 8 + 8; y++) for (let x = (column * 8) / wide; x < ((column + 1) * 8) / wide; x++) seen.add(parseInt(p.dots[y * d.width + x] ?? "0", 16));
    return { column, row, colors: [...seen].sort((a, b) => a - b), code: null };
  });
  const clashing = $derived(!!field && !!p && p.clashHeight !== 1 && p.clashes.some((c) => c % 8000 === field.row * 40 + field.column));

  const colorName = (i: number) => (i === CLEAR_INK ? t.clearInk : (t.colorNames[i] ?? ""));
  /** The swatch of a color; the clear one is a checkerboard. */
  const swatch = (i: number) => (i === CLEAR_INK ? "repeating-conic-gradient(#888 0 25%, #ccc 0 50%) 0 0 / 8px 8px" : shared.colors[i]);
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
      <div class="sheet">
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
      {#if d.reference && d.showReference}
        <img class="reference" src={d.reference.url} alt={d.reference.name} style:opacity={options.seeThrough} style:width="{320 * z}px" style:height="{200 * z}px" />
      {/if}
      </div>
    </div>

    <p class="status" aria-live="polite">
      {#if cursor && field}
        <span>{t.dotAt(cursor[0], cursor[1])}</span>
        <span>{t.fieldAt(field.column, field.row)}</span>
        {#if field.code !== null}
          <span>{t.characterOf(field.code)}</span>
          <span><i style:background={swatch(field.colors[0]!)}></i>{colorName(field.colors[0]!)}</span>
        {:else}
          <span title={field.colors.map(colorName).join(", ")}>
            {t.colorsInField(field.colors.length)}
            {#each field.colors as c (c)}<i style:background={swatch(c)}></i>{/each}
          </span>
          {#if clashing}<span class="bad">{t.fieldClashes}</span>{/if}
        {/if}
      {/if}
      {#if d.brush && d.selection}
        {@const [x0, y0, x1, y1] = d.selection}
        <span>{t.selectionSize(x1 - x0 + 1, y1 - y0 + 1)}</span>
      {/if}
    </p>

    <div class="side scroll">
      <p class="mode" title={t.modes[p.mode]}>
        <strong>{t.modeNames[p.mode]}</strong>
        <span class="quiet">{d.width} x {d.height}</span>
        <button title={t.convertModeTip} onclick={() => d.convertSelf()}>{t.convertMode}</button>
      </p>
      {#if hasBug(p.mode)}<p class="quiet small">{t.fliBug}</p>{/if}
      {#if p.mode === "Ifli"}
        <label title={t.drawOnTip}>{t.drawOn}
          <select value={d.frame} onchange={(e) => (d.frame = Number(e.currentTarget.value))}>
            {#each t.ifliFrames as name, i (i)}<option value={i}>{name}</option>{/each}
          </select>
        </label>
      {/if}

      <div class="buttons" title={t.buttonsTip}>
        <span><i style:background={swatch(d.ink)}></i>{t.leftButton}: {colorName(d.ink)}</span>
        <span><i style:background={swatch(d.paper)}></i>{t.rightButton}: {colorName(d.paper)}</span>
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
        {#if d.active > 0}
          <button
            style:background={swatch(CLEAR_INK)}
            class={{ ink: d.ink === CLEAR_INK, paper: d.paper === CLEAR_INK }}
            title={t.clearInkTip}
            aria-label={t.clearInk}
            aria-pressed={d.ink === CLEAR_INK}
            onclick={() => d.chooseColor(CLEAR_INK, false)}
            oncontextmenu={(e) => (e.preventDefault(), d.chooseColor(CLEAR_INK, true))}
          ></button>
        {/if}
      </div>

      {#if p.mode !== "Hires" && p.mode !== "Afli"}
        <label title={lineBackgrounds(p.mode) ? t.allLinesTip : undefined}>{lineBackgrounds(p.mode) ? t.allLines : t.background}
          <select value={p.background} onchange={(e) => d.setColors({ background: Number(e.currentTarget.value) })}>
            {#each t.colorNames as n, i (i)}<option value={i}>{n}</option>{/each}
          </select>
        </label>
      {/if}
      {#each p.shared as c, i (i)}
        <label title={t.sharedTip}>{p.mode === "Ecm" ? t.sharedBackground(i + 1) : t.sharedColor(i + 1)}
          <select value={c} onchange={(e) => d.setShared(i, Number(e.currentTarget.value))}>
            {#each t.colorNames as n, j (j)}<option value={j}>{n}</option>{/each}
          </select>
        </label>
      {/each}
      {#if mostShapes(p.mode)}
        <p class="small" class:bad={p.shapes > mostShapes(p.mode)} title={t.characterCountTip} role="status">{t.characterCount(p.shapes, mostShapes(p.mode))}</p>
      {/if}
      <label>{t.border}
        <select value={p.border} onchange={(e) => d.setColors({ border: Number(e.currentTarget.value) })}>
          {#each t.colorNames as n, i (i)}<option value={i}>{n}</option>{/each}
        </select>
      </label>
      <PaletteSelect />

      {#if !d.petscii && p.mode !== "Ifli"}
        <div class="layers" role="group" aria-label={t.layers}>
          <span class="small">{t.layers}</span>
          {#each d.layers.map((l, i) => ({ ...l, i })).toReversed() as l (l.i)}
            <div class="layer" class:active={l.i === d.active}>
              <input
                type="checkbox"
                checked={!l.hidden}
                disabled={l.i === 0}
                title={t.showLayerTip}
                aria-label={t.showLayerTip}
                onchange={(e) => d.showLayer(l.i, e.currentTarget.checked)}
              />
              <button
                title={l.i === 0 ? t.ownLayerTip : t.layerTip}
                aria-pressed={l.i === d.active}
                onclick={() => d.chooseLayer(l.i)}
                ondblclick={() => void d.renameLayer(l.i)}>{l.i === 0 ? t.ownLayer : l.name}</button
              >
            </div>
          {/each}
        </div>
      {/if}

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

      {#if PEN.includes(options.tool) && !d.petscii && !d.brush}
        <div class="pen" role="group" aria-label={t.penGroup}>
          {#if options.tool !== "fill"}
            <label>{t.penSize}
              <select value={options.pen} onchange={(e) => (options.pen = Number(e.currentTarget.value))}>
                {#each [1, 2, 3, 4, 5] as n (n)}<option value={n}>{plain(t.menu.penSize[n - 1]!)}</option>{/each}
              </select>
            </label>
            <label class="check"><input type="checkbox" checked={options.round} onchange={(e) => (options.round = e.currentTarget.checked)} />{plain(t.menu.roundPen)}</label>
          {/if}
          <label title={t.patternTip}>{t.pattern}
            <select value={options.pattern} onchange={(e) => (options.pattern = e.currentTarget.value as Pattern)}>
              {#each PATTERNS as id (id)}<option value={id}>{plain(t.menu.patterns[id])}</option>{/each}
            </select>
          </label>
        </div>
      {/if}
      {#if d.reference}
        <label title={t.referenceTip}>{t.referenceLabel}
          <input type="range" min="0.1" max="0.9" step="0.05" value={options.seeThrough} oninput={(e) => (options.seeThrough = Number(e.currentTarget.value))} />
        </label>
      {/if}
      {#if options.tool === "spray" && !d.petscii}
        <label>{t.sprayRadius}<input type="range" min="2" max="24" value={options.radius} oninput={(e) => (options.radius = Number(e.currentTarget.value))} /></label>
      {/if}
      {#if options.tool === "gradient" && !d.petscii}
        <label>{t.gradientShape}
          <select value={options.shape} onchange={(e) => (options.shape = e.currentTarget.value as GradientShape)}>
            {#each Object.entries(t.shapes) as [id, name] (id)}<option value={id}>{name}</option>{/each}
          </select>
        </label>
        <label>{t.dither}
          <select value={options.dither} onchange={(e) => (options.dither = e.currentTarget.value as GradientDither)}>
            {#each Object.entries(t.gradientDithers) as [id, name] (id)}<option value={id}>{name}</option>{/each}
          </select>
        </label>
        <p class="quiet small">{t.gradientHint}</p>
      {/if}
      {#if options.tool === "lines" && lineBackgrounds(p.mode)}<p class="quiet small">{t.linesHint}</p>{/if}
      {#if !d.petscii}
        <div class="stencil" role="group" aria-label={t.stencil} title={t.stencilTip}>
          <span class="small">{t.stencil}</span>
          {#each shared.colors as c, i (i)}
            <button style:background={c} class:on={options.stencil.includes(i)} aria-pressed={options.stencil.includes(i)} aria-label={t.keepColor(colorName(i))} title={t.keepColor(colorName(i))} onclick={() => d.toggleStencil(i)}></button>
          {/each}
        </div>
      {/if}

      <div class="state" role="status">
        {#if p.clashes.length}
          <p class="bad">{p.clashHeight === 1 ? t.lineClashes(p.clashes.length) : t.clashes(p.clashes.length)} {t.clashesHint}</p>
          <button onclick={() => d.fix()}>{t.fixNow}</button>
        {:else if !d.petscii}<p class="quiet">{t.noClashes}</p>{/if}
      </div>

      <p class="quiet small">{d.brush ? t.brushHint : t.imageHelp}</p>
      <figure>
        <canvas class="overview" bind:this={overview} style:border-color={shared.colors[p.border]}></canvas>
        <figcaption class="quiet small">{t.realSize}</figcaption>
      </figure>
      {#if options.magnifier}
        <figure>
          <canvas class="magnifier" bind:this={magnifier}></canvas>
          <figcaption class="quiet small">{t.magnifierHint}</figcaption>
        </figure>
      {/if}
    </div>
  {/if}
  {#if d.converting}<Convert {d} />{/if}
</div>

<style>
  .designer { position: absolute; inset: 0; background: var(--ground); display: grid; grid-template: auto minmax(0, 1fr) auto / minmax(0, 1fr) 240px; }
  .sheet { position: relative; }
  .reference { position: absolute; inset: 0; object-fit: contain; pointer-events: none; }
  /* Always as high: else the picture above it moves when the mouse comes. */
  .status { grid-area: 3 / 1; margin: 0; height: 24px; padding: 3px 10px; border-top: 1px solid var(--line); display: flex; gap: 18px; font-size: 12px; color: var(--quiet); white-space: nowrap; overflow: hidden; align-items: center; }
  .status span { display: flex; align-items: center; gap: 4px; }
  .status i { display: inline-block; width: 11px; height: 11px; border-radius: 2px; border: 1px solid var(--line); }
  .status .bad { color: var(--bad); }
  .pen { display: grid; gap: 6px; }
  .pen > label:not(.check) { display: grid; grid-template-columns: 84px 1fr; align-items: center; gap: 6px; }
  .pen .check { display: flex; align-items: center; gap: 6px; }
  .bar { grid-column: 1 / -1; display: flex; gap: 1px; padding: 2px 8px; border-bottom: 1px solid var(--line); align-items: center; }
  .bar button { padding: 5px 6px; border-radius: 3px; }
  .bar button[aria-pressed="true"] { background: var(--hover); border-color: var(--accent); }
  .gap { width: 1px; height: 18px; background: var(--line); margin: 0 5px; }
  .zoom { margin-left: auto; font-size: 12px; }
  .paper { grid-area: 2 / 1; min-width: 0; min-height: 0; overflow: auto; background: var(--field); display: grid; place-items: center; padding: 12px; }
  .main { cursor: crosshair; touch-action: none; image-rendering: pixelated; }
  .main.brush { cursor: none; }
  .side { grid-area: 2 / 2 / 4; border-left: 1px solid var(--line); padding: 8px 12px; display: flex; flex-direction: column; gap: 8px; }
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
  .state .bad, .side .bad { color: var(--bad); }
  .small { font-size: 12px; }
  figure { margin: 0; display: grid; gap: 4px; justify-items: start; }
  .overview { width: 200px; border: 6px solid; image-rendering: pixelated; }
  .magnifier { width: 200px; image-rendering: pixelated; border: 1px solid var(--line); }
  .stencil { display: grid; grid-template-columns: auto repeat(16, 1fr); gap: 2px; align-items: center; }
  .stencil span { margin-right: 4px; }
  .layers { display: flex; flex-direction: column; gap: 1px; }
  .layer { display: flex; align-items: center; gap: 4px; padding: 1px 2px; border-radius: 2px; }
  .layer.active { background: color-mix(in srgb, var(--accent) 30%, transparent); }
  .layer button { flex: 1; text-align: left; background: none; border: none; padding: 2px 4px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .stencil button { padding: 0; height: 12px; border-radius: 2px; opacity: 0.35; }
  .stencil button.on { opacity: 1; box-shadow: 0 0 0 2px #fff; }
  .message { grid-column: 1 / -1; grid-row: 2; align-self: center; justify-self: center; text-align: center; display: grid; gap: 8px; padding: 20px; }
</style>

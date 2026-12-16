<script lang="ts">
  import { onMount } from "svelte";
  import { mapKeys, mapToolbar } from "../lib/commands";
  import { keyText, plain, strokeOf } from "../lib/menu";
  import { shared, type Point } from "../lib/sprites.svelte";
  import { t } from "../lib/strings";
  import { drawCharacter, mapPicture, options, VIEW, type FieldType, type TileDesigner } from "../lib/tiles.svelte";
  import Icon from "./Icon.svelte";

  let { d }: { d: TileDesigner } = $props();
  let root: HTMLElement;

  const w = $derived(d.world);
  const tw = $derived((w?.tileWidth ?? 2) * 8);
  const th = $derived((w?.tileHeight ?? 2) * 8);
  const z = $derived(options.zoom);

  onMount(() => root.querySelector<HTMLElement>(".level")?.focus());

  /** Draws a picture into a canvas, as big as it is times `size`. */
  function picture(canvas: HTMLCanvasElement, p: { source: HTMLCanvasElement | undefined; size: number }) {
    const show = ({ source, size }: typeof p) => {
      if (!source) return;
      [canvas.width, canvas.height] = [source.width * size, source.height * size];
      const g = canvas.getContext("2d")!;
      g.imageSmoothingEnabled = false;
      g.drawImage(source, 0, 0, canvas.width, canvas.height);
    };
    show(p);
    return { update: show };
  }

  // --- characters

  const PALETTE = 3;
  let palette = $state<HTMLCanvasElement>();
  $effect(() => {
    if (!palette || !w) return;
    const g = palette.getContext("2d")!;
    [palette.width, palette.height] = [8 * 8 * PALETTE, Math.ceil(w.characters.length / 8) * 8 * PALETTE];
    w.characters.forEach((c, i) => drawCharacter(g, w, i === d.character && d.dotsPreview ? { ...c, dots: d.dotsPreview } : c, d.own, (i % 8) * 8 * PALETTE, Math.floor(i / 8) * 8 * PALETTE, PALETTE));
    g.strokeStyle = "#fff";
    g.lineWidth = 2;
    g.strokeRect((d.character % 8) * 8 * PALETTE + 1, Math.floor(d.character / 8) * 8 * PALETTE + 1, 8 * PALETTE - 2, 8 * PALETTE - 2);
  });
  function choosePaletteCharacter(e: MouseEvent) {
    const r = palette!.getBoundingClientRect();
    const n = Math.floor((e.clientY - r.top) / (8 * PALETTE)) * 8 + Math.floor((e.clientX - r.left) / (8 * PALETTE));
    if (n < (w?.characters.length ?? 0)) d.chooseCharacter(n);
  }

  const DOT = 20;
  let dots = $state<HTMLCanvasElement>();
  let dotPoints: Point[] = [];
  let drawingDots = $state<number | null>(null);
  $effect(() => {
    if (!dots || !w || !d.now) return;
    const g = dots.getContext("2d")!;
    [dots.width, dots.height] = [8 * DOT, 8 * DOT];
    drawCharacter(g, w, { ...d.now, dots: d.dots }, d.own, 0, 0, DOT);
    if (options.grid) {
      g.strokeStyle = "#8884";
      g.beginPath();
      for (let i = 1; i < 8; i++) {
        if (!d.multi || i % 2 === 0) g.moveTo(i * DOT + 0.5, 0), g.lineTo(i * DOT + 0.5, 8 * DOT);
        g.moveTo(0, i * DOT + 0.5), g.lineTo(8 * DOT, i * DOT + 0.5);
      }
      g.stroke();
    }
  });
  const dotAt = (e: PointerEvent): Point => {
    const r = dots!.getBoundingClientRect();
    return [Math.floor((e.clientX - r.left) / DOT / (d.multi ? 2 : 1)), Math.floor((e.clientY - r.top) / DOT)];
  };
  function dotsDown(e: PointerEvent) {
    if (drawingDots !== null || (e.button !== 0 && e.button !== 2)) return;
    dots!.setPointerCapture(e.pointerId);
    drawingDots = e.button === 2 ? 0 : d.ink;
    dotPoints = [dotAt(e)];
    d.drawDots(dotPoints, drawingDots);
  }
  function dotsMove(e: PointerEvent) {
    if (drawingDots === null) return;
    dotPoints.push(dotAt(e));
    d.drawDots(dotPoints, drawingDots);
  }
  function dotsUp() {
    if (drawingDots === null) return;
    drawingDots = null;
    d.finishDots();
  }

  function renameFlags(e: Event & { currentTarget: HTMLInputElement }) {
    const names = e.currentTarget.value.trim().toUpperCase().split(/[\s,]+/).filter(Boolean);
    if (!d.edit({ op: "flags", names })) e.currentTarget.value = w!.flags.join(" ");
  }

  // --- the tile

  const TILE = $derived(Math.max(2, Math.floor(200 / Math.max(tw, th))));
  let tileCanvas = $state<HTMLCanvasElement>();
  $effect(() => {
    const p = d.pictures[d.tile];
    if (!tileCanvas || !p || !w) return;
    [tileCanvas.width, tileCanvas.height] = [tw * TILE, th * TILE];
    const g = tileCanvas.getContext("2d")!;
    g.imageSmoothingEnabled = false;
    g.drawImage(p, 0, 0, tileCanvas.width, tileCanvas.height);
    g.strokeStyle = "#8886";
    g.beginPath();
    for (let x = 8; x < tw; x += 8) g.moveTo(x * TILE + 0.5, 0), g.lineTo(x * TILE + 0.5, th * TILE);
    for (let y = 8; y < th; y += 8) g.moveTo(0, y * TILE + 0.5), g.lineTo(tw * TILE, y * TILE + 0.5);
    g.stroke();
    const across = w.tileWidth / 2;
    const b = Math.min(d.block, (d.nowTile?.colors.length ?? 1) - 1);
    g.strokeStyle = "#fff";
    g.lineWidth = 2;
    g.strokeRect((b % across) * 16 * TILE + 1, Math.floor(b / across) * 16 * TILE + 1, 16 * TILE - 2, 16 * TILE - 2);
  });
  function tileClick(e: MouseEvent) {
    if (!w) return;
    const r = tileCanvas!.getBoundingClientRect();
    const [x, y] = [Math.floor((e.clientX - r.left) / TILE / 8), Math.floor((e.clientY - r.top) / TILE / 8)];
    if (x < 0 || y < 0 || x >= w.tileWidth || y >= w.tileHeight) return;
    const place = y * w.tileWidth + x;
    if (e.button === 2) d.chooseCharacter(d.nowTile!.characters[place]!);
    else d.placeCharacter(place);
  }
  function renameTile(e: Event & { currentTarget: HTMLInputElement }) {
    if (!d.renameTile(e.currentTarget.value.trim().toUpperCase())) e.currentTarget.value = d.nowTile!.name;
  }

  // --- the map

  let scroller = $state<HTMLElement>();
  let mapCanvas = $state<HTMLCanvasElement>();
  let view = $state({ left: 0, top: 0, width: 0, height: 0 });
  const whole = $derived(w && d.level ? mapPicture(w, d.cells, d.level.width, d.pictures) : null);
  /** The place under the mouse, in tiles. */
  let cursor = $state<Point | null>(null);
  let points: Point[] = [];
  let painting = $state(false);
  let stampFrom = $state<Point | null>(null);
  let dragging = $state<{ thing: number; dx: number; dy: number; x: number; y: number } | null>(null);
  let kind = $state("");
  const chosenKind = $derived(w?.kinds.find((k) => k.name === kind) ?? w?.kinds[0] ?? null);

  $effect(() => {
    if (!mapCanvas || !whole || !w || !d.level) return;
    const [cw, ch] = [Math.max(1, view.width), Math.max(1, view.height)];
    [mapCanvas.width, mapCanvas.height] = [cw, ch];
    const g = mapCanvas.getContext("2d")!;
    g.imageSmoothingEnabled = false;
    g.fillStyle = "#1a1a1a";
    g.fillRect(0, 0, cw, ch);
    g.drawImage(whole, view.left / z, view.top / z, cw / z, ch / z, 0, 0, cw, ch);
    const [sx, sy] = [view.left, view.top];
    if (options.grid) {
      g.strokeStyle = "#ffffff22";
      g.beginPath();
      const [right, bottom] = [d.level.width * tw * z - sx, d.level.height * th * z - sy];
      for (let x = 1; x < d.level.width; x++) g.moveTo(x * tw * z - sx + 0.5, -sy), g.lineTo(x * tw * z - sx + 0.5, bottom);
      for (let y = 1; y < d.level.height; y++) g.moveTo(-sx, y * th * z - sy + 0.5), g.lineTo(right, y * th * z - sy + 0.5);
      g.stroke();
      // Where the screen ends when the map is at its beginning.
      g.strokeStyle = "#ffffff55";
      g.setLineDash([4, 4]);
      g.strokeRect(-sx + 0.5, -sy + 0.5, VIEW.width * z, VIEW.height * z);
      g.setLineDash([]);
    }
    if (options.tool === "objects" || d.level.objects.length) {
      g.font = "11px sans-serif";
      d.level.objects.forEach((o, i) => {
        const [x, y] = dragging?.thing === i ? [dragging.x, dragging.y] : [o.x, o.y];
        g.strokeStyle = d.thing === i ? "#fff" : "#ffd24a";
        g.lineWidth = d.thing === i ? 2 : 1;
        g.strokeRect(x * z - sx + 0.5, y * z - sy + 0.5, 16 * z, 16 * z);
        g.fillStyle = g.strokeStyle;
        g.fillText(o.kind, x * z - sx + 2, y * z - sy - 3);
      });
      g.lineWidth = 1;
    }
    if (cursor && options.tool !== "objects") {
      const [bw, bh] = options.tool === "pencil" ? [d.brush[0]!.length, d.brush.length] : [1, 1];
      g.strokeStyle = "#fff";
      g.strokeRect(cursor[0] * tw * z - sx + 0.5, cursor[1] * th * z - sy + 0.5, bw * tw * z, bh * th * z);
    }
    if (stampFrom && cursor) {
      const [x0, x1] = [Math.min(stampFrom[0], cursor[0]), Math.max(stampFrom[0], cursor[0]) + 1];
      const [y0, y1] = [Math.min(stampFrom[1], cursor[1]), Math.max(stampFrom[1], cursor[1]) + 1];
      g.strokeStyle = "#4af";
      g.setLineDash([5, 3]);
      g.strokeRect(x0 * tw * z - sx + 0.5, y0 * th * z - sy + 0.5, (x1 - x0) * tw * z, (y1 - y0) * th * z);
      g.setLineDash([]);
    }
  });
  function scrolled() {
    view = { ...view, left: scroller!.scrollLeft, top: scroller!.scrollTop };
  }
  const dotOf = (e: PointerEvent): Point => {
    const r = scroller!.getBoundingClientRect();
    return [(e.clientX - r.left + view.left) / z, (e.clientY - r.top + view.top) / z];
  };
  const cellOf = (e: PointerEvent): Point => {
    const [x, y] = dotOf(e);
    return [Math.floor(x / tw), Math.floor(y / th)];
  };
  const thingAt = ([x, y]: Point) => d.level?.objects.findLastIndex((o) => x >= o.x && x < o.x + 16 && y >= o.y && y < o.y + 16) ?? -1;

  function mapDown(e: PointerEvent) {
    if (painting || stampFrom || dragging || (e.button !== 0 && e.button !== 2)) return;
    const cell = cellOf(e);
    if (options.tool === "objects") {
      if (e.button !== 0) return;
      const dot = dotOf(e);
      const i = thingAt(dot);
      if (i >= 0) {
        d.thing = i;
        const o = d.level!.objects[i]!;
        scroller!.setPointerCapture(e.pointerId);
        dragging = { thing: i, dx: dot[0] - o.x, dy: dot[1] - o.y, x: o.x, y: o.y };
      } else if (chosenKind) d.addObject(Math.floor(dot[0]), Math.floor(dot[1]), chosenKind.name);
      return;
    }
    if (e.button === 2) return d.pick(cell);
    scroller!.setPointerCapture(e.pointerId);
    if (e.shiftKey) {
      stampFrom = cell;
      return;
    }
    painting = true;
    points = [cell];
    d.paint(points);
  }
  function mapMove(e: PointerEvent) {
    cursor = cellOf(e);
    if (dragging) {
      const [x, y] = dotOf(e);
      dragging = { ...dragging, x: Math.max(0, Math.round(x - dragging.dx)), y: Math.max(0, Math.round(y - dragging.dy)) };
    } else if (painting) {
      const last = points.at(-1)!;
      if (last[0] === cursor[0] && last[1] === cursor[1]) return;
      points.push(cursor);
      d.paint(points);
    }
  }
  function mapUp() {
    if (dragging) {
      const g = dragging;
      dragging = null;
      const o = d.level?.objects[g.thing];
      if (o && (o.x !== g.x || o.y !== g.y)) d.moveObject(g.thing, g.x, g.y);
    } else if (stampFrom) {
      if (cursor) d.takeStamp(stampFrom, cursor);
      stampFrom = null;
    } else if (painting) {
      painting = false;
      d.finishPaint(points);
    }
  }
  function mapCancel() {
    painting = false;
    stampFrom = null;
    dragging = null;
    d.preview = null;
  }

  // --- the preview: as the C64 shows it

  let previewCanvas = $state<HTMLCanvasElement>();
  /** Where the preview is: not a state, because each picture changes it. What is shown of it is one. */
  let at: Point = [0, 0];
  let shownAt = $state<Point>([0, 0]);
  let told: Point = [0, 0];
  const held = new Set<string>();
  $effect(() => {
    if (!d.previewing || !previewCanvas || !whole) return;
    previewCanvas.focus();
    let next = 0;
    const show = () => {
      const fast = held.has("shift") ? 4 : 2;
      const [dx, dy] = [(held.has("arrowright") ? fast : 0) - (held.has("arrowleft") ? fast : 0), (held.has("arrowdown") ? fast : 0) - (held.has("arrowup") ? fast : 0)];
      const [mx, my] = [Math.max(0, whole.width - VIEW.width), Math.max(0, whole.height - VIEW.height)];
      at = [Math.max(0, Math.min(mx, at[0] + dx)), Math.max(0, Math.min(my, at[1] + dy))];
      // Only written here, never read: else the effect would depend on it.
      if (at[0] !== told[0] || at[1] !== told[1]) shownAt = told = at;
      const g = previewCanvas!.getContext("2d")!;
      [previewCanvas!.width, previewCanvas!.height] = [VIEW.width * 2, VIEW.height * 2];
      g.imageSmoothingEnabled = false;
      g.fillStyle = shared.colors[w!.background]!;
      g.fillRect(0, 0, VIEW.width * 2, VIEW.height * 2);
      g.drawImage(whole, at[0], at[1], VIEW.width, VIEW.height, 0, 0, VIEW.width * 2, VIEW.height * 2);
      next = requestAnimationFrame(show);
    };
    show();
    return () => cancelAnimationFrame(next);
  });
  function previewKey(e: KeyboardEvent, down: boolean) {
    const k = e.key.toLowerCase();
    if (k.startsWith("arrow") || k === "shift") {
      if (down) held.add(k);
      else held.delete(k);
      e.preventDefault();
      e.stopPropagation();
    }
  }

  // --- keys

  function key(e: KeyboardEvent) {
    const target = e.target as HTMLElement;
    const typing = target.matches("input:not([type=checkbox]), select");
    const stroke = strokeOf(e).replace(/^shift\+([^a-z])$/, "$1");
    let used = true;
    if (target.matches("button") && (stroke === "enter" || stroke === " ")) used = false;
    else if (stroke === "escape" && (painting || stampFrom || dragging)) mapCancel();
    else if (stroke === "escape" && d.previewing) d.previewing = false;
    else if (!typing) {
      const c = mapKeys().find((c) => c.keys?.includes(stroke));
      if (c && (c.enabled?.() ?? true)) void c.run();
      else used = /^[1-4]$/.test(stroke);
      if (/^[1-4]$/.test(stroke)) d.chooseInk(Number(stroke) - 1);
    } else used = false;
    if (!used) return;
    e.preventDefault();
    e.stopPropagation();
  }

  // --- objects and their kinds

  function addField(i: number) {
    void (async () => {
      const { dialogs } = await import("../lib/dialog.svelte");
      const name = (await dialogs.prompt(t.nameOfField, "speed"))?.trim().toLowerCase().replace(/[^a-z0-9_]+/g, "_");
      if (!name || !w) return;
      d.setKinds(w.kinds.map((k, j) => (j === i ? { ...k, fields: [...k.fields, { name, type: "U8" as FieldType }] } : k)));
    })();
  }
  function setFieldType(i: number, f: number, type: FieldType) {
    if (w) d.setKinds(w.kinds.map((k, j) => (j === i ? { ...k, fields: k.fields.map((x, n) => (n === f ? { ...x, type } : x)) } : k)));
  }
  function removeField(i: number, f: number) {
    if (w) d.setKinds(w.kinds.map((k, j) => (j === i ? { ...k, fields: k.fields.filter((_, n) => n !== f) } : k)));
  }
  function removeKind(i: number) {
    if (w) d.setKinds(w.kinds.filter((_, j) => j !== i));
  }
  const thing = $derived(d.thing !== null ? (d.level?.objects[d.thing] ?? null) : null);
  const thingKind = $derived(thing ? (w?.kinds.find((k) => k.name === thing.kind) ?? null) : null);
  const number = (e: Event & { currentTarget: HTMLInputElement }, most: number) => Math.max(0, Math.min(most, Math.round(Number(e.currentTarget.value)) || 0));
  function resize(which: "width" | "height", e: Event & { currentTarget: HTMLInputElement }) {
    const n = Math.max(1, Math.round(Number(e.currentTarget.value)) || 1);
    if (!d.setMap({ [which]: n })) e.currentTarget.value = String(d.level![which]);
  }
  function renameMap(e: Event & { currentTarget: HTMLInputElement }) {
    if (!d.setMap({ name: e.currentTarget.value.trim().toUpperCase() })) e.currentTarget.value = d.level!.name;
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="designer" bind:this={root} onkeydown={key}>
  {#if !w}
    <div class="message">
      <p>{t.badWorld}</p>
      <p><code>{d.problem?.line ? `${d.problem.line}: ` : ""}{d.problem?.message}</code></p>
      <p class="quiet">{t.viewCodeHint}</p>
    </div>
  {:else}
    <div class="bar" role="toolbar" aria-label={t.mapTools}>
      {#each mapToolbar() as c, i (i)}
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
          >{#if c.icon}<Icon name={c.icon} />{:else}{name}{/if}</button>
        {/if}
      {/each}
      <span class="zoom quiet">{z * 100} %</span>
    </div>

    <section class="characters scroll" aria-label={t.characters}>
      <h3>{t.characters}</h3>
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions, a11y_no_interactive_element_to_noninteractive_role -->
      <canvas class="palette" bind:this={palette} role="img" aria-label="{t.character} {d.character}" onclick={choosePaletteCharacter}></canvas>
      <button class="plain add" onclick={() => d.addCharacter(false)}>+ {t.character}</button>
      {#if d.now}
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_no_interactive_element_to_noninteractive_role -->
        <canvas
          class="dots"
          bind:this={dots}
          role="application"
          aria-label="{t.character} {d.character}"
          onpointerdown={dotsDown}
          onpointermove={dotsMove}
          onpointerup={dotsUp}
          onpointercancel={() => ((drawingDots = null), (d.dotsPreview = null))}
          oncontextmenu={(e) => e.preventDefault()}
        ></canvas>
        <div class="inks" role="radiogroup" aria-label={t.ink}>
          {#each t.charInks(d.multi) as name, i (i)}
            <button role="radio" aria-checked={d.ink === i} title="{name} ({i + 1})" aria-label={name} onclick={() => d.chooseInk(i)}>
              <i style:background={shared.colors[i === 0 ? w.background : !d.multi ? d.own : [0, w.multicolor0, w.multicolor1, d.own & 7][i]!]}></i>
            </button>
          {/each}
        </div>
        <label class="check"><input type="checkbox" checked={d.now.multicolor} onchange={(e) => d.setMulticolor(e.currentTarget.checked)} />{t.multicolor}</label>
        {#if w.flags.length}
          <div class="flags">
            {#each w.flags as f, i (f)}
              <label class="check"><input type="checkbox" checked={(d.now.flags & (1 << i)) !== 0} onchange={(e) => d.setFlag(i, e.currentTarget.checked)} />{f}</label>
            {/each}
          </div>
        {/if}
        <label title={t.flagsTip}>{t.flags}<input value={w.flags.join(" ")} onchange={renameFlags} spellcheck="false" /></label>
      {/if}
    </section>

    <section class="middle">
      <div class="maps">
        <div class="items" role="tablist" aria-label={t.maps}>
          {#each w.maps as m, i (i)}
            <button role="tab" class="plain" aria-selected={d.map === i} onclick={() => d.chooseMap(i)}>{m.name}</button>
          {/each}
        </div>
        <button class="plain add" onclick={() => d.addMap(false)}>+ {t.oneMap}</button>
      </div>
      {#if d.previewing}
        <div class="preview">
          <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_no_interactive_element_to_noninteractive_role -->
          <canvas bind:this={previewCanvas} tabindex="0" role="img" aria-label={t.previewTip} onkeydown={(e) => previewKey(e, true)} onkeyup={(e) => previewKey(e, false)} onblur={() => held.clear()}></canvas>
          <p class="quiet">{t.previewTip} {shownAt[0]}, {shownAt[1]}</p>
        </div>
      {:else if d.level}
        <!-- The canvas shows what can be seen; the area above it scrolls, and the canvas draws what it shows. -->
        <div class="mapbox" bind:clientWidth={view.width} bind:clientHeight={view.height}>
          <canvas bind:this={mapCanvas}></canvas>
          <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
          <div
            class="level scroll"
            class:objects={options.tool === "objects"}
            bind:this={scroller}
            onscroll={scrolled}
            tabindex="0"
            role="application"
            aria-label={cursor && d.level ? t.cellAt(cursor[0], cursor[1], w.tiles[d.cells[cursor[1] * d.level.width + cursor[0]] ?? 0]?.name ?? "") : d.level.name}
            onpointerdown={mapDown}
            onpointermove={mapMove}
            onpointerup={mapUp}
            onpointercancel={mapCancel}
            onpointerleave={() => !painting && !dragging && (cursor = null)}
            oncontextmenu={(e) => e.preventDefault()}
          >
            <div class="room" style:width="{d.level.width * tw * z}px" style:height="{d.level.height * th * z}px"></div>
          </div>
        </div>
        <p class="help quiet">{options.tool === "objects" ? t.objectsHelp : t.mapHelp}</p>
      {/if}
      <div class="state" role="status">
        {#if w.rules.length}
          <p>{t.cannotShow}</p>
          <ul>{#each w.rules as r, i (i)}<li><button class="plain link" onclick={() => r.tile !== null && d.chooseTile(r.tile)}>{r.text}</button></li>{/each}</ul>
        {:else if w.blocks !== null}<p class="quiet">{t.blocksUsed(w.blocks)}</p>{/if}
      </div>
    </section>

    <section class="right scroll" aria-label={t.tiles}>
      <h3>{t.tiles} <span class="quiet">{w.tileWidth} x {w.tileHeight}</span></h3>
      <div class="tiles" role="listbox" aria-label={t.tiles} aria-multiselectable="true">
        {#each w.tiles as x, i (i)}
          <button role="option" class="plain" aria-selected={d.brush.flat().includes(i)} title={x.name} aria-label={x.name} onclick={(e) => d.chooseTile(i, e.ctrlKey)}>
            <canvas use:picture={{ source: d.pictures[i], size: Math.max(1, Math.floor(32 / Math.max(tw, th))) }}></canvas>
          </button>
        {/each}
      </div>
      <button class="plain add" title={plain(t.menu.newTile)} onclick={() => d.addTile(false)}>+ {t.tile}</button>
      {#if d.nowTile}
        <label>{t.name}<input value={d.nowTile.name} onchange={renameTile} spellcheck="false" /></label>
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions, a11y_no_interactive_element_to_noninteractive_role -->
        <canvas class="tile" bind:this={tileCanvas} role="img" aria-label="{t.tile} {d.nowTile.name}" title={t.tileHelp} onclick={tileClick} oncontextmenu={(e) => (e.preventDefault(), tileClick(e))}></canvas>
        <p class="quiet small" title={t.blockColorTip}>{t.blockColor}</p>
        <div class="colors" role="group" aria-label={t.blockColor}>
          {#each shared.colors as c, i (i)}
            <button style:background={c} class={{ chosen: d.own === i }} title={t.colorNames[i]} aria-label={t.colorNames[i]} aria-pressed={d.own === i} onclick={() => d.setBlockColor(i)}></button>
          {/each}
        </div>
      {/if}

      {#if d.level}
        <h3>{t.oneMap}</h3>
        <label>{t.name}<input value={d.level.name} onchange={renameMap} spellcheck="false" /></label>
        <label>{t.width}<input type="number" min="1" max="255" value={d.level.width} onchange={(e) => resize("width", e)} /></label>
        <label>{t.height}<input type="number" min="1" max="255" value={d.level.height} onchange={(e) => resize("height", e)} /></label>
      {/if}

      <h3>{t.colors}</h3>
      {#each [["background", t.background], ["multicolor0", t.shared1], ["multicolor1", t.shared2]] as const as [which, label] (which)}
        <label>{label}
          <select value={w[which]} onchange={(e) => d.setColors({ [which]: Number(e.currentTarget.value) })}>
            {#each t.colorNames as name, i (i)}<option value={i}>{name}</option>{/each}
          </select>
        </label>
      {/each}

      <h3>{t.kindsOfObjects}</h3>
      {#if !w.kinds.length}<p class="quiet small">{t.noKinds}</p>{/if}
      {#each w.kinds as k, i (k.name)}
        <div class="kind">
          <label class="check"><input type="radio" name="kind" checked={chosenKind?.name === k.name} onchange={() => (kind = k.name)} /><b>{k.name}</b></label>
          <button class="plain small" title={t.removeKind} onclick={() => removeKind(i)}>×</button>
          {#each k.fields as f, n (f.name)}
            <span class="field">{f.name}</span>
            <select value={f.type} onchange={(e) => setFieldType(i, n, e.currentTarget.value as FieldType)} aria-label="{f.name}: {t.fieldType}">
              {#each Object.entries(t.fieldTypes) as [id, name] (id)}<option value={id}>{name}</option>{/each}
            </select>
            <button class="plain small" title={t.removeField} onclick={() => removeField(i, n)}>×</button>
          {/each}
          <button class="plain add small" onclick={() => addField(i)}>+ {t.newField}</button>
        </div>
      {/each}
      <button class="plain add" onclick={() => d.addKind()}>+ {t.kind}</button>
      {#if thing && thingKind}
        <h3>{thing.kind} <span class="quiet">{thing.x}, {thing.y}</span></h3>
        {#each thingKind.fields as f, n (f.name)}
          {#if f.type === "Bool"}
            <label class="check"><input type="checkbox" checked={thing.values[n] !== 0} onchange={(e) => d.setValue(d.thing!, n, e.currentTarget.checked ? 1 : 0)} />{f.name}</label>
          {:else}
            <label>{f.name}<input type="number" min="0" max={f.type === "U8" ? 255 : 65535} value={thing.values[n]} onchange={(e) => d.setValue(d.thing!, n, number(e, f.type === "U8" ? 255 : 65535))} /></label>
          {/if}
        {/each}
        <button onclick={() => d.removeObject()}>{plain(t.menu.removeObject)}</button>
      {/if}
    </section>
  {/if}
</div>

<style>
  .designer { position: absolute; inset: 0; background: var(--ground); display: grid; grid-template: auto minmax(0, 1fr) / 212px minmax(0, 1fr) 236px; }
  .bar { grid-column: 1 / -1; display: flex; gap: 1px; padding: 2px 8px; border-bottom: 1px solid var(--line); align-items: center; }
  .bar button { padding: 5px 6px; border-radius: 3px; }
  .bar button[aria-pressed="true"] { background: var(--hover); border-color: var(--accent); }
  .gap { width: 1px; height: 18px; background: var(--line); margin: 0 5px; }
  .zoom { margin-left: 8px; font-size: 12px; }
  h3 { font-size: 12px; font-weight: 600; margin: 6px 0 2px; }
  .characters { border-right: 1px solid var(--line); padding: 6px 10px; display: flex; flex-direction: column; gap: 6px; }
  .palette { cursor: pointer; align-self: flex-start; }
  .dots { cursor: crosshair; touch-action: none; align-self: flex-start; }
  .middle { display: grid; grid-template-rows: auto minmax(0, 1fr) auto auto; min-width: 0; min-height: 0; }
  .maps { display: flex; gap: 2px; padding: 4px 8px; border-bottom: 1px solid var(--line); overflow-x: auto; }
  .maps .items { display: flex; gap: 2px; }
  .maps button { padding: 2px 10px; font-family: var(--mono); font-size: 12px; flex: none; }
  .maps [aria-selected="true"] { background: var(--hover); border-color: var(--accent); }
  .mapbox { position: relative; min-height: 0; overflow: hidden; background: var(--field); }
  .mapbox canvas { position: absolute; left: 0; top: 0; pointer-events: none; }
  .level { position: absolute; inset: 0; overflow: auto; cursor: crosshair; touch-action: none; }
  .level.objects { cursor: default; }
  .preview { display: grid; place-items: center; align-content: center; gap: 8px; background: var(--field); }
  .help { margin: 0; padding: 2px 8px; font-size: 12px; border-top: 1px solid var(--line); }
  .state { padding: 2px 8px 4px; font-size: 12px; max-height: 96px; overflow: auto; }
  .state p, .state ul { margin: 0; }
  .state ul { padding-left: 16px; }
  .link { text-align: left; padding: 0; color: var(--warning, #e0b050); }
  .right { border-left: 1px solid var(--line); padding: 6px 10px; display: flex; flex-direction: column; gap: 6px; }
  .tiles { display: flex; flex-wrap: wrap; gap: 3px; }
  .tiles button { padding: 2px; line-height: 0; }
  .tiles [aria-selected="true"] { border-color: #fff; box-shadow: 0 0 0 1px #fff; }
  .tile { align-self: flex-start; cursor: pointer; }
  label { display: grid; grid-template-columns: 74px 1fr; align-items: center; gap: 6px; }
  label input:not([type="checkbox"]):not([type="radio"]), label select { width: 100%; padding: 2px 6px; min-width: 0; }
  label.check { display: flex; gap: 6px; }
  .flags { display: grid; grid-template-columns: 1fr 1fr; gap: 2px 8px; }
  .inks { display: flex; gap: 4px; }
  .inks button { flex: 1; padding: 3px; }
  .inks i { display: block; height: 18px; border-radius: 2px; }
  .inks [aria-checked="true"] { border-color: #fff; box-shadow: 0 0 0 1px #fff; }
  .colors { display: grid; grid-template-columns: repeat(8, 1fr); gap: 3px; }
  .colors button { padding: 0; height: 18px; border-radius: 2px; }
  .colors .chosen { box-shadow: 0 0 0 2px #fff; }
  .kind { display: grid; grid-template-columns: 1fr auto auto; gap: 3px 6px; align-items: center; border: 1px solid var(--line); border-radius: 4px; padding: 4px 6px; }
  .kind > label.check, .kind > .add { grid-column: 1 / 3; }
  .field { font-family: var(--mono); font-size: 12px; }
  .kind select { max-width: 110px; }
  .small { font-size: 12px; }
  .add { color: var(--quiet); }
  .right > .add { align-self: flex-start; }
  .message { grid-column: 1 / -1; grid-row: 1 / -1; align-self: center; justify-self: center; text-align: center; display: grid; gap: 8px; padding: 20px; }
</style>

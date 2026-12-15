// The map editor's state: characters, tiles made of them, and maps made of tiles, in one file
// (`*.tiles.ron`). As in the sprite editor, the file's text is the truth: every change goes into it
// as an edit of some lines, and what is shown is read from it.
import { open, save } from "@tauri-apps/plugin-dialog";
import type { editor } from "monaco-editor";
import { api } from "./api";
import { dialogs } from "./dialog.svelte";
import { ask, EngineError } from "./engine";
import { shared, type Change, type Point } from "./sprites.svelte";
import { t } from "./strings";

export interface Character {
  /** Row by row, as digits: 64 of 0 and 1, or 32 of 0 to 3 in multicolor. */
  dots: string;
  multicolor: boolean;
  flags: number;
}
export interface Tile {
  name: string;
  /** Row by row. */
  characters: number[];
  /** One for each block of 2 x 2 characters. */
  colors: number[];
}
export type FieldType = "U8" | "U16" | "Bool";
export interface Kind {
  name: string;
  fields: { name: string; type: FieldType }[];
}
/** `x` and `y` in dots from the map's top left corner. */
export interface Thing {
  kind: string;
  x: number;
  y: number;
  values: number[];
}
export interface Level {
  name: string;
  width: number;
  height: number;
  cells: number[];
  objects: Thing[];
}
export interface World {
  background: number;
  multicolor0: number;
  multicolor1: number;
  flags: string[];
  characters: Character[];
  tileWidth: number;
  tileHeight: number;
  tiles: Tile[];
  kinds: Kind[];
  maps: Level[];
  /** What the C64 can't show as it is. */
  rules: { tile: number | null; block: number | null; text: string }[];
  /** How many of the SDK's tiles the maps take; null while there are rules. */
  blocks: number | null;
}

export type MapTool = "pencil" | "line" | "box" | "fill" | "random" | "objects";
export const MAP_TOOLS: MapTool[] = ["pencil", "line", "box", "fill", "random", "objects"];
/** How a color is written in the file. */
const COLORS = ["Black", "White", "Red", "Cyan", "Purple", "Green", "Blue", "Yellow", "Orange", "Brown", "LightRed", "DarkGray", "Gray", "LightGreen", "LightBlue", "LightGray"];
/** The most the SDK can show: 38 columns and 24 rows. */
export const VIEW = { width: 304, height: 192 };

/** What stays when another file is opened. */
class Options {
  tool = $state<MapTool>("pencil");
  grid = $state(true);
  zoom = $state(2);
  copied = $state.raw<Character | null>(null);
}
export const options = new Options();

/** The color in which a dot of a character is shown: 0 is the background. */
export function inkColor(w: World, c: Character, ink: number, own: number): number {
  if (ink === 0) return w.background;
  if (!c.multicolor) return own;
  return [w.background, w.multicolor0, w.multicolor1, own & 7][ink]!;
}

/** Draws a character at x, y, one dot of the C64 as `size` dots. */
export function drawCharacter(g: CanvasRenderingContext2D, w: World, c: Character, own: number, x: number, y: number, size: number): void {
  const colors = shared.colors;
  const wide = c.multicolor ? 2 : 1;
  const across = 8 / wide;
  g.fillStyle = colors[w.background]!;
  g.fillRect(x, y, 8 * size, 8 * size);
  for (let i = 0; i < c.dots.length; i++) {
    const ink = c.dots.charCodeAt(i) - 48;
    if (!ink) continue;
    g.fillStyle = colors[inkColor(w, c, ink, own)]!;
    g.fillRect(x + (i % across) * wide * size, y + Math.floor(i / across) * size, wide * size, size);
  }
}

/** A tile as a picture with one dot for each of the C64. */
export function tilePicture(w: World, tile: Tile): HTMLCanvasElement {
  const c = document.createElement("canvas");
  [c.width, c.height] = [w.tileWidth * 8, w.tileHeight * 8];
  const g = c.getContext("2d")!;
  tile.characters.forEach((n, i) => {
    const [x, y] = [i % w.tileWidth, Math.floor(i / w.tileWidth)];
    const own = tile.colors[Math.floor(y / 2) * (w.tileWidth / 2) + Math.floor(x / 2)] ?? 15;
    const ch = w.characters[n];
    if (ch) drawCharacter(g, w, ch, own, x * 8, y * 8, 1);
  });
  return c;
}

/** A whole map, one dot for each of the C64. */
export function mapPicture(w: World, cells: number[], width: number, pictures: HTMLCanvasElement[]): HTMLCanvasElement {
  const [tw, th] = [w.tileWidth * 8, w.tileHeight * 8];
  const c = document.createElement("canvas");
  [c.width, c.height] = [width * tw, Math.ceil(cells.length / width) * th];
  const g = c.getContext("2d")!;
  cells.forEach((n, i) => {
    const p = pictures[n];
    if (p) g.drawImage(p, (i % width) * tw, Math.floor(i / width) * th);
  });
  return c;
}

export class TileDesigner {
  readonly model: editor.ITextModel;
  /** null: the text has a mistake. */
  world = $state.raw<World | null>(null);
  problem = $state.raw<EngineError | null>(null);
  #character = $state(0);
  #tile = $state(0);
  #map = $state(0);
  /** The tiles that the map tools draw with, row by row: one, a stamp, or those for chance. */
  #brush = $state.raw<number[][]>([[0]]);
  ink = $state(1);
  /** The block of the tile whose color the colors change. */
  block = $state(0);
  /** The object that is chosen on the map. */
  thing = $state<number | null>(null);
  /** While a tool is used: the map's cells as they would be. */
  preview = $state.raw<number[] | null>(null);
  /** While dots are drawn: those of the character. */
  dotsPreview = $state.raw<string | null>(null);
  previewing = $state(false);
  #seed = 1;

  readonly character = $derived(Math.min(this.#character, Math.max(0, (this.world?.characters.length ?? 1) - 1)));
  readonly tile = $derived(Math.min(this.#tile, Math.max(0, (this.world?.tiles.length ?? 1) - 1)));
  readonly map = $derived(Math.min(this.#map, Math.max(0, (this.world?.maps.length ?? 1) - 1)));
  readonly now = $derived<Character | null>(this.world?.characters[this.character] ?? null);
  readonly nowTile = $derived<Tile | null>(this.world?.tiles[this.tile] ?? null);
  readonly level = $derived<Level | null>(this.world?.maps[this.map] ?? null);
  readonly brush = $derived(this.#brush.map((r) => r.map((n) => Math.min(n, (this.world?.tiles.length ?? 1) - 1))));
  readonly cells = $derived(this.preview ?? this.level?.cells ?? []);
  readonly multi = $derived(!!this.now?.multicolor);
  readonly dots = $derived(this.dotsPreview ?? this.now?.dots ?? "");
  /** The color of the chosen tile's chosen block: characters are shown in it. */
  readonly own = $derived(this.nowTile?.colors[Math.min(this.block, (this.nowTile?.colors.length ?? 1) - 1)] ?? 15);
  /** Pictures of the tiles, made again when the world changes. */
  readonly pictures = $derived.by(() => {
    const w = this.world;
    // Before the window shows anything there is no document to draw in, as in tests.
    return w && typeof document !== "undefined" ? w.tiles.map((x) => tilePicture(w, x)) : [];
  });

  constructor(model: editor.ITextModel) {
    this.model = model;
    this.#read();
    model.onDidChangeContent(() => this.#read());
  }

  #read(): void {
    this.preview = null;
    this.dotsPreview = null;
    try {
      this.world = ask<World>({ ask: "readWorld", text: this.#text });
      this.problem = null;
    } catch (e) {
      this.world = null;
      this.problem = e instanceof EngineError ? e : new EngineError({ text: String(e) });
    }
  }

  get #text(): string {
    return this.model.getValue(1);
  }

  /** Puts a change into the text, as one step to undo. false: it wasn't possible. */
  edit(edit: { op: string } & Record<string, unknown>): boolean {
    let c: Change | null;
    try {
      c = ask<Change | null>({ ask: "editWorld", text: this.#text, edit });
    } catch (e) {
      void dialogs.tell(t.mapEditor, (e as Error).message);
      return false;
    }
    if (c) this.#change(c);
    return true;
  }

  #change(c: Change): void {
    const last = this.model.getLineCount();
    const at = (line: number) => (line < last ? { line: line + 1, column: 1 } : { line: last, column: this.model.getLineMaxColumn(last) });
    const [from, to] = [at(c.first), at(c.end)];
    this.model.pushStackElement();
    this.model.pushEditOperations([], [{ range: { startLineNumber: from.line, startColumn: from.column, endLineNumber: to.line, endColumn: to.column }, text: c.text }], () => null);
    this.model.pushStackElement();
  }

  undo(): void {
    void this.model.undo();
  }
  redo(): void {
    void this.model.redo();
  }

  // --- choosing

  chooseCharacter(n: number): void {
    this.#character = n;
  }
  chooseTile(n: number, more = false): void {
    this.#tile = n;
    this.block = 0;
    // With Ctrl several tiles: the random brush takes one of them for each place.
    const now = this.brush.flat();
    if (more && !now.includes(n)) this.#brush = [[...now, n]];
    else this.#brush = [[n]];
  }
  chooseMap(n: number): void {
    this.#map = n;
    this.thing = null;
  }
  /** A part of the map becomes the brush: a stamp. */
  takeStamp(a: Point, b: Point): void {
    const l = this.level;
    if (!l) return;
    const [x0, x1] = [Math.max(0, Math.min(a[0], b[0])), Math.min(l.width - 1, Math.max(a[0], b[0]))];
    const [y0, y1] = [Math.max(0, Math.min(a[1], b[1])), Math.min(l.height - 1, Math.max(a[1], b[1]))];
    const rows: number[][] = [];
    for (let y = y0; y <= y1; y++) rows.push(l.cells.slice(y * l.width + x0, y * l.width + x1 + 1));
    this.#brush = rows;
    this.#tile = rows[0]![0]!;
    if (options.tool !== "pencil") options.tool = "pencil";
  }
  chooseInk(ink: number): void {
    if (ink < (this.multi ? 4 : 2)) this.ink = ink;
  }

  // --- colors

  setColors(c: Partial<{ background: number; multicolor0: number; multicolor1: number }>): void {
    const w = this.world;
    if (!w) return;
    const all = { background: w.background, multicolor0: w.multicolor0, multicolor1: w.multicolor1, ...c };
    this.edit({ op: "colors", background: COLORS[all.background], multicolor0: COLORS[all.multicolor0], multicolor1: COLORS[all.multicolor1] });
  }

  // --- characters

  #putCharacter(c: Partial<Character>): boolean {
    const n = this.now;
    if (!n) return false;
    const x = { ...n, ...c };
    return this.edit({ op: "character", at: this.character, dots: Array.from(x.dots, Number), multicolor: x.multicolor, flags: x.flags });
  }
  /** Multicolor takes two bits for a dot: the bytes stay, as in the C64. */
  setMulticolor(on: boolean): void {
    const n = this.now;
    if (!n || n.multicolor === on) return;
    const bits = n.multicolor ? n.dots.match(/./g)!.map((d) => Number(d).toString(2).padStart(2, "0")).join("") : n.dots.match(/../g)!.map((p) => String(parseInt(p, 2))).join("");
    this.#putCharacter({ multicolor: on, dots: bits });
    this.ink = Math.min(this.ink, on ? 3 : 1);
  }
  setFlag(bit: number, on: boolean): void {
    const n = this.now;
    if (n) this.#putCharacter({ flags: on ? n.flags | (1 << bit) : n.flags & ~(1 << bit) });
  }
  /** Shows what the pencil does with the dots. */
  drawDots(points: Point[], ink: number): void {
    if (this.now) this.dotsPreview = ask<string>({ ask: "draw", width: this.multi ? 4 : 8, dots: this.dots, tool: "pencil", points, dot: ink });
  }
  finishDots(): void {
    const p = this.dotsPreview;
    this.dotsPreview = null;
    if (p !== null) this.#putCharacter({ dots: p });
  }
  addCharacter(copy: boolean): void {
    const n = this.world?.characters.length ?? 0;
    if (this.edit({ op: "addCharacter", copy: copy ? this.character : null })) this.#character = n;
  }
  removeCharacter(): void {
    this.edit({ op: "removeCharacter", at: this.character });
  }
  copy(): void {
    if (this.now) options.copied = this.now;
  }
  paste(): void {
    const c = options.copied;
    if (c) this.#putCharacter({ dots: c.dots, multicolor: c.multicolor });
  }
  get canPaste(): boolean {
    return !!this.now && !!options.copied;
  }

  // --- tiles

  #putTile(x: Partial<Tile>): boolean {
    const n = this.nowTile;
    if (!n) return false;
    const all = { ...n, ...x };
    return this.edit({ op: "tile", at: this.tile, name: all.name, characters: all.characters, colors: all.colors.map((c) => COLORS[c]) });
  }
  /** The chosen character goes to this place of the tile. */
  placeCharacter(place: number): void {
    const n = this.nowTile;
    if (!n || !this.world) return;
    const w = this.world.tileWidth;
    this.block = Math.floor(Math.floor(place / w) / 2) * (w / 2) + Math.floor((place % w) / 2);
    if (n.characters[place] === this.character) return;
    this.#putTile({ characters: n.characters.with(place, this.character) });
  }
  setBlockColor(color: number): void {
    const n = this.nowTile;
    if (n) this.#putTile({ colors: n.colors.with(Math.min(this.block, n.colors.length - 1), color) });
  }
  renameTile(name: string): boolean {
    return this.#putTile({ name });
  }
  async addTile(copy: boolean): Promise<void> {
    const name = copy ? this.nowTile!.name : await dialogs.prompt(t.nameOfTile, "WALL");
    if (!name) return;
    const n = this.world?.tiles.length ?? 0;
    if (this.edit({ op: "addTile", copy: copy ? this.tile : null, name: ask<string>({ ask: "name", text: name }) })) this.chooseTile(n);
  }
  removeTile(): void {
    this.edit({ op: "removeTile", at: this.tile });
  }
  async tileSize(): Promise<void> {
    const w = this.world;
    if (!w) return;
    const answer = await dialogs.prompt(t.tileSizeAsk, `${w.tileWidth} x ${w.tileHeight}`);
    const m = answer?.match(/^\s*(\d+)\s*[x×*,]\s*(\d+)\s*$/i);
    if (answer && !m) return void dialogs.tell(t.mapEditor, t.tileSizeBad);
    if (m) this.edit({ op: "tileSize", width: Number(m[1]), height: Number(m[2]) });
  }

  // --- maps

  #paintQuestion(points: Point[]) {
    const tool = options.tool;
    return {
      tool: tool === "random" ? "box" : tool,
      points,
      brush: tool === "random" ? [this.brush.flat()] : tool === "pencil" ? this.brush : [[this.brush[0]![0]!]],
      random: tool === "random",
      seed: this.#seed,
    };
  }
  /** Shows what the tool would do. */
  paint(points: Point[]): void {
    const l = this.level;
    if (!l) return;
    this.preview = ask<number[]>({ ask: "paint", width: l.width, cells: l.cells, ...this.#paintQuestion(points) });
  }
  /** And now it counts. */
  finishPaint(points: Point[]): void {
    this.preview = null;
    if (!this.level) return;
    this.edit({ op: "paint", map: this.map, ...this.#paintQuestion(points) });
    this.#seed++;
  }
  /** The tile at this place becomes the brush. */
  pick(p: Point): void {
    const l = this.level;
    if (l && p[0] >= 0 && p[1] >= 0 && p[0] < l.width && p[1] < l.height) this.chooseTile(l.cells[p[1] * l.width + p[0]]!);
  }
  async addMap(copy: boolean): Promise<void> {
    const l = this.level;
    const name = copy ? l!.name : await dialogs.prompt(t.nameOfMap, "LEVEL_2");
    if (!name) return;
    const n = this.world?.maps.length ?? 0;
    const [width, height] = l ? [l.width, l.height] : [20, 12];
    if (this.edit({ op: "addMap", copy: copy ? this.map : null, name: ask<string>({ ask: "name", text: name }), width, height })) this.chooseMap(n);
  }
  removeMap(): void {
    this.edit({ op: "removeMap", map: this.map });
  }
  setMap(change: Partial<Pick<Level, "name" | "width" | "height">>): boolean {
    const l = this.level;
    if (!l) return false;
    return this.edit({ op: "map", map: this.map, name: change.name ?? l.name, width: change.width ?? l.width, height: change.height ?? l.height });
  }

  // --- objects

  setKinds(kinds: Kind[]): boolean {
    return this.edit({ op: "kinds", kinds: kinds.map((k) => ({ name: k.name, fields: k.fields })) });
  }
  setObjects(objects: Thing[]): boolean {
    return this.edit({ op: "objects", map: this.map, objects });
  }
  async addKind(): Promise<void> {
    const name = await dialogs.prompt(t.nameOfKind, "ENEMY");
    if (name && this.world) this.setKinds([...this.world.kinds, { name: ask<string>({ ask: "name", text: name }), fields: [] }]);
  }
  /** At this place, of the first kind. */
  addObject(x: number, y: number, kind: string): void {
    const l = this.level;
    const k = this.world?.kinds.find((k) => k.name === kind);
    if (!l || !k) return;
    if (this.setObjects([...l.objects, { kind, x, y, values: k.fields.map(() => 0) }])) this.thing = l.objects.length;
  }
  moveObject(i: number, x: number, y: number): void {
    const l = this.level;
    if (l?.objects[i]) this.setObjects(l.objects.with(i, { ...l.objects[i], x: Math.max(0, Math.round(x)), y: Math.max(0, Math.round(y)) }));
  }
  setValue(i: number, field: number, value: number): void {
    const o = this.level?.objects[i];
    if (o) this.setObjects(this.level!.objects.with(i, { ...o, values: o.values.with(field, value) }));
  }
  removeObject(): void {
    const l = this.level;
    if (l && this.thing !== null && this.setObjects(l.objects.filter((_, i) => i !== this.thing))) this.thing = null;
  }

  // --- files of other programs

  async importCharacters(): Promise<void> {
    const file = await open({ title: t.importCharacters, filters: [{ name: t.characterFiles, extensions: ["bin", "64c", "chr", "prg", "png"] }] });
    if (file) await this.take(file);
  }
  async take(file: string): Promise<void> {
    try {
      const change = await api.importTiles(this.#text, this.map, file);
      if (change) this.#change(change);
    } catch (e) {
      await dialogs.tell(t.importCharacters, `${file}: ${e}`);
    }
  }
  async export(what: "characters" | "map"): Promise<void> {
    const name = what === "map" ? this.level!.name.toLowerCase() : "characters";
    const file = await save({
      title: what === "map" ? t.exportMap : t.exportCharacters,
      defaultPath: `${name}.bin`,
      filters: [{ name: what === "map" ? t.mapBytes : t.characterBytes, extensions: ["bin"] }],
    });
    if (file) await api.exportTiles(this.#text, what, this.map, file).catch((e) => dialogs.tell(t.mapEditor, e));
  }
}

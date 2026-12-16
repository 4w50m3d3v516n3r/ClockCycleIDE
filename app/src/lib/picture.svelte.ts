// The image editor's state: a picture for the whole screen (`*.picture.ron`). As in the other
// editors the file's text is the truth: every change goes into it as an edit of some lines, and what
// is shown is read from it.
import { open, save } from "@tauri-apps/plugin-dialog";
import type { editor } from "monaco-editor";
import { api, type ConvertSettings, type PaletteName, type PictureFormat } from "./api";
import { dialogs } from "./dialog.svelte";
import { ask, EngineError } from "./engine";
import { shared, type Change, type Point } from "./sprites.svelte";
import { t } from "./strings";

export type PictureMode = "Hires" | "Multicolor" | "Petscii" | "Fli" | "Afli" | "Ifli" | "Characters" | "MulticolorCharacters" | "Ecm";
/** A picture as the engine shows it: dots as hexadecimal digits, two for each PETSCII code. */
export interface Shown {
  mode: PictureMode;
  background: number;
  border: number;
  lower: boolean;
  dots: string;
  colors: string;
  /** FLI: the background of each line, a digit for each. */
  backgrounds: string;
  /** Characters: the colours that all fields share besides the background. */
  shared: number[];
  /** Characters: how many shapes the picture has. */
  shapes: number;
  /** The layers from the bottom up; the first is the picture's own. Empty: it has only that one. */
  layers: { name: string; hidden: boolean }[];
  /** Fields with more colors than the C64 can show there, 40 in a row; FLI and AFLI: pieces of a line. */
  clashes: number[];
  /** How many lines a field of `clashes` has: 8, in FLI and AFLI 1. */
  clashHeight: number;
}
export type PictureTool =
  | "pencil"
  | "line"
  | "curve"
  | "rectangle"
  | "box"
  | "ellipse"
  | "disc"
  | "polygon"
  | "filledPolygon"
  | "fill"
  | "gradient"
  | "spray"
  | "lines"
  | "picker"
  | "select";
export const PICTURE_TOOLS: PictureTool[] = [
  "pencil",
  "line",
  "curve",
  "rectangle",
  "box",
  "ellipse",
  "disc",
  "polygon",
  "filledPolygon",
  "fill",
  "gradient",
  "spray",
  "lines",
  "picker",
  "select",
];
/** Tools whose corners come one click after the other; a double click or Enter ends them. */
export const CORNERS: PictureTool[] = ["polygon", "filledPolygon"];
/** Tools that take only the first and the last point of a stroke. */
export const TWO_POINTS: PictureTool[] = ["line", "rectangle", "box", "ellipse", "disc", "select", "gradient", "lines"];
export type GradientShape = "linear" | "radial" | "contour";
export type GradientDither = "none" | "bayer" | "checker" | "floydSteinberg" | "atkinson";
/** What is drawn on a PETSCII picture. */
export type Put = "both" | "character" | "color";
/** A part of a picture to draw with. null: nothing there. PETSCII: `dots` are codes, `colors` theirs. */
export interface Brush {
  mode: PictureMode;
  width: number;
  dots: (number | null)[];
  colors: number[];
}
const COLORS = ["Black", "White", "Red", "Cyan", "Purple", "Green", "Blue", "Yellow", "Orange", "Brown", "LightRed", "DarkGray", "Gray", "LightGreen", "LightBlue", "LightGray"];

export const size = (mode: PictureMode) => (mode === "Petscii" ? { width: 40, height: 25 } : { width: 320 / wideOf(mode), height: 200 });
/** How many small dots wide a dot is; a PETSCII place is 8. */
export const wideOf = (mode: PictureMode) =>
  mode === "Petscii" ? 8 : mode === "Multicolor" || mode === "Fli" || mode === "Ifli" || mode === "MulticolorCharacters" ? 2 : 1;
/** A background for each line. */
export const lineBackgrounds = (mode: PictureMode) => mode === "Fli" || mode === "Ifli";
/** On a layer: the color that shows the layers below. */
export const CLEAR_INK = 16;
/** Characters: how many shapes the set has room for; 0 for the other modes. */
export const mostShapes = (mode: PictureMode) => (mode === "Ecm" ? 64 : mode === "Characters" || mode === "MulticolorCharacters" ? 256 : 0);
/** FLI and AFLI: the C64 shows the left 24 dots of each line but the first in colors of its own (the FLI bug). */
export const hasBug = (mode: PictureMode) => mode === "Fli" || mode === "Afli" || mode === "Ifli";
export const tallOf = (mode: PictureMode) => (mode === "Petscii" ? 8 : 1);

/** What stays when another file is opened. */
class Options {
  tool = $state<PictureTool>("pencil");
  grid = $state(false);
  clashes = $state(true);
  zoom = $state(3);
  across = $state(false);
  down = $state(false);
  radius = $state(6);
  put = $state<Put>("both");
  copied = $state.raw<Brush | null>(null);
  /** Colors that drawing leaves as they are. */
  stencil = $state<number[]>([]);
  /** What goes out on one side comes in on the other. */
  wrap = $state(false);
  shape = $state<GradientShape>("linear");
  dither = $state<GradientDither>("bayer");
  magnifier = $state(false);
}
export const options = new Options();

export const palette = (): PaletteName => shared.paletteName;

/** The C64's own characters, from VICE: capitals and graphics, then small letters and capitals. */
class Rom {
  bytes = $state.raw<Uint8Array | null>(null);
  #asked = false;
  async load(): Promise<void> {
    if (this.#asked) return;
    this.#asked = true;
    const r = await api.characterRom().catch(() => null);
    if (r) this.bytes = Uint8Array.from(r);
  }
}
export const rom = new Rom();

/** Colors as red, green and blue. */
export function rgb(hex: string): [number, number, number] {
  const n = parseInt(hex.slice(1), 16);
  return [n >> 16, (n >> 8) & 255, n & 255];
}

/** The value of a hexadecimal digit, by its character code. */
const DIGIT = new Uint8Array(128);
"0123456789ABCDEF".split("").forEach((c, i) => ((DIGIT[c.charCodeAt(0)] = i), (DIGIT[c.toLowerCase().charCodeAt(0)] = i)));
const digit = (s: string, i: number) => DIGIT[s.charCodeAt(i) & 127]!;

/** 320 x 200 dots of a picture, as the C64 shows them. */
export function render(
  p: Pick<Shown, "mode" | "background" | "lower" | "dots" | "colors"> & Partial<Pick<Shown, "backgrounds">>,
  colors: string[],
  characters: Uint8Array | null,
): ImageData {
  const img = new ImageData(320, 200);
  const d = img.data;
  const pal = colors.map(rgb);
  const put = (i: number, c: number) => {
    const [r, g, b] = pal[c & 15]!;
    d[i * 4] = r;
    d[i * 4 + 1] = g;
    d[i * 4 + 2] = b;
    d[i * 4 + 3] = 255;
  };
  if (p.mode === "Petscii") {
    const half = p.lower ? 2048 : 0;
    for (let y = 0; y < 200; y++) {
      for (let x = 0; x < 320; x++) {
        const cell = (y >> 3) * 40 + (x >> 3);
        const code = (digit(p.dots, cell * 2) << 4) | digit(p.dots, cell * 2 + 1);
        // Without the C64's characters: a block for each that isn't a space.
        const row = characters ? characters[half + (code & 127) * 8 + (y & 7)]! ^ (code >= 128 ? 255 : 0) : code === 32 ? 0 : 255;
        put(y * 320 + x, (row >> (7 - (x & 7))) & 1 ? digit(p.colors, cell) : p.background);
      }
    }
  } else if (p.mode === "Ifli") {
    // The eye sees both pictures as one: the mean of their light; the second lies a dot further right.
    const light = pal.map((c) => c.map((v) => (v / 255) ** 2.2));
    for (let i = 0; i < 64000; i++) {
      const [x, y] = [i % 320, Math.floor(i / 320)];
      const a = light[digit(p.dots, y * 160 + (x >> 1)) & 15]!;
      const b = light[(x === 0 ? digit(p.backgrounds ?? "", y) : digit(p.dots, 32000 + y * 160 + ((x - 1) >> 1))) & 15]!;
      [0, 1, 2].forEach((k) => (d[i * 4 + k] = Math.round(((a[k]! + b[k]!) / 2) ** (1 / 2.2) * 255)));
      d[i * 4 + 3] = 255;
    }
  } else {
    const wide = wideOf(p.mode);
    const w = 320 / wide;
    for (let i = 0; i < 64000; i++) {
      const [x, y] = [i % 320, Math.floor(i / 320)];
      put(i, digit(p.dots, y * w + Math.floor(x / wide)));
    }
  }
  return img;
}

export class PictureDesigner {
  readonly model: editor.ITextModel;
  /** null: the text has a mistake. */
  picture = $state.raw<Shown | null>(null);
  problem = $state.raw<EngineError | null>(null);
  /** While a tool is used: the picture as it would be. */
  preview = $state.raw<Shown | null>(null);
  /** The color of the left button, and of the right one. */
  ink = $state(1);
  paper = $state(0);
  /** PETSCII: the character to draw with. */
  code = $state(0x51);
  /** The layer that is drawn on, from the bottom. */
  layer = $state(0);
  /** IFLI: the pictures that are drawn on: 0 both, 1 the first, 2 the second. */
  frame = $state(0);
  /** What was taken from the picture: a click puts it there. */
  brush = $state.raw<Brush | null>(null);
  /** The part that was taken last, for Cut: left, top, right, bottom. */
  selection = $state.raw<[number, number, number, number] | null>(null);
  /** The conversion of a photo that is open: its size. */
  converting = $state.raw<{ width: number; height: number } | null>(null);
  #seed = 1;

  readonly shown = $derived(this.preview ?? this.picture);
  readonly mode = $derived<PictureMode>(this.picture?.mode ?? "Multicolor");
  readonly width = $derived(size(this.mode).width);
  readonly height = $derived(size(this.mode).height);
  readonly petscii = $derived(this.mode === "Petscii");
  /** The layers from the bottom up, at least the picture's own. */
  readonly layers = $derived(this.picture?.layers.length ? this.picture.layers : [{ name: "", hidden: false }]);
  readonly active = $derived(Math.min(this.layer, this.layers.length - 1));

  constructor(model: editor.ITextModel) {
    this.model = model;
    this.#read();
    model.onDidChangeContent(() => this.#read());
    void rom.load();
  }

  #read(): void {
    this.preview = null;
    try {
      const p = ask<Shown>({ ask: "readPicture", text: this.#text });
      if (this.picture && p.mode !== this.picture.mode) this.brush = null;
      this.picture = p;
      this.problem = null;
    } catch (e) {
      this.picture = null;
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
      c = ask<Change | null>({ ask: "editPicture", text: this.#text, edit, layer: this.mode === "Ifli" ? this.frame : this.active });
    } catch (e) {
      void dialogs.tell(t.imageEditor, (e as Error).message);
      return false;
    }
    if (c) this.change(c);
    return true;
  }

  change(c: Change): void {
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

  /** What would happen; shown until it counts or is given up. */
  #try(edit: Record<string, unknown>): void {
    if (!this.picture) return;
    try {
      this.preview = ask<Shown>({ ask: "drawPicture", picture: this.picture, edit });
    } catch {
      this.preview = null;
    }
  }

  // --- drawing

  #stroke(points: Point[], right: boolean): { op: string } & Record<string, unknown> {
    const tool = options.tool;
    const mirror = { across: options.across, down: options.down, wrap: options.wrap };
    const color = right ? this.paper : this.ink;
    const stencil = options.stencil;
    if (tool === "spray") return { op: "spray", points, color, radius: options.radius, seed: this.#seed, mirror, stencil };
    if (tool === "gradient") {
      // From the left button's color to the right one's; the right button the other way round.
      const [from, to] = right ? [this.paper, this.ink] : [this.ink, this.paper];
      return { op: "gradient", shape: options.shape, points: [points[0], points.at(-1)], from, to, dither: options.dither, palette: palette(), mirror, stencil };
    }
    if (tool === "lines") return { op: "lineBackgrounds", from: points[0]![1], to: points.at(-1)![1], color: COLORS[color] };
    if (this.petscii) {
      const put = options.put;
      // The right button draws spaces.
      const code = put === "color" ? null : right ? 32 : this.code;
      return { op: "draw", tool, points, code, color: put === "character" ? null : color, mirror };
    }
    return { op: "draw", tool, points, color, mirror, stencil };
  }

  /** Shows what the tool does. The clear color as the background: what is below isn't known here. */
  draw(points: Point[], right: boolean): void {
    const s = this.#stroke(points, right);
    this.#try(s.color === CLEAR_INK ? { ...s, color: this.picture?.background ?? 0 } : s);
  }
  /** And now it counts. */
  finish(points: Point[], right: boolean): void {
    this.preview = null;
    this.edit(this.#stroke(points, right));
    this.#seed++;
  }
  cancel(): void {
    this.preview = null;
  }

  /** The color (and character) at this place becomes that of the button. */
  pick([x, y]: Point, right: boolean): void {
    const p = this.picture;
    if (!p || x < 0 || y < 0 || x >= this.width || y >= this.height) return;
    const i = y * this.width + x;
    if (this.petscii) {
      const color = parseInt(p.colors[i]!, 16);
      if (right) this.paper = color;
      else [this.ink, this.code] = [color, parseInt(p.dots.substr(i * 2, 2), 16)];
    } else if (right) this.paper = parseInt(p.dots[i]!, 16);
    else this.ink = parseInt(p.dots[i]!, 16);
  }

  chooseColor(c: number, right: boolean): void {
    if (right) this.paper = c;
    else this.ink = c;
  }

  // --- layers

  /** A new empty layer over the one that is drawn on; then it is drawn on. */
  addLayer(): void {
    const at = this.active;
    if (this.edit({ op: "addLayer", above: at, name: t.layerName(this.layers.length) })) this.layer = at + 1;
  }
  deleteLayer(): void {
    const at = this.active;
    if (at > 0 && this.edit({ op: "deleteLayer", layer: at })) this.#leave(at - 1);
  }
  mergeDown(): void {
    const at = this.active;
    if (at > 0 && this.edit({ op: "mergeDown", layer: at })) this.#leave(at - 1);
  }
  /** Up or down among the layers over the picture's own. */
  moveLayer(by: number): void {
    const [at, to] = [this.active, this.active + by];
    if (at > 0 && to > 0 && to < this.layers.length && this.edit({ op: "moveLayer", layer: at, to })) this.layer = to;
  }
  showLayer(layer: number, on: boolean): void {
    if (layer > 0) this.edit({ op: "showLayer", layer, on });
  }
  async renameLayer(layer = this.active): Promise<void> {
    if (layer === 0) return;
    const name = await dialogs.prompt(t.renameLayer, this.layers[layer]?.name ?? "");
    if (name?.trim()) this.edit({ op: "renameLayer", layer, name: name.trim() });
  }
  chooseLayer(layer: number): void {
    this.layer = Math.max(0, Math.min(layer, this.layers.length - 1));
  }
  /** After a layer has gone: the clear color only where there is something below. */
  #leave(layer: number): void {
    this.layer = layer;
    if (layer === 0) {
      if (this.ink === CLEAR_INK) this.ink = 1;
      if (this.paper === CLEAR_INK) this.paper = 0;
    }
  }

  // --- brushes

  /** A part of the picture becomes the brush. Where it has the right button's color, it is empty. */
  take(a: Point, b: Point): void {
    const p = this.picture;
    if (!p) return;
    const [x0, x1] = [Math.max(0, Math.min(a[0], b[0])), Math.min(this.width - 1, Math.max(a[0], b[0]))];
    const [y0, y1] = [Math.max(0, Math.min(a[1], b[1])), Math.min(this.height - 1, Math.max(a[1], b[1]))];
    if (x1 < x0 || y1 < y0) return;
    const dots: (number | null)[] = [];
    const colors: number[] = [];
    for (let y = y0; y <= y1; y++) {
      for (let x = x0; x <= x1; x++) {
        const i = y * this.width + x;
        if (this.petscii) {
          dots.push(parseInt(p.dots.substr(i * 2, 2), 16));
          colors.push(parseInt(p.colors[i]!, 16));
        } else {
          const c = parseInt(p.dots[i]!, 16);
          dots.push(c === this.paper ? null : c);
        }
      }
    }
    this.brush = { mode: this.mode, width: x1 - x0 + 1, dots, colors };
    this.selection = [x0, y0, x1, y1];
  }
  dropBrush(): void {
    this.brush = null;
    this.preview = null;
  }
  #stamp(places: Point[]): ({ op: string } & Record<string, unknown>) | null {
    const b = this.brush;
    if (!b) return null;
    return { op: "stamp", places, width: b.width, dots: b.dots, colors: b.colors, palette: palette(), stencil: options.stencil };
  }
  /** The brush with its top left corner at these places. */
  stamp(places: Point[]): void {
    const e = this.#stamp(places);
    if (e) this.#try(e);
  }
  finishStamp(places: Point[]): void {
    const e = this.#stamp(places);
    this.preview = null;
    if (e) this.edit(e);
  }

  /** The brush if there is one, else the whole picture. Only brushes turn by a quarter. */
  turn(how: "flipHorizontally" | "flipVertically" | "quarter"): void {
    const b = this.brush;
    if (b) {
      const r = ask<{ width: number; dots: (number | null)[]; colors: number[] }>({ ask: "turnBrush", width: b.width, dots: b.dots, colors: b.colors, turn: how, wide: this.petscii ? 1 : wideOf(this.mode) });
      this.brush = { ...b, ...r };
    } else if (how !== "quarter") this.edit({ op: "turn", turn: how });
  }
  /** The brush in another size: twice as big, or half. Its colors are chosen anew. */
  scaleBrush(by: number): void {
    const b = this.brush;
    if (!b) return;
    const height = Math.ceil(b.dots.length / b.width);
    const [w, h] = [Math.max(1, Math.round(b.width * by)), Math.max(1, Math.round(height * by))];
    const r = ask<{ width: number; dots: (number | null)[]; colors: number[] }>({ ask: "scaleBrush", width: b.width, dots: b.dots, colors: b.colors, newWidth: w, newHeight: h, palette: palette() });
    this.brush = { ...b, ...r };
  }
  /** The right button's color is kept from now on, or not any more. */
  toggleStencil(color = this.paper): void {
    options.stencil = options.stencil.includes(color) ? options.stencil.filter((c) => c !== color) : [...options.stencil, color].sort((a, b) => a - b);
  }
  clear(): void {
    this.edit({ op: "turn", turn: "clear" });
  }

  copy(): void {
    if (this.brush) options.copied = this.brush;
  }
  get canPaste(): boolean {
    return !!this.picture && options.copied?.mode === this.mode;
  }
  paste(): void {
    if (this.canPaste) {
      this.brush = options.copied;
      if (options.tool !== "select") options.tool = "select";
    }
  }
  /** The brush to the clipboard, and its part of the picture in the right button's color. */
  cut(): void {
    const s = this.selection;
    if (!this.brush || !s) return;
    this.copy();
    const color = this.paper;
    if (this.petscii) this.edit({ op: "draw", tool: "box", points: [s.slice(0, 2), s.slice(2)], code: 32, color, mirror: {} });
    else this.edit({ op: "draw", tool: "box", points: [s.slice(0, 2), s.slice(2)], color, mirror: {} });
    this.brush = null;
  }
  selectAll(): void {
    options.tool = "select";
    this.take([0, 0], [this.width - 1, this.height - 1]);
  }

  // --- the whole picture

  setColors(c: Partial<{ background: number; border: number }>): void {
    const p = this.picture;
    if (!p) return;
    const all = { background: p.background, border: p.border, ...c };
    this.edit({ op: "colors", background: COLORS[all.background], border: COLORS[all.border] });
  }
  /** Characters: the shared colours; their dots change with them. */
  setShared(i: number, color: number): void {
    const p = this.picture;
    if (!p) return;
    const all = p.shared.slice();
    all[i] = color;
    this.edit({ op: "shared", colors: all.map((c) => COLORS[c]) });
  }
  setLower(on: boolean): void {
    this.edit({ op: "lower", on });
  }
  /** Each field with too many colors gets those that look most like it. */
  fix(): void {
    this.edit({ op: "fix", palette: palette() });
  }

  // --- files of other programs, and photos

  async import(): Promise<void> {
    const file = await open({
      title: t.importPicture,
      filters: [
        { name: t.pictureFiles, extensions: ["png", "jpg", "jpeg", "gif", "bmp", "webp", "tga", "koa", "kla", "art", "ocp", "dd", "ddl", "ami", "bml", "fli", "afl", "bin", "pet"] },
      ],
    });
    if (file) await this.takeFile(file);
  }
  /** C64 pictures come in as they are; photos are converted first. */
  async takeFile(file: string): Promise<void> {
    try {
      const r = await api.openPicture(this.#text, file);
      if ("change" in r) {
        if (r.change) this.change(r.change);
      } else this.converting = r.photo;
    } catch (e) {
      await dialogs.tell(t.importPicture, `${file}: ${e}`);
    }
  }
  /** The picture itself, converted into another mode. */
  async convertSelf(): Promise<void> {
    try {
      const r = await api.pictureAsPhoto(this.#text, palette());
      if ("photo" in r) this.converting = r.photo;
    } catch (e) {
      await dialogs.tell(t.imageEditor, String(e));
    }
  }
  /** The converted photo in place of the picture. */
  async takePhoto(settings: ConvertSettings): Promise<void> {
    try {
      const c = await api.takePhoto(this.#text, settings, palette());
      if (c) this.change(c);
      this.brush = null;
    } catch (e) {
      await dialogs.tell(t.imageEditor, String(e));
    } finally {
      this.converting = null;
    }
  }
  async stopConverting(): Promise<void> {
    this.converting = null;
    await api.forgetPhoto();
  }

  async export(): Promise<void> {
    const formats: { format: PictureFormat; name: string; extensions: readonly string[] }[] = (
      [
        { format: "koala", name: t.formats.koala, extensions: ["koa", "kla"] },
        { format: "advancedArtStudio", name: t.formats.advancedArtStudio, extensions: ["ocp"] },
        { format: "artStudio", name: t.formats.artStudio, extensions: ["art"] },
        { format: "doodle", name: t.formats.doodle, extensions: ["dd"] },
        { format: "amica", name: t.formats.amica, extensions: ["ami"] },
        { format: "fliGraph", name: t.formats.fliGraph, extensions: ["bml"] },
        { format: "afli", name: t.formats.afli, extensions: ["afl"] },
        { format: "petscii", name: t.formats.petscii, extensions: ["bin"] },
        { format: "petsciiRust", name: t.formats.petsciiRust, extensions: ["rs"] },
        { format: "raw", name: t.formats.raw, extensions: ["bin"] },
        { format: "viewer", name: t.formats.viewer, extensions: ["prg"] },
        { format: "png", name: t.formats.png, extensions: ["png"] },
      ] as const
    ).filter((f) => fits(f.format, this.mode));
    const file = await save({
      title: t.exportPicture,
      defaultPath: `${this.model.uri?.path.split("/").pop()?.replace(/\.picture\.ron$/, "") ?? "picture"}.${formats[0]!.extensions[0]}`,
      filters: formats.map((f) => ({ name: f.name, extensions: [...f.extensions] })),
    });
    if (!file) return;
    const ext = file.split(".").pop()?.toLowerCase() ?? "";
    const f = formats.find((f) => f.extensions.includes(ext)) ?? formats[0]!;
    await api.exportPicture(this.#text, f.format, palette(), file).catch((e) => dialogs.tell(t.imageEditor, String(e)));
  }
}

/** Which formats can hold a picture of this mode. The same as `Format::fits` in Rust. */
export function fits(format: PictureFormat, mode: PictureMode): boolean {
  switch (format) {
    case "koala":
    case "advancedArtStudio":
    case "amica":
      return mode === "Multicolor";
    case "artStudio":
    case "doodle":
      return mode === "Hires";
    case "fliGraph":
      return mode === "Fli";
    case "afli":
      return mode === "Afli";
    case "raw":
      return mode !== "Petscii";
    case "petscii":
    case "petsciiRust":
      return mode === "Petscii";
    case "viewer":
    case "png":
      return true;
  }
}

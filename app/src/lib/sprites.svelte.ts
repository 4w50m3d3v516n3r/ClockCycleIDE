// The sprite editor's state. The file's text is the truth: every change goes into it as an edit
// of some lines, and what is shown is read from it. So undoing, saving and bringing back after a
// crash work as for code.
import { open, save } from "@tauri-apps/plugin-dialog";
import type { editor } from "monaco-editor";
import { api, type PaletteName, type VicePalette } from "./api";
import { dialogs } from "./dialog.svelte";
import { ask, EngineError } from "./engine";
import { frameAtTime, PALETTES, type Play } from "./c64";
import { t } from "./strings";
import { clearBox, cut, invert, join, put, rotate, split, swap, type Box, type Part } from "./dots";

export interface Look {
  name: string;
  color: number;
  multicolor: boolean;
  wide: boolean;
  tall: boolean;
  hold: number;
  play: Play;
  overlay: number | null;
}
/** The dots as digits, row by row: of the sprite, and of its overlay. */
export type Frame = [string, string];
export interface Sprite extends Look {
  frames: Frame[];
  /** Each frame's own hold; null: the sprite's. */
  holds: (number | null)[];
}
export interface Sheet {
  background: number;
  multicolor0: number;
  multicolor1: number;
  sprites: Sprite[];
  stage: Actor[];
  /** What the stage takes: the chip has 8 sprites, and shows 8 on a line. */
  needed: number;
  crowded: { first: number; last: number; sprites: number }[];
}
/** One on the stage. 0, 0 is the upper left corner of the screen. */
export interface Actor {
  sprite: string;
  x: number;
  y: number;
}

export type Tool = "pencil" | "line" | "rectangle" | "box" | "ellipse" | "disc" | "fill" | "select";
/** Sprites drawn as one picture: columns x rows, from the chosen one on in the list. */
export type Join = "1x1" | "2x1" | "1x2" | "2x2";
export type Turn = "flipHorizontally" | "flipVertically" | "left" | "right" | "up" | "down" | "quarter" | "clear";
export type Point = [number, number];
/** How a color is written in the file. */
const COLORS = ["Black", "White", "Red", "Cyan", "Purple", "Green", "Blue", "Yellow", "Orange", "Brown", "LightRed", "DarkGray", "Gray", "LightGreen", "LightBlue", "LightGray"];

/** The lines `first` up to before `end` become `text`. */
export interface Change {
  first: number;
  end: number;
  text: string;
}

/** What stays when another file is opened: how the person likes to work. */
interface Options {
  /** `colodore`, `pepto`, or `vice:` and the name of one of VICE's palette files. */
  palette: string;
  grid: boolean;
  onion: boolean;
  /** Flips, shifts, Invert, Swap and Clear change every frame of the sprite. */
  every: boolean;
  /** What is drawn comes again mirrored: left to right, and top to bottom. */
  across: boolean;
  down: boolean;
  /** The 63 bytes beside the dots. */
  bytes: boolean;
  join: Join;
}

class Shared {
  options = $state.raw<Options>({
    palette: "colodore",
    grid: true,
    onion: false,
    every: false,
    across: false,
    down: false,
    bytes: false,
    join: "1x1",
    ...JSON.parse(localStorage.getItem("sprites") ?? "{}"),
  });
  tool = $state<Tool>("pencil");
  /** A whole frame, or a part of one; `width` in dots, as they are in the frame it came from. */
  copied = $state.raw<(Part & { wide: number }) | null>(null);

  change(c: Partial<Options>): void {
    this.options = { ...this.options, ...c };
    localStorage.setItem("sprites", JSON.stringify(this.options));
  }

  /** VICE's palettes, once they are asked for ([`loadPalettes`]). */
  vicePalettes = $state.raw<VicePalette[]>([]);
  #asked = false;

  async loadPalettes(): Promise<void> {
    if (this.#asked) return;
    this.#asked = true;
    this.vicePalettes = (await api.vicePalettes().catch(() => null)) ?? [];
  }

  #vice(): VicePalette | undefined {
    const file = this.options.palette.startsWith("vice:") ? this.options.palette.slice(5) : null;
    return file === null ? undefined : this.vicePalettes.find((p) => p.file === file);
  }

  /** The chosen palette as #rrggbb. One of VICE's that isn't there (yet) is Colodore. */
  get colors(): string[] {
    const v = this.#vice();
    if (v) return v.colors.map((c) => "#" + c.map((x) => x.toString(16).padStart(2, "0")).join(""));
    return PALETTES[this.options.palette as keyof typeof PALETTES] ?? PALETTES.colodore;
  }

  /** The same for Rust. */
  get paletteName(): PaletteName {
    const v = this.#vice();
    if (v) return { colors: v.colors };
    return this.options.palette === "pepto" ? "pepto" : "colodore";
  }
}
export const shared = new Shared();

export class SpriteDesigner {
  readonly model: editor.ITextModel;
  /** null: the text has a mistake. */
  sheet = $state.raw<Sheet | null>(null);
  problem = $state.raw<EngineError | null>(null);
  #sprite = $state(0);
  #frame = $state(0);
  #overlay = $state(false);
  #ink = $state(1);
  /** An overlay has only one color. The sprite's ink comes back after it. */
  #overlayInk = $state(1);
  playing = $state(false);
  /** The plan of the screen instead of the dots. */
  staging = $state(false);
  /** While a tool is being used: what the board will be. */
  preview = $state.raw<string | null>(null);
  /** The part chosen with Select, in dots of the board: left, top, right, bottom. */
  selection = $state.raw<Box | null>(null);
  /** A part that is being moved or was pasted: it counts when it is put down. `under`: the board without it. */
  floating = $state.raw<{ part: Part; x: number; y: number; under: string } | null>(null);

  readonly sprite = $derived(Math.min(this.#sprite, Math.max(0, (this.sheet?.sprites.length ?? 0) - 1)));
  readonly now = $derived<Sprite | null>(this.sheet?.sprites[this.sprite] ?? null);
  readonly frame = $derived(Math.min(this.#frame, Math.max(0, (this.now?.frames.length ?? 0) - 1)));
  /** Sprites drawn as one picture: how many side by side, and how many rows of them. */
  readonly columns = $derived(Number(shared.options.join[0]));
  readonly rows = $derived(Number(shared.options.join[2]));
  readonly joined = $derived(shared.options.join !== "1x1" && !!this.now);
  /** The joined sprites: the chosen one and those after it; null where the list ends. */
  readonly group = $derived(
    Array.from({ length: this.joined ? this.columns * this.rows : 1 }, (_, k) => (this.sprite + k < (this.sheet?.sprites.length ?? 0) ? this.sprite + k : null)),
  );
  /** Joined sprites must have dots of the same width. */
  readonly mixed = $derived(this.joined && this.group.some((i) => i !== null && this.sheet!.sprites[i]!.multicolor !== this.now!.multicolor));
  /** The overlay is being drawn; never on joined sprites. */
  readonly overlay = $derived(this.#overlay && this.now?.overlay !== null && this.now !== null && !this.joined);
  /** Two bits for each dot. */
  readonly multi = $derived(!!this.now?.multicolor && !this.overlay);
  readonly width = $derived(this.multi ? 12 : 24);
  /** What tools draw on: the chosen frame's layer, or the joined sprites' frames side by side. */
  readonly boardWidth = $derived(this.width * (this.joined ? this.columns : 1));
  readonly boardHeight = $derived(21 * (this.joined ? this.rows : 1));
  readonly board = $derived(
    this.joined
      ? join(
          this.group.map((i) => (i === null ? null : (this.sheet!.sprites[i]!.frames[this.frame]?.[0] ?? null))),
          this.width,
          this.columns,
          this.rows,
        )
      : (this.now?.frames[this.frame]?.[this.overlay ? 1 : 0] ?? ""),
  );
  readonly ink = $derived(this.overlay ? this.#overlayInk : this.multi ? this.#ink : Math.min(1, this.#ink));
  /** What is shown: the board, or what it will be. */
  readonly dots = $derived(this.preview ?? this.board);

  constructor(model: editor.ITextModel) {
    this.model = model;
    this.#read();
    model.onDidChangeContent(() => this.#read());
  }

  #read(): void {
    this.preview = null;
    try {
      this.sheet = ask<Sheet>({ ask: "read", text: this.#text });
      this.problem = null;
    } catch (e) {
      this.sheet = null;
      this.problem = e instanceof EngineError ? e : new EngineError({ text: String(e) });
    }
  }

  get #text(): string {
    // 1: with \n, also if the file has \r\n.
    return this.model.getValue(1);
  }

  /** Puts a change into the text, as one step to undo. false: it wasn't possible. */
  edit(edit: { op: string } & Record<string, unknown>): boolean {
    let c: Change | null;
    try {
      c = ask<Change | null>({ ask: "edit", text: this.#text, edit });
    } catch (e) {
      void dialogs.tell(t.sprites, (e as Error).message);
      return false;
    }
    if (c) this.#change(c);
    return true;
  }

  #change(c: Change): void {
    const last = this.model.getLineCount();
    // Behind the last line there is no next one to go to.
    const at = (line: number) => (line < last ? { line: line + 1, column: 1 } : { line: last, column: this.model.getLineMaxColumn(last) });
    const [from, to] = [at(c.first), at(c.end)];
    this.model.pushStackElement();
    this.model.pushEditOperations([], [{ range: { startLineNumber: from.line, startColumn: from.column, endLineNumber: to.line, endColumn: to.column }, text: c.text }], () => null);
    this.model.pushStackElement();
  }

  setStage(actors: Actor[]): boolean {
    return this.edit({ op: "stage", actors });
  }

  // --- files of other programs

  async import(): Promise<void> {
    const file = await open({ title: t.importSprites, filters: [{ name: t.spriteFiles, extensions: ["png", "spd", "bin", "prg"] }] });
    if (file) await this.take(file);
  }
  async take(file: string): Promise<void> {
    try {
      const [change, first] = await api.importSprites(this.#text, this.sprite, file);
      if (change) this.#change(change);
      this.choose(first);
    } catch (e) {
      await dialogs.tell(t.importSprites, `${file}: ${e}`);
    }
  }
  async export(): Promise<void> {
    const file = await save({
      title: t.exportSprites,
      defaultPath: `${this.now!.name.toLowerCase()}.png`,
      filters: [
        { name: t.pngFiles, extensions: ["png"] },
        { name: t.binFiles, extensions: ["bin"] },
        { name: t.spdFiles, extensions: ["spd"] },
      ],
    });
    if (file) await api.exportSprites(this.#text, this.sprite, file).catch((e) => dialogs.tell(t.exportSprites, e));
  }

  undo(): void {
    void this.model.undo();
  }
  redo(): void {
    void this.model.redo();
  }

  // --- choosing

  choose(sprite: number, frame = 0): void {
    this.drop();
    this.#sprite = sprite;
    this.#frame = frame;
    this.playing = false;
    this.#unselect();
  }
  chooseFrame(step: number): void {
    this.drop();
    const n = this.now?.frames.length ?? 1;
    this.#frame = (this.frame + step + n) % n;
    this.playing = false;
    this.#unselect();
  }
  #unselect(): void {
    this.selection = null;
    this.floating = null;
    this.preview = null;
  }
  chooseLayer(overlay: boolean): void {
    this.#overlay = overlay;
  }
  chooseInk(ink: number): void {
    if (ink >= (this.multi ? 4 : 2)) return;
    if (this.overlay) this.#overlayInk = ink;
    else this.#ink = ink;
  }

  // --- colors: 0 is empty, then as the chip counts them

  colorOf(ink: number): number {
    const [s, n] = [this.sheet, this.now];
    if (!s || !n) return 0;
    if (ink === 0) return s.background;
    if (this.overlay) return n.overlay ?? 0;
    if (!n.multicolor) return n.color;
    return ink === 1 ? s.multicolor0 : ink === 2 ? n.color : s.multicolor1;
  }

  /** The ink that is chosen becomes another color. */
  setColor(color: number): void {
    const [s, n] = [this.sheet, this.now];
    if (!s || !n) return;
    const all = { background: s.background, multicolor0: s.multicolor0, multicolor1: s.multicolor1 };
    if (this.ink === 0) all.background = color;
    else if (this.overlay) return void this.look({ overlay: color });
    else if (!n.multicolor || this.ink === 2) return void this.look({ color });
    else if (this.ink === 1) all.multicolor0 = color;
    else all.multicolor1 = color;
    this.edit({ op: "colors", background: COLORS[all.background], multicolor0: COLORS[all.multicolor0], multicolor1: COLORS[all.multicolor1] });
  }

  /** With or without a second sprite in front, in a color that is seen. */
  setOverlay(on: boolean): void {
    const [s, n] = [this.sheet, this.now];
    if (!s || !n) return;
    const used = [s.background, n.color, ...(n.multicolor ? [s.multicolor0, s.multicolor1] : [])];
    this.look({ overlay: on ? COLORS.findIndex((_, c) => !used.includes(c)) : null });
  }

  look(change: Partial<Look>): boolean {
    if (!this.now) return false;
    const { frames: _, ...old } = this.now;
    const n = { ...old, ...change };
    return this.edit({ op: "sprite", sprite: this.sprite, look: { ...n, color: COLORS[n.color], overlay: n.overlay === null ? null : COLORS[n.overlay] } });
  }

  // --- sprites and frames

  async addSprite(copy: boolean): Promise<void> {
    const name = copy ? this.now!.name : await dialogs.prompt(t.nameOfSprite, "PLAYER");
    if (!name) return;
    const at = this.sheet?.sprites.length ? this.sprite + 1 : 0;
    if (this.edit({ op: "addSprite", at, copy: copy ? this.sprite : null, name: ask<string>({ ask: "name", text: name }) })) this.choose(at);
  }
  removeSprite(): void {
    this.edit({ op: "removeSprite", sprite: this.sprite });
  }
  moveSprite(step: number): void {
    const to = this.sprite + step;
    if (to >= 0 && to < this.sheet!.sprites.length && this.edit({ op: "moveSprite", from: this.sprite, to })) this.#sprite = to;
  }
  addFrame(copy: boolean): void {
    const at = this.frame + 1;
    if (this.edit({ op: "addFrame", sprite: this.sprite, at, copy: copy ? at - 1 : null })) this.#frame = at;
  }
  removeFrame(): void {
    this.edit({ op: "removeFrame", sprite: this.sprite, frame: this.frame });
  }
  moveFrame(step: number): void {
    const to = this.frame + step;
    if (to >= 0 && to < this.now!.frames.length && this.edit({ op: "moveFrame", sprite: this.sprite, from: this.frame, to })) this.#frame = to;
  }

  // --- dots

  /** The board's dots count: into the chosen frame, or into each of the joined sprites, as one step. */
  #put(dots: string): void {
    if (!this.joined) {
      this.edit({ op: "dots", sprite: this.sprite, frame: this.frame, overlay: this.overlay, dots: Array.from(dots, Number) });
      return;
    }
    const [now, before] = [split(dots, this.width, this.columns, this.rows), split(this.board, this.width, this.columns, this.rows)];
    const edits = this.group.flatMap((i, k) =>
      i === null || !this.sheet!.sprites[i]!.frames[this.frame] || now[k] === before[k] ? [] : [{ op: "dots", sprite: i, frame: this.frame, overlay: false, dots: Array.from(now[k]!, Number) }],
    );
    if (edits.length) this.edit({ op: "several", edits });
  }

  /** The strokes, and their mirror images. */
  #mirrored(points: Point[]): Point[][] {
    const [w, h] = [this.boardWidth, this.boardHeight];
    let all = [points];
    if (shared.options.across) all = [...all, ...all.map((p) => p.map(([x, y]): Point => [w - 1 - x, y]))];
    if (shared.options.down) all = [...all, ...all.map((p) => p.map(([x, y]): Point => [x, h - 1 - y]))];
    return all;
  }

  /** Shows what the tool would do. */
  draw(points: Point[], ink: number): void {
    this.preview = null;
    if (!this.now || shared.tool === "select") return;
    let dots = this.board;
    for (const p of this.#mirrored(points)) dots = ask<string>({ ask: "draw", width: this.boardWidth, dots, tool: shared.tool, points: p, dot: ink });
    this.preview = dots;
  }
  /** And now it counts. */
  finish(): void {
    const p = this.preview;
    this.preview = null;
    if (p !== null) this.#put(p);
  }

  /** A change of the layer that is drawn: on the board, or with Every Frame on every frame of the sprite, as one step. */
  #alter(f: (dots: string, width: number) => string): void {
    const n = this.now;
    if (!n) return;
    this.drop();
    if (this.joined || !shared.options.every) {
      this.#put(f(this.board, this.boardWidth));
      return;
    }
    const layer = this.overlay ? 1 : 0;
    this.#frames(n.frames.map((fr, i) => ({ frame: layer === 0 ? [f(fr[0], this.width), fr[1]] : [fr[0], f(fr[1], 24)], hold: n.holds[i] ?? null })));
  }
  /** All frames of the chosen sprite anew. */
  #frames(all: { frame: Frame; hold: number | null }[], sprite = this.sprite): boolean {
    return this.edit({ op: "frames", sprite, frames: all.map(({ frame, hold }) => ({ dots: Array.from(frame[0], Number), overlay: Array.from(frame[1], Number), hold })) });
  }

  turn(turn: Turn): void {
    const wide = this.multi ? 2 : 1;
    this.#alter((dots, width) => ask<string>({ ask: "turn", width, dots, turn, wide }));
  }
  /** Set dots become empty and empty ones set; in multicolour 0 and 3, 1 and 2 change places. */
  invert(): void {
    this.#alter((dots) => invert(dots, this.multi));
  }
  /** The dots of two inks change places: what had multicolour 1 gets the sprite's colour, and so on. */
  swapInks(a: number, b: number): void {
    this.#alter((dots) => swap(dots, a, b));
  }
  /** Every frame of the sprite, or of the joined sprites, becomes empty; the frames stay. */
  clearSprite(): void {
    const which = this.group.filter((i): i is number => i !== null);
    const empty = (s: Sprite) => s.frames.map((_, i) => ({ dots: Array(s.multicolor ? 252 : 504).fill(0), overlay: Array(504).fill(0), hold: s.holds[i] ?? null }));
    this.drop();
    this.edit({ op: "several", edits: which.map((i) => ({ op: "frames", sprite: i, frames: empty(this.sheet!.sprites[i]!) })) });
  }
  /** A new sprite after this one, with every frame mirrored: one that walks right gets one that walks left. */
  mirroredCopy(): void {
    const n = this.now;
    if (!n) return;
    const flip = (dots: string, width: number, wide: number) => ask<string>({ ask: "turn", width, dots, turn: "flipHorizontally", wide });
    const frames = n.frames.map((f, i) => ({
      dots: Array.from(flip(f[0], n.multicolor ? 12 : 24, n.multicolor ? 2 : 1), Number),
      overlay: Array.from(flip(f[1], 24, 1), Number),
      hold: n.holds[i] ?? null,
    }));
    const at = this.sprite + 1;
    if (this.edit({ op: "addSprite", at, copy: this.sprite, name: `${n.name}_MIRRORED`, frames })) this.choose(at);
  }
  /** After the chosen frame, `count - 1` more: each turned a step further, so that `count` make a whole turn. Turned
   * as the C64 shows the sprite, with its wide dots. */
  rotateFrames(count: number): void {
    const n = this.now;
    if (!n || count < 2) return;
    const aspect = ((n.multicolor ? 2 : 1) * (n.wide ? 2 : 1)) / (n.tall ? 2 : 1);
    const here = n.frames[this.frame]!;
    const turned = Array.from({ length: count - 1 }, (_, k) => {
      const deg = ((k + 1) * 360) / count;
      return { frame: [rotate(here[0], n.multicolor ? 12 : 24, deg, aspect), rotate(here[1], 24, deg, aspect / (n.multicolor ? 2 : 1))] as Frame, hold: null };
    });
    const all = n.frames.map((f, i) => ({ frame: f, hold: n.holds[i] ?? null }));
    all.splice(this.frame + 1, 0, ...turned);
    this.#frames(all);
  }

  // --- the part chosen with Select

  /** The part is chosen; a part that was moving is put down first. */
  select(box: Box): void {
    this.drop();
    this.selection = box;
  }
  selectAll(): void {
    shared.tool = "select";
    this.select([0, 0, this.boardWidth - 1, this.boardHeight - 1]);
  }
  /** The chosen part comes loose, to be moved; where it was is empty. */
  lift(): void {
    const s = this.selection;
    if (!s || this.floating) return;
    const part = cut(this.board, this.boardWidth, s);
    const under = clearBox(this.board, this.boardWidth, s);
    this.floating = { part, x: s[0], y: s[1], under };
    this.preview = put(under, this.boardWidth, part, s[0], s[1]);
  }
  /** The loose part with its top left corner here. */
  moveTo(x: number, y: number): void {
    const f = this.floating;
    if (!f) return;
    this.floating = { ...f, x, y };
    this.preview = put(f.under, this.boardWidth, f.part, x, y);
    this.selection = [x, y, x + f.part.width - 1, y + f.part.dots.length / f.part.width - 1];
  }
  /** The loose part is put down: now it counts. */
  drop(): void {
    const f = this.floating;
    if (!f) return;
    this.floating = null;
    this.preview = null;
    this.#put(put(f.under, this.boardWidth, f.part, f.x, f.y));
  }
  /** The loose part goes back where it came from, or a pasted one away. */
  cancelMove(): void {
    this.floating = null;
    this.preview = null;
  }
  /** Delete: the chosen part becomes empty, or the frame without one. */
  deleteSelection(): void {
    const f = this.floating;
    if (f) {
      // What was taken stays away; a pasted part was never there.
      this.cancelMove();
      this.selection = null;
      if (f.under !== this.board) this.#put(f.under);
      return;
    }
    if (this.selection) this.#put(clearBox(this.board, this.boardWidth, this.selection));
    else this.turn("clear");
  }

  /** The chosen part, else the whole board. */
  copy(): void {
    if (!this.now) return;
    const f = this.floating;
    const part = f ? f.part : this.selection ? cut(this.board, this.boardWidth, this.selection) : { width: this.boardWidth, dots: this.board };
    shared.copied = { ...part, wide: this.multi ? 2 : 1 };
  }
  cut(): void {
    if (!this.selection) return;
    this.copy();
    if (this.floating) this.cancelMove();
    else this.#put(clearBox(this.board, this.boardWidth, this.selection));
    this.selection = null;
  }
  /** A whole frame takes the frame's place; a part comes loose at the chosen place, to be moved and put down. */
  paste(): void {
    const c = shared.copied;
    if (!c || !this.canPaste) return;
    this.drop();
    if (c.width === this.boardWidth && c.dots.length === this.board.length) return this.#put(c.dots);
    shared.tool = "select";
    const [x, y] = this.selection ? [this.selection[0], this.selection[1]] : [0, 0];
    this.floating = { part: { width: c.width, dots: c.dots }, x, y, under: this.board };
    this.moveTo(x, y);
  }
  /** Wide dots don't fit into narrow ones. */
  get canPaste(): boolean {
    return !!this.now && !this.mixed && shared.copied?.wide === (this.multi ? 2 : 1);
  }

  /** Which frame the animation shows, `pictures` of the screen after its beginning. */
  frameAt(pictures: number): number {
    const n = this.now;
    return n ? frameAtTime(n.frames.length, n.play, n.frames.map((_, i) => n.holds[i] ?? n.hold), pictures) : 0;
  }

  /** How long the frame that is chosen stays. null: as long as the sprite's hold. */
  setFrameHold(hold: number | null): void {
    if (this.now) this.edit({ op: "frameHold", sprite: this.sprite, frame: this.frame, hold });
  }
}

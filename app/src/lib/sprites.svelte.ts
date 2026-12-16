// The sprite editor's state. The file's text is the truth: every change goes into it as an edit
// of some lines, and what is shown is read from it. So undoing, saving and bringing back after a
// crash work as for code.
import { open, save } from "@tauri-apps/plugin-dialog";
import type { editor } from "monaco-editor";
import { api, type PaletteName, type VicePalette } from "./api";
import { dialogs } from "./dialog.svelte";
import { ask, EngineError } from "./engine";
import { PALETTES, playOrder, type Play } from "./c64";
import { t } from "./strings";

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

export type Tool = "pencil" | "line" | "rectangle" | "box" | "ellipse" | "disc" | "fill";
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
}

class Shared {
  options = $state.raw<Options>({ palette: "colodore", grid: true, onion: false, ...JSON.parse(localStorage.getItem("sprites") ?? "{}") });
  tool = $state<Tool>("pencil");
  copied = $state.raw<{ dots: string; width: number } | null>(null);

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
  /** While a tool is being used: what it will be. */
  preview = $state.raw<string | null>(null);

  readonly sprite = $derived(Math.min(this.#sprite, Math.max(0, (this.sheet?.sprites.length ?? 0) - 1)));
  readonly now = $derived<Sprite | null>(this.sheet?.sprites[this.sprite] ?? null);
  readonly frame = $derived(Math.min(this.#frame, Math.max(0, (this.now?.frames.length ?? 0) - 1)));
  /** The overlay is being drawn. */
  readonly overlay = $derived(this.#overlay && this.now?.overlay !== null && this.now !== null);
  /** Two bits for each dot. */
  readonly multi = $derived(!!this.now?.multicolor && !this.overlay);
  readonly width = $derived(this.multi ? 12 : 24);
  readonly ink = $derived(this.overlay ? this.#overlayInk : this.multi ? this.#ink : Math.min(1, this.#ink));
  readonly dots = $derived(this.preview ?? this.now?.frames[this.frame]?.[this.overlay ? 1 : 0] ?? "");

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
    this.#sprite = sprite;
    this.#frame = frame;
    this.playing = false;
  }
  chooseFrame(step: number): void {
    const n = this.now?.frames.length ?? 1;
    this.#frame = (this.frame + step + n) % n;
    this.playing = false;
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

  #put(dots: string): void {
    this.edit({ op: "dots", sprite: this.sprite, frame: this.frame, overlay: this.overlay, dots: Array.from(dots, Number) });
  }

  /** Shows what the tool would do. */
  draw(points: Point[], ink: number): void {
    this.preview = null;
    if (this.now) this.preview = ask<string>({ ask: "draw", width: this.width, dots: this.dots, tool: shared.tool, points, dot: ink });
  }
  /** And now it counts. */
  finish(): void {
    const p = this.preview;
    this.preview = null;
    if (p !== null) this.#put(p);
  }

  turn(turn: Turn): void {
    if (this.now) this.#put(ask<string>({ ask: "turn", width: this.width, dots: this.dots, turn, wide: this.multi ? 2 : 1 }));
  }

  copy(): void {
    if (this.now) shared.copied = { dots: this.dots, width: this.width };
  }
  paste(): void {
    if (this.canPaste) this.#put(shared.copied!.dots);
  }
  /** Wide dots don't fit into narrow ones. */
  get canPaste(): boolean {
    return !!this.now && shared.copied?.width === this.width;
  }

  /** Which frame the animation shows, `pictures` of the screen after its beginning. */
  frameAt(pictures: number): number {
    return this.now ? playOrder(this.now.frames.length, this.now.play, Math.floor(pictures / this.now.hold)) : 0;
  }
}

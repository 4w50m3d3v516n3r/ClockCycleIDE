// The tracker's state: music and sound effects (`*.song.ron`). As in the other editors the file's text is the truth:
// every change goes into it as an edit of some lines, and what is shown is read from it. What is heard comes from the
// backend, where the C64's player runs with the song.
import { open, save } from "@tauri-apps/plugin-dialog";
import type { editor } from "monaco-editor";
import { api, type MidiNote, type MusicStatus } from "./api";
import { dialogs } from "./dialog.svelte";
import { ask, EngineError } from "./engine";
import type { Change } from "./sprites.svelte";
import { t } from "./strings";

export type Model = "Mos6581" | "Mos8580";
export type Video = "Pal" | "Ntsc";
export interface Vibrato {
  delay: number;
  speed: number;
  depth: number;
}
export interface TuneShown {
  name: string;
  tempo: number;
  /** Frames of the rows in turn, 2 to 8 values; empty: the tempo for each row. */
  groove?: number[];
  /** 3, or 6 with a second SID. */
  voices: string[];
}
export interface InstrumentShown {
  name: string;
  attackDecay: number;
  sustainRelease: number;
  gate: number;
  hardRestart: boolean;
  /** The waveform of the frame before a note, with its gate off; 0: none. */
  firstWave: number;
  wave: string[];
  pulse: string[];
  filter: string[];
  vibrato: Vibrato;
}
export interface EffectShown {
  name: string;
  attackDecay: number;
  sustainRelease: number;
  voice: number;
  priority: number;
  /** Each frame: control register, frequency, the pulse's high byte. */
  steps: [number, number, number][];
}
export interface SongShown {
  title: string;
  author: string;
  released: string;
  model: Model;
  video: Video;
  /** Calls of the player in each frame: multispeed. */
  speed: number;
  /** Where voices 4 to 6 play, if the song has a second SID. */
  secondSid: number | null;
  hardRestart: [number, number];
  tunes: TuneShown[];
  instruments: InstrumentShown[];
  patterns: string[][];
  effects: EffectShown[];
}
export const PRESETS = [
  "blip",
  "select",
  "coin",
  "jump",
  "laser",
  "shot",
  "explosion",
  "hit",
  "powerUp",
  "alarm",
  "engine",
  "teleport",
  "kick",
  "snare",
  "hiHat",
] as const;
export type Preset = (typeof PRESETS)[number];
/** Instruments to begin with, each for one technique (`cc-assets/src/presets.rs`). */
export const INSTRUMENTS = ["hardRestartBass", "majorChord", "minorChord", "pulseLead", "filterBass", "kick", "snare", "flute", "glideLead"] as const;
export type LibrarySound = (typeof INSTRUMENTS)[number];

// --- notes and rows

const NAMES = ["C-", "C#", "D-", "D#", "E-", "F-", "F#", "G-", "G#", "A-", "A#", "B-"];
export const NOTES = 96;
export const noteName = (n: number) => `${NAMES[n % 12]}${Math.floor(n / 12)}`;
export function parseNote(s: string): number | null {
  const i = NAMES.indexOf(s.slice(0, 2).toUpperCase());
  const o = Number(s[2]);
  return s.length === 3 && i >= 0 && o >= 0 && o < 8 ? o * 12 + i : null;
}
export const EMPTY = "... .. ...";
export const OFF = "===";
export const GATE = "+++";

/** A row's three parts: `C-4`, `01`, `425`. */
export const parts = (row: string): [string, string, string] => [row.slice(0, 3), row.slice(4, 6), row.slice(7, 10)];
export const join = (p: [string, string, string]) => p.join(" ");

/** The tracker's columns: the note, the instrument's two digits, the command and its value's two digits. */
export const COLUMNS = 6;
/** Where each column is in a row's text. */
export const COLUMN_AT = [0, 4, 5, 7, 8, 9];

/** A hexadecimal digit into a row's column; `.` where the part becomes empty. */
export function putDigit(row: string, column: number, digit: string): string {
  const [n, ins, cmd] = parts(row);
  const d = digit.toUpperCase();
  if (column === 1 || column === 2) {
    const was = ins === ".." ? "00" : ins;
    let v = column === 1 ? d + was[1] : was[0] + d;
    if (parseInt(v, 16) > 0x3f) v = column === 1 ? "3" + v[1] : v;
    return join([n, parseInt(v, 16) === 0 ? ".." : v, cmd]);
  }
  const was = cmd === "..." ? "000" : cmd;
  const i = column - 3;
  return join([n, ins, was.slice(0, i) + d + was.slice(i + 1)]);
}

/** Empties the part of a row under the column. */
export function clearColumn(row: string, column: number): string {
  const [n, ins, cmd] = parts(row);
  if (column === 0) return join(["...", "..", cmd]);
  if (column <= 2) return join([n, "..", cmd]);
  return join([n, ins, "..."]);
}

/** Notes move by semitones; those that would leave C-0 to B-7 stay. */
export function transpose(rows: string[], by: number): string[] {
  return rows.map((r) => {
    const [n, ins, cmd] = parts(r);
    const v = parseNote(n);
    if (v === null || v + by < 0 || v + by >= NOTES) return r;
    return join([noteName(v + by), ins, cmd]);
  });
}

/** Where the keys of a PC's keyboard are on a piano, from C of the octave: two rows each. By position, for every layout. */
export const PIANO: Record<string, number> = {
  KeyZ: 0, KeyS: 1, KeyX: 2, KeyD: 3, KeyC: 4, KeyV: 5, KeyG: 6, KeyB: 7, KeyH: 8, KeyN: 9, KeyJ: 10, KeyM: 11,
  Comma: 12, KeyL: 13, Period: 14, Semicolon: 15, Slash: 16,
  KeyQ: 12, Digit2: 13, KeyW: 14, Digit3: 15, KeyE: 16, KeyR: 17, Digit5: 18, KeyT: 19, Digit6: 20, KeyY: 21, Digit7: 22, KeyU: 23,
  KeyI: 24, Digit9: 25, KeyO: 26, Digit0: 27, KeyP: 28,
};
/** What the PC's keys are called where they are, for the piano: by the layout, or as on an English keyboard. */
export function keyLabel(code: string, layout: { get(code: string): string | undefined } | null): string {
  const own = layout?.get(code);
  if (own) return own.toUpperCase();
  const plain: Record<string, string> = { Comma: ",", Period: ".", Semicolon: ";", Slash: "/" };
  return plain[code] ?? code.replace(/^(Key|Digit)/, "");
}

/** The SID's clock: PAL and NTSC. */
const CLOCK = { Pal: 985248, Ntsc: 1022727 } as const;

/** Which note each voice plays, from its frequency register: nearest to the player's table (A-4, 57, is 440 Hz).
 * Only voices that can be heard: their envelope is above 0. */
export function sounding(registers: number[], envelopes: number[], video: "Pal" | "Ntsc"): { voice: number; note: number }[] {
  const all: { voice: number; note: number }[] = [];
  for (let v = 0; v < envelopes.length; v++) {
    const base = Math.floor(v / 3) * 25 + (v % 3) * 7;
    const f = (registers[base] ?? 0) | ((registers[base + 1] ?? 0) << 8);
    if (!f || !envelopes[v]) continue;
    const hz = (f * CLOCK[video]) / 16777216;
    const note = Math.round(57 + 12 * Math.log2(hz / 440));
    if (note >= 0 && note < NOTES) all.push({ voice: v, note });
  }
  return all;
}

/** The key that ends a note: `===`. */
export const KEY_OFF = "Digit1";
/** Shift with the key off's key: +++, the gate on again. */
export const KEY_GATE = "Digit1";

// --- orderlists

export type Order = { kind: "pattern"; n: number } | { kind: "transpose"; n: number } | { kind: "loop"; n: number } | { kind: "end" };

export function orders(text: string): Order[] {
  const words = text.trim().split(/\s+/).filter(Boolean);
  const all: Order[] = [];
  for (let i = 0; i < words.length; i++) {
    const w = words[i]!;
    if (w === "loop") all.push({ kind: "loop", n: Number(words[++i] ?? 0) });
    else if (w === "end") all.push({ kind: "end" });
    else if (/^[+-]/.test(w)) all.push({ kind: "transpose", n: Number(w) });
    else all.push({ kind: "pattern", n: parseInt(w, 16) });
  }
  return all;
}
export const orderText = (o: Order) =>
  o.kind === "pattern" ? o.n.toString(16).toUpperCase().padStart(2, "0") : o.kind === "transpose" ? (o.n < 0 ? `${o.n}` : `+${o.n}`) : o.kind === "loop" ? `loop ${o.n}` : "end";
export const ordersText = (all: Order[]) => all.map(orderText).join(" ");

/** The pattern an entry plays: itself, or the next one after it. */
export function patternAt(all: Order[], entry: number): number | null {
  for (let i = Math.max(0, entry); i < all.length; i++) {
    const o = all[i]!;
    if (o.kind === "pattern") return o.n;
  }
  return null;
}

// --- what is heard

/** What stays when another song is opened. */
class Options {
  octave = $state(4);
  /** Rows the cursor moves after a note. */
  step = $state(1);
  follow = $state(true);
  midi = $state<string | null>(null);
}
export const options = new Options();

/** The engine in the backend, for all songs: one plays at a time. */
class Sound {
  status = $state.raw<MusicStatus | null>(null);
  /** The song that plays or was played last: a tracker, an instrument of the library, or a SID file by its path. */
  owner = $state.raw<MusicDesigner | string | null>(null);
  error = $state<string | null>(null);
  /** Asking: one question at a time. */
  #asking = false;
  #until = 0;

  get playing(): boolean {
    return this.status?.tune !== null && this.status?.tune !== undefined;
  }

  /** Asks the backend what is heard, for a while or as long as something plays. */
  watch(ms = 3000): void {
    this.#until = Math.max(this.#until, Date.now() + ms);
    if (this.#asking) return;
    this.#asking = true;
    void this.#poll();
  }

  /** The next question 40 ms after the answer to the last one, not every 40 ms: on a busy PC the window would
   *  get answers faster than it shows them, and stop drawing. */
  async #poll(): Promise<void> {
    try {
      this.status = await api.music.status();
    } catch {
      this.status = null;
    }
    if (!this.playing && !this.status?.effect && Date.now() > this.#until) {
      this.#asking = false;
      return;
    }
    setTimeout(() => void this.#poll(), 40);
  }

  async run(what: Promise<unknown>): Promise<boolean> {
    try {
      await what;
      this.error = null;
      this.watch();
      return true;
    } catch (e) {
      this.error = String(e);
      return false;
    }
  }

  async stop(): Promise<void> {
    await this.run(api.music.stop());
  }
}
export const sound = new Sound();

/** MIDI keys go to the song in front. */
let midiTarget: MusicDesigner | null = null;
export async function chooseMidi(name: string | null): Promise<void> {
  try {
    await api.music.midiOpen(name, (n) => midiTarget?.midi(n));
    options.midi = name;
  } catch (e) {
    options.midi = null;
    await dialogs.tell(t.midi, String(e));
  }
}

/** Another number each time, for mutations. */
const seed = () => Math.floor(Math.random() * 0xffffffff);

/** Rows copied with Copy, for Paste in any song. */
let copied: string[] | null = null;

export class MusicDesigner {
  readonly model: editor.ITextModel;
  /** null: the text has a mistake. */
  song = $state.raw<SongShown | null>(null);
  problem = $state.raw<EngineError | null>(null);
  view = $state<"tracker" | "effects">("tracker");
  tune = $state(0);
  /** For each voice, the entry of its orderlist whose pattern is shown. */
  entries = $state<number[]>([0, 0, 0, 0, 0, 0]);
  voice = $state(0);
  row = $state(0);
  column = $state(0);
  /** Rows chosen with Shift: from and to, in the voice of the cursor. */
  mark = $state<number | null>(null);
  /** The instrument for new notes, from 1. */
  instrument = $state(1);
  effect = $state(0);
  /** Voices that are silent: 1, 2 and 4, and 8, 16 and 32 for the second SID's. */
  mute = $state(0);
  /** A note that sounds while a key is held, to end it when the key comes up. */
  #held: string | null = null;

  /** 3, or 6 with a second SID. */
  readonly voices = $derived(this.song?.secondSid ? 6 : 3);
  readonly orderlists = $derived(this.song?.tunes[this.tune]?.voices.map(orders) ?? [[], [], []]);
  readonly patterns = $derived(this.orderlists.map((o, v) => patternAt(o, this.entries[v]!)));
  readonly rows = $derived(Math.max(1, ...this.patterns.map((p) => (p === null ? 0 : (this.song?.patterns[p]?.length ?? 0)))));
  readonly playing = $derived(sound.owner === this && sound.playing);

  constructor(model: editor.ITextModel) {
    this.model = model;
    this.#read();
    model.onDidChangeContent(() => this.#read());
  }

  #read(): void {
    try {
      const s = ask<SongShown>({ ask: "readSong", text: this.#text });
      this.song = s;
      this.problem = null;
      this.tune = Math.min(this.tune, s.tunes.length - 1);
      this.instrument = Math.min(Math.max(1, this.instrument), s.instruments.length);
      this.effect = Math.min(this.effect, Math.max(0, s.effects.length - 1));
      this.entries = this.entries.map((e, v) => Math.min(e, Math.max(0, (s.tunes[this.tune]?.voices[v] ? orders(s.tunes[this.tune]!.voices[v]!).length : 1) - 1)));
      this.row = Math.min(this.row, this.rows - 1);
    } catch (e) {
      this.song = null;
      this.problem = e instanceof EngineError ? e : new EngineError({ text: String(e) });
    }
  }

  get #text(): string {
    return this.model.getValue(1);
  }

  get text(): string {
    return this.#text;
  }

  /** Puts a change into the text, as one step to undo. false: it wasn't possible, and the person was told why. */
  edit(edit: { op: string } & Record<string, unknown>, quiet = false): boolean {
    let c: Change | null;
    try {
      c = ask<Change | null>({ ask: "editSong", text: this.#text, edit });
    } catch (e) {
      if (!quiet) void dialogs.tell(t.tracker, (e as Error).message);
      return false;
    }
    if (c) this.change(c);
    return true;
  }

  /** Like `edit`, but a mistake is given back instead of told: for fields that show it beside them. */
  try(edit: { op: string } & Record<string, unknown>): string | null {
    try {
      const c = ask<Change | null>({ ask: "editSong", text: this.#text, edit });
      if (c) this.change(c);
      return null;
    } catch (e) {
      return (e as Error).message;
    }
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

  // --- the cursor

  /** The pattern under the cursor, and its rows. */
  get here(): { pattern: number; rows: string[] } | null {
    const p = this.patterns[this.voice];
    const rows = p === null || p === undefined ? undefined : this.song?.patterns[p];
    return rows ? { pattern: p!, rows } : null;
  }

  move(rows: number, keepMark = false): void {
    if (keepMark && this.mark === null) this.mark = this.row;
    if (!keepMark) this.mark = null;
    this.row = Math.max(0, Math.min(this.rows - 1, this.row + rows));
  }

  moveColumn(by: number): void {
    this.mark = null;
    let c = this.voice * COLUMNS + this.column + by;
    c = (c + 3 * COLUMNS) % (3 * COLUMNS);
    [this.voice, this.column] = [Math.floor(c / COLUMNS), c % COLUMNS];
  }

  goTo(voice: number, row: number, column = this.column): void {
    this.mark = null;
    [this.voice, this.row, this.column] = [voice, Math.max(0, Math.min(this.rows - 1, row)), column];
  }

  /** The rows that are chosen: those of the mark, or the one under the cursor. */
  get chosen(): [number, number] {
    const n = this.here?.rows.length ?? 0;
    const [a, b] = this.mark === null ? [this.row, this.row] : [Math.min(this.mark, this.row), Math.max(this.mark, this.row)];
    return [Math.min(a, n - 1), Math.min(b, n - 1)];
  }

  /** Another entry of the voice's orderlist; only those with a pattern. */
  showEntry(voice: number, entry: number): void {
    const all = this.orderlists[voice] ?? [];
    if (entry < 0 || entry >= all.length) return;
    const e = [...this.entries];
    e[voice] = entry;
    this.entries = e;
    this.row = Math.min(this.row, this.rows - 1);
  }

  /** All voices to the next or the previous pattern of their orderlists. */
  nextEntries(by: number): void {
    this.entries = this.entries.map((e, v) => {
      const all = this.orderlists[v] ?? [];
      for (let i = e + by; i >= 0 && i < all.length; i += by) if (all[i]!.kind === "pattern") return i;
      return e;
    });
    this.row = Math.min(this.row, this.rows - 1);
  }

  // --- typing into patterns

  #setRows(pattern: number, rows: string[]): boolean {
    return this.edit({ op: "pattern", index: pattern, rows });
  }

  #put(f: (row: string) => string, advance: number): void {
    const h = this.here;
    if (!h || this.row >= h.rows.length) return;
    const rows = [...h.rows];
    rows[this.row] = f(rows[this.row]!);
    if (this.#setRows(h.pattern, rows)) this.move(advance);
  }

  /** A note from C of the octave: into the row, and heard while the key `code` is held. */
  note(fromC: number, code?: string): void {
    if (code) this.#held = code;
    const n = Math.min(NOTES - 1, options.octave * 12 + fromC);
    const ins = this.instrument.toString(16).toUpperCase().padStart(2, "0");
    this.#put((r) => {
      const [, i, cmd] = parts(r);
      return join([noteName(n), i === ".." ? ins : i, cmd]);
    }, options.step);
    this.jam(n);
  }

  keyOff(): void {
    this.#put((r) => join([OFF, "..", parts(r)[2]]), options.step);
  }

  /** +++: the gate on again, without a new note. */
  keyOn(): void {
    this.#put((r) => join([GATE, "..", parts(r)[2]]), options.step);
  }

  digit(d: string): void {
    if (this.column === 0) return;
    const col = this.column;
    this.#put((r) => putDigit(r, col, d), 0);
    // The last digit of a part: on to the next row.
    if (col === 2 || col === 5) this.move(options.step);
    else this.column++;
    if (col === 2) this.column = 1;
    if (col === 5) this.column = 3;
  }

  /** Delete: the chosen rows' part under the cursor becomes empty. */
  clear(): void {
    const h = this.here;
    if (!h) return;
    const [a, b] = this.chosen;
    const rows = h.rows.map((r, i) => (i >= a && i <= b ? (this.mark === null ? clearColumn(r, this.column) : EMPTY) : r));
    if (this.#setRows(h.pattern, rows) && this.mark === null) this.move(options.step);
  }

  /** An empty row at the cursor; the last one falls away. */
  insertRow(): void {
    const h = this.here;
    if (!h || this.row >= h.rows.length) return;
    const rows = [...h.rows];
    rows.splice(this.row, 0, EMPTY);
    rows.pop();
    this.#setRows(h.pattern, rows);
  }

  /** The row at the cursor goes; an empty one comes at the end. */
  deleteRow(): void {
    const h = this.here;
    if (!h || this.row >= h.rows.length) return;
    const rows = [...h.rows];
    rows.splice(this.row, 1);
    rows.push(EMPTY);
    this.#setRows(h.pattern, rows);
  }

  /** The chosen rows' notes, or the whole pattern's without a mark, by semitones. */
  transpose(by: number): void {
    const h = this.here;
    if (!h) return;
    const [a, b] = this.mark === null ? [0, h.rows.length - 1] : this.chosen;
    const rows = [...h.rows.slice(0, a), ...transpose(h.rows.slice(a, b + 1), by), ...h.rows.slice(b + 1)];
    this.#setRows(h.pattern, rows);
  }

  copy(): void {
    const h = this.here;
    if (!h) return;
    const [a, b] = this.chosen;
    copied = h.rows.slice(a, b + 1);
  }

  cut(): void {
    this.copy();
    const h = this.here;
    if (!h) return;
    const [a, b] = this.chosen;
    this.#setRows(
      h.pattern,
      h.rows.map((r, i) => (i >= a && i <= b ? EMPTY : r)),
    );
    this.mark = null;
  }

  get canPaste(): boolean {
    return !!copied && !!this.here;
  }

  /** The copied rows from the cursor on, as far as the pattern goes. */
  paste(): void {
    const h = this.here;
    if (!h || !copied) return;
    const rows = [...h.rows];
    copied.forEach((r, i) => {
      if (this.row + i < rows.length) rows[this.row + i] = r;
    });
    if (this.#setRows(h.pattern, rows)) this.move(Math.min(copied.length, rows.length - 1 - this.row));
  }

  selectAll(): void {
    const h = this.here;
    if (!h) return;
    this.mark = 0;
    this.row = h.rows.length - 1;
  }

  // --- patterns, tunes, instruments

  setLength(rows: number): void {
    const h = this.here;
    if (!h) return;
    const n = Math.max(1, Math.min(256, rows));
    const now = h.rows.slice(0, n);
    while (now.length < n) now.push(EMPTY);
    this.#setRows(h.pattern, now);
  }

  setTune(change: Partial<TuneShown>): string | null {
    const tune = this.song?.tunes[this.tune];
    if (!tune) return null;
    return this.try({ op: "tune", index: this.tune, value: { ...tune, ...change } });
  }

  /** "6": frames for each row; "4 4 6": a groove, the rows take them in turn. */
  setTempo(text: string): string | null {
    const values = text.trim().split(/[\s,]+/).map(Number);
    if (!values.length || values.some((v) => !Number.isInteger(v) || v < 1 || v > 255)) return t.tempoWrong;
    return this.setTune({ tempo: values[0]!, groove: values.length > 1 ? values : [] });
  }

  setOrders(voice: number, text: string): string | null {
    const tune = this.song?.tunes[this.tune];
    if (!tune) return null;
    const voices = [...tune.voices];
    voices[voice] = text;
    return this.setTune({ voices });
  }

  /** A new empty pattern, as long as the one shown, takes the place of the voice's entry, or comes after it. */
  newPattern(copy: boolean): void {
    const s = this.song;
    if (!s) return;
    const h = this.here;
    const index = s.patterns.length;
    if (!this.edit({ op: "addPattern", copy: copy && h ? h.pattern : null, rows: h?.rows.length ?? 32 })) return;
    const all = [...(this.orderlists[this.voice] ?? [])];
    const at = this.entries[this.voice]!;
    const next: Order = { kind: "pattern", n: index };
    // Into the orderlist after the entry shown, before a loop at the end.
    const place = all.length && all[at] ? at + 1 : all.length;
    all.splice(place, 0, next);
    for (const o of all) if (o.kind === "loop" && o.n >= place) o.n++;
    const problem = this.setOrders(this.voice, ordersText(all));
    if (problem) void dialogs.tell(t.tracker, problem);
    else this.showEntry(this.voice, place);
  }

  /** The pattern of the entry leaves the orderlist; if no tune plays it any more, it leaves the song. */
  removeEntry(): void {
    const all = [...(this.orderlists[this.voice] ?? [])];
    const at = this.entries[this.voice]!;
    const o = all[at];
    if (!o || all.filter((x) => x.kind === "pattern").length < 2) return;
    all.splice(at, 1);
    for (const x of all) if (x.kind === "loop" && x.n > at) x.n--;
    const problem = this.setOrders(this.voice, ordersText(all));
    if (problem) {
      void dialogs.tell(t.tracker, problem);
      return;
    }
    if (o.kind === "pattern") this.edit({ op: "removePattern", index: o.n }, true);
    this.showEntry(this.voice, Math.max(0, at - 1));
  }

  newTune(copy: boolean): void {
    const n = this.song?.tunes.length ?? 0;
    if (this.edit({ op: "addTune", copy: copy ? this.tune : null })) [this.tune, this.entries] = [n, [0, 0, 0, 0, 0, 0]];
  }

  removeTune(): void {
    if (this.edit({ op: "removeTune", index: this.tune })) [this.tune, this.entries] = [Math.max(0, this.tune - 1), [0, 0, 0, 0, 0, 0]];
  }

  chooseTune(i: number): void {
    [this.tune, this.entries, this.row] = [i, [0, 0, 0, 0, 0, 0], 0];
  }

  setInstrument(change: Partial<InstrumentShown>): string | null {
    const i = this.song?.instruments[this.instrument - 1];
    if (!i) return null;
    return this.try({ op: "instrument", index: this.instrument - 1, value: { ...i, ...change } });
  }

  newInstrument(copy: boolean): void {
    const n = this.song?.instruments.length ?? 0;
    if (this.edit({ op: "addInstrument", copy: copy ? this.instrument - 1 : null })) this.instrument = n + 1;
  }

  /** An instrument of the library; with `demo` also a pattern that shows it, which the orderlists don't play yet. */
  newPresetInstrument(preset: LibrarySound, demo: boolean): void {
    const n = this.song?.instruments.length ?? 0;
    if (this.edit({ op: "addInstrument", copy: null, preset, demo })) this.instrument = n + 1;
  }

  /** The library's demo of an instrument, before it is added. */
  async listen(preset: LibrarySound): Promise<void> {
    sound.owner = `preset:${preset}`;
    await sound.run(api.music.play(ask<string>({ ask: "presetSong", sound: preset }), 0, null));
  }

  removeInstrument(): void {
    if (this.edit({ op: "removeInstrument", index: this.instrument - 1 })) this.instrument = Math.max(1, this.instrument - 1);
  }

  chooseInstrument(by: number): void {
    const n = this.song?.instruments.length ?? 1;
    this.instrument = Math.max(1, Math.min(n, this.instrument + by));
  }

  setSong(change: Partial<Pick<SongShown, "title" | "author" | "released" | "model" | "video" | "speed" | "secondSid" | "hardRestart">>): string | null {
    const s = this.song;
    if (!s) return null;
    const { title, author, released, model, video, speed, secondSid, hardRestart } = { ...s, ...change };
    return this.try({ op: "song", title, author, released, model, video, speed, secondSid, hardRestart });
  }

  // --- sound effects

  newEffect(preset: Preset): void {
    const n = this.song?.effects.length ?? 0;
    if (this.edit({ op: "addEffect", preset })) [this.effect, this.view] = [n, "effects"];
  }

  /** The effect, changed a little; each time another way. */
  mutateEffect(amount = 0.3): void {
    if (!this.song?.effects.length) return;
    if (this.edit({ op: "mutateEffect", index: this.effect, seed: seed(), amount })) this.playEffect();
  }

  /** A new effect from a preset, changed much. */
  randomEffect(): void {
    const n = this.song?.effects.length ?? 0;
    if (this.edit({ op: "randomEffect", seed: seed() })) {
      [this.effect, this.view] = [n, "effects"];
      this.playEffect();
    }
  }

  removeEffect(): void {
    if (this.edit({ op: "removeEffect", index: this.effect })) this.effect = Math.max(0, this.effect - 1);
  }

  setEffect(change: Partial<EffectShown>): string | null {
    const e = this.song?.effects[this.effect];
    if (!e) return null;
    return this.try({ op: "effect", index: this.effect, value: { ...e, ...change } });
  }

  // --- sound

  async play(fromHere: boolean): Promise<void> {
    sound.owner = this;
    await sound.run(api.music.play(this.#text, this.tune, fromHere ? this.entries.slice(0, this.voices) : null));
  }

  async stop(): Promise<void> {
    await sound.stop();
  }

  /** A note to try the instrument; it sounds until `release`. */
  jam(note: number, instrument = this.instrument, voice = this.voice): void {
    if (this.playing) return;
    sound.owner = this;
    void sound.run(api.music.jam(this.#text, note, instrument, voice));
  }

  release(): void {
    if (this.playing) return;
    void sound.run(api.music.release());
  }

  /** A key of the PC's keyboard went down: if it is a piano key, its note sounds while it is held. */
  hold(code: string, fromC: number): void {
    this.#held = code;
    this.jam(Math.min(NOTES - 1, options.octave * 12 + fromC));
  }

  up(code: string): void {
    if (this.#held !== code) return;
    this.#held = null;
    this.release();
  }

  playEffect(): void {
    if (!this.song?.effects.length) return;
    sound.owner = this;
    void sound.run(api.music.effect(this.#text, this.effect + 1));
  }

  toggleMute(voice: number, solo = false): void {
    const bit = 1 << voice;
    const all = (1 << this.voices) - 1;
    this.mute = solo ? (this.mute === (all & ~bit) ? 0 : all & ~bit) : this.mute ^ bit;
    void sound.run(api.music.mute(this.mute));
  }

  /** From the MIDI keyboard: into the pattern like a key of the PC. */
  midi(n: MidiNote): void {
    const note = n.key - 12;
    if (note < 0 || note >= NOTES) return;
    if (n.velocity === 0) {
      this.release();
      return;
    }
    if (this.view === "tracker" && this.column === 0 && this.here) {
      const keep = options.octave;
      options.octave = 0;
      this.note(note);
      options.octave = keep;
    } else this.jam(note);
  }

  /** This song gets the MIDI keyboard's notes while it is in front. */
  focus(): void {
    midiTarget = this;
  }

  /** While a tune plays: where the voices are; the cursor follows them. */
  follow(): void {
    const s = sound.status;
    if (!this.playing || !options.follow || !s || s.tune !== this.tune) return;
    const e = this.entries.map((x, v) => s.positions[v]?.entry ?? x);
    if (e.some((x, v) => x !== this.entries[v])) this.entries = e;
    const p = s.positions[this.voice];
    if (p && p.row !== this.row) this.row = p.row;
  }

  /** Another tracker's song in place of this one, as one step to undo. */
  async import(): Promise<void> {
    const file = await open({ title: t.importSong, filters: [{ name: t.songFiles, extensions: ["sng", "sf2", "ct"] }] });
    if (file) await this.importFile(file);
  }
  async importFile(file: string): Promise<void> {
    try {
      const { text, report } = await api.music.import(file);
      this.model.pushStackElement();
      this.model.pushEditOperations([], [{ range: this.model.getFullModelRange(), text }], () => null);
      this.model.pushStackElement();
      [this.tune, this.entries, this.row, this.instrument, this.effect] = [0, [0, 0, 0, 0, 0, 0], 0, 1, 0];
      if (report.length) await dialogs.tell(t.importSong, t.importReport(report));
    } catch (e) {
      await dialogs.tell(t.importSong, `${file}: ${e}`);
    }
  }

  /** As a SID file, a program, a WAV file of the tune that is shown, or a GoatTracker song. */
  async export(): Promise<void> {
    const name = (this.model.uri.path.split("/").pop() ?? "music").replace(/\.song\.ron$/, "");
    const file = await save({
      title: t.exportSong,
      defaultPath: `${name}.sid`,
      filters: [
        { name: t.songFormats.sid, extensions: ["sid"] },
        { name: t.songFormats.prg, extensions: ["prg"] },
        { name: t.songFormats.wav, extensions: ["wav"] },
        { name: t.songFormats.sng, extensions: ["sng"] },
      ],
    });
    if (file) await this.exportTo(file);
  }
  async exportTo(file: string): Promise<void> {
    try {
      const report = await api.music.export(this.#text, file, this.tune);
      if (report.length) await dialogs.tell(t.exportSong, t.exportReport(report));
    } catch (e) {
      await dialogs.tell(t.exportSong, String(e));
    }
  }
}

// The commands of the Rust side (src-tauri/src/commands.rs) and their types.
import type { Change } from "./sprites.svelte";
import { Channel, invoke } from "@tauri-apps/api/core";

/** An example of the gallery: a complete project. */
export interface ExampleInfo {
  name: string;
  group: "basics" | "effects" | "ui";
  title: string;
  about: string;
  /** 1 easy, 2 harder, 3 for those who know the C64 well. */
  level: number;
  /** What VICE shows: a PNG in base64. */
  picture: string;
}

export interface Template {
  name: string;
  about: string;
  /** A PNG in base64. */
  picture: string;
}

export interface Environment {
  /** The SDK in use: Setup's choice, else the one that came with the IDE. */
  sdk: string | null;
  sdkProblem: string | null;
  /** The SDK that came with the IDE, if it did, and the release it was taken from. */
  sdkOwn: string | null;
  sdkRelease: string | null;
  compiler: boolean;
  /** Microsoft's C++ build tools, which build scripts need on Windows. */
  buildTools: boolean;
  vice: { path: string; version: [number, number] } | null;
  viceOk: boolean;
  templates: Template[];
  problem: string | null;
}

export interface Config {
  sdk: string | null;
  vice: string | null;
  projects: string | null;
  recent: string[];
  courses: string | null;
  /** "en" or "de"; null: Windows' language. */
  language: string | null;
  /** The IDE opens the last project when it starts. */
  openLast: boolean;
  editor: EditorSettings;
}

/** Tools > Options > Text Editor. */
export interface EditorSettings {
  /** null: Cascadia Code, or what Windows has instead. */
  font: string | null;
  fontSize: number;
  tabSize: number;
  insertSpaces: boolean;
  /** A file that is indented otherwise keeps its way. */
  adaptive: boolean;
  wordWrap: boolean;
  lineNumbers: boolean;
  whitespace: boolean;
  /** A small picture of the whole file beside the scroll bar. */
  map: boolean;
  /** A line at this column; 0: none. */
  guide: number;
}

/** What Find in Files looks for. */
export interface Query {
  text: string;
  matchCase: boolean;
  wholeWord: boolean;
  regex: boolean;
  /** "*.rs;*.s", "!*.ron"; "": all. */
  types: string;
  /** For Replace in Files: what takes each match's place. */
  replace: string | null;
}
/** Lines and columns as the editor counts them, from 1. */
export interface Hit {
  line: number;
  column: number;
  endLine: number;
  endColumn: number;
  /** The line where the match begins. */
  text: string;
  replacement: string | null;
}
export interface Found {
  /** By the tool host's path. */
  files: { file: string; hits: Hit[] }[];
  searched: number;
  /** There were too many: the rest is left out. */
  more: boolean;
}
export type LookIn = "project" | "sdk" | "documents";

export interface LessonEntry {
  id: string;
  title: string;
  minutes: number;
  done: boolean;
  exercise: boolean;
}

export interface Badge {
  name: string;
  why: string;
  earned: boolean;
}

export interface Proposal {
  id: string;
  lesson: string;
  summary: string;
  files: { path: string; base: string | null }[];
}

export interface Library {
  folder: string;
  courses: { id: string; title: string; about: string; badge: string; lessons: LessonEntry[] }[];
  states: { id: string; done: number; lessons: number }[];
  badges: Badge[];
  next: { lesson: string; step: number } | null;
  problems: string[];
  proposals: Proposal[];
}

export type Ask = "choice" | "value" | "line";

export interface StepShown {
  title: string;
  html: string;
  kind: "text" | "program" | "quiz" | "exercise";
  ask: Ask | null;
  question: string | null;
  choices: string[];
  code: string | null;
}

export interface LessonDone {
  seen: number[];
  quizzes: Record<string, { tries: number; right: boolean }>;
  failed: number;
  passed: boolean;
}

export interface Lesson {
  id: string;
  title: string;
  course: string;
  courseTitle: string;
  minutes: number;
  requires: string[];
  steps: StepShown[];
  done: LessonDone;
  hints: string[];
  hintCount: number;
  previous: string | null;
  next: string | null;
}

export interface Checked {
  lesson: string;
  passed: boolean;
  outcomes: { ok: boolean; message: string }[];
  hints: string[];
  badges: string[];
}

export interface Entry {
  name: string;
  path: string;
  modified: number;
  children: Entry[] | null;
  /** In the folder `build`: made by a build, gone after Build > Clean. */
  output: boolean;
}

export interface Unsaved {
  path: string;
  text: string;
  base: string;
}

export interface Opened {
  name: string;
  dir: string;
  hostDir: string;
  tree: Entry[];
  lost: Unsaved[];
  /** The project's SDK, if it is another folder than Setup's. */
  sdk: { project: string; setup: string } | null;
}

export interface Text {
  text: string;
  base: string;
}

export type Level = "error" | "warning" | "note";

export interface Place {
  file: string;
  line: number;
  column: number;
  endLine: number;
  endColumn: number;
}

export interface Diagnostic {
  level: Level;
  message: string;
  code: string | null;
  rendered: string;
  place: Place | null;
}

export interface Memory {
  start: number;
  fileEnd: number;
  end: number;
  limit: number;
  high: number;
  zeroPage: number;
  zeroPageSize: number;
  parts: { name: string; size: number }[];
  symbols: { name: string; address: number; size: number }[];
  problem: string | null;
}

export interface Built {
  name: string;
  prg: string;
  d64: string | null;
  /** The disks for drives 9 to 11, if the project has some. */
  drives?: { drive: number; d64: string }[];
  elf: string;
  memory: Memory;
  milliseconds: number;
}

export interface Plan {
  areas: { kind: "program" | "variables" | "free" | "stack" | "graphics" | "system"; from: number; to: number; name: string }[];
  shapes: number;
  problems: string[];
}

export type BuildEvent = { event: "log"; text: string } | ({ event: "diagnostic" } & Diagnostic);

/** The same as `Kind` in crates/cc-debug/src/types.rs, and so on. */
export type Access = "execute" | "read" | "write" | "both";
export type BreakKind =
  | { kind: "line"; file: string; line: number }
  | { kind: "address"; address: number }
  | { kind: "memory"; what: string; access: Access }
  | { kind: "raster"; line: number };
export type Hits = { rule: "always" } | { rule: "equal" | "from" | "every"; n: number };
export type Breakpoint = BreakKind & { id: number; enabled: boolean; condition: string; hits: Hits };

export interface Bound {
  id: number;
  line: number | null;
  addresses: number[];
  problem: string | null;
  count: number;
}

export interface Registers {
  pc: number;
  a: number;
  x: number;
  y: number;
  sp: number;
  flags: number;
  line: number;
  cycle: number;
}

export interface StackFrame {
  name: string;
  address: number;
  file: string | null;
  line: number;
  ours: boolean;
  guess: boolean;
}

export interface Stopped {
  reason: "step" | "breakpoint" | "pause" | "crash";
  breakpoints: number[];
  text: string;
  registers: Registers;
  frames: StackFrame[];
  frame: number;
}

export type Notice = { event: "running" } | ({ event: "stopped" } & Stopped) | { event: "breakpoints"; all: Bound[] } | { event: "ended"; text: string };

export interface Shown {
  name: string;
  path: string;
  kind: string;
  value: string;
  expandable: boolean;
  address: number | null;
  missing: boolean;
}

export interface CodeLine {
  address: number;
  bytes: number[];
  text: string;
  label: string | null;
  file: string | null;
  line: number;
}

export type Bank = "cpu" | "ram" | "rom" | "io";

/** What the C64 that is debugged can do besides memory. */
export interface Abilities {
  breakpoints: boolean;
  steps: boolean;
  registers: boolean;
  banks: boolean;
  history: boolean;
  screen: boolean;
}

/** Where the debugger goes. */
export type Target = { kind: "ide" } | { kind: "vice"; address: string } | { kind: "ultimate"; address: string; password: string; launch: boolean };

export interface ChipRow {
  address: number;
  value: number;
  name: string;
  meaning: string;
}

export interface Chip {
  name: string;
  base: number;
  note: string | null;
  rows: ChipRow[];
}

export interface SpriteShown {
  number: number;
  on: boolean;
  x: number;
  y: number;
  pointer: number;
  address: number;
  colour: number;
  multicolour: boolean;
  wide: boolean;
  high: boolean;
  behind: boolean;
  bytes: number[];
}

export interface Graphics {
  bank: number;
  screen: number;
  characters: number;
  bitmap: boolean;
  multicolour: boolean;
  mode: string;
  border: number;
  background: [number, number, number, number];
  spriteMulticolours: [number, number];
  sprites: SpriteShown[];
  characterBytes: number[];
  rom: boolean;
  text: number[];
  colours: number[];
  note: string | null;
}

export interface Executed {
  registers: Registers;
  cycle: number;
  bytes: number[];
  text: string;
  label: string | null;
  file: string | null;
  line: number;
}

export interface Screen {
  width: number;
  height: number;
  inner: [number, number, number, number];
  dots: number[];
}

export interface UnitShown {
  name: string;
  producer: string;
  version: number;
  readable: boolean;
  lines: boolean;
  code: boolean;
  ours: boolean;
}

export interface Missing {
  what: string;
  effect: string;
  request: string;
}

export interface Modules {
  units: UnitShown[];
  lines: number;
  missing: Missing[];
}
export type Step = "into" | "over" | "out";
export type RegisterName = "pc" | "a" | "x" | "y" | "sp" | "flags";
/** Only the person's own code; into interrupts. */
export type DebugOptions = [boolean, boolean];

/** Ours, or the 16 colours of one of VICE's palettes. */
export type PaletteName = "colodore" | "pepto" | { colors: [number, number, number][] };
/** A palette file of VICE: its name without `.vpl`, the name it gives itself, red, green and blue of each colour. */
export interface VicePalette {
  file: string;
  name: string;
  colors: [number, number, number][];
}
export type PictureFormat =
  | "koala"
  | "advancedArtStudio"
  | "artStudio"
  | "doodle"
  | "amica"
  | "fliGraph"
  | "afli"
  | "raw"
  | "petscii"
  | "petsciiRust"
  | "viewer"
  | "png";
export type PictureOpened = { change: Change | null } | { photo: { width: number; height: number } };
export type Dither = "none" | "bayer2" | "bayer4" | "bayer8" | "checker" | "floydSteinberg" | "atkinson";
export interface ConvertSettings {
  target: "hires" | "multicolor" | "petscii" | "fli" | "afli" | "ifli" | "characters" | "multicolorCharacters" | "ecm";
  fit: "fill" | "whole" | "stretch";
  brightness: number;
  contrast: number;
  saturation: number;
  dither: Dither;
  strength: number;
  /** null: the one that suits best. */
  background: number | null;
  lower: boolean;
}

/** Where a voice is: the entry of its orderlist, the pattern and the row. */
export interface MusicPosition {
  entry: number | null;
  pattern: number;
  row: number;
}
/** What is heard now. */
export interface MusicStatus {
  /** The tune that plays, from 0. */
  tune: number | null;
  /** For each voice: 3, or 6 with a second SID. */
  positions: (MusicPosition | null)[];
  /** Cycles of the player in a frame: the last, over the last 50 frames, and the most since the tune began. */
  raster: { last: number; average: number; peak: number };
  /** The SID's 25 registers, and the second SID's 25 after them. */
  registers: number[];
  /** For each voice. */
  envelopes: number[];
  effect: boolean;
  mute: number;
  /** How often the player was called in the last frame: more than 1 is multispeed. */
  calls: number;
  /** The last 20 ms of sound. */
  scope: number[];
  /** Bytes of the player, and of the song. */
  size: [number, number];
  error: string | null;
}
/** A SID file's header. */
export interface SidShown {
  rsid: boolean;
  version: number;
  name: string;
  author: string;
  released: string;
  load: number;
  end: number;
  init: number;
  play: number;
  tunes: number;
  /** From 0. */
  start: number;
  video: "Pal" | "Ntsc" | null;
  model: "Mos6581" | "Mos8580" | null;
  timer: boolean[];
  secondSid: number;
  thirdSid: number;
  problem: string | null;
}
export type Technique =
  | "hardRestart"
  | "testBit"
  | "arpeggio"
  | "vibrato"
  | "slide"
  | "pulseSweep"
  | "filterSweep"
  | "drum"
  | "ringModulation"
  | "sync"
  | "combinedWaves"
  | "multispeed"
  | "samples";
/** What a tune's player was seen doing. */
export interface Analysis {
  frames: number;
  /** Calls of the player in a frame. */
  speed: number;
  /** Notes begun in each voice, and frames in which it sounded. */
  notes: [number, number, number];
  sounding: [number, number, number];
  found: { kind: Technique; voices: [number, number, number]; unit: "notes" | "frames"; of: [number, number, number] }[];
  filterTypes: number[];
  waveforms: number[];
}
export interface MidiNote {
  /** MIDI's number: 60 is middle C. */
  key: number;
  /** 0: the key came up. */
  velocity: number;
}

function channel<T>(on: (message: T) => void): Channel<T> {
  const c = new Channel<T>();
  c.onmessage = on;
  return c;
}

/** Tools > Connect Claude: the MCP server and what Claude needs to start it. */
export interface McpServer {
  path: string;
  claudeCode: string;
  claudeDesktop: string;
}

export const api = {
  environment: () => invoke<Environment>("environment"),
  mcpServer: () => invoke<McpServer>("mcp_server"),
  languageSet: (code: string) => invoke<void>("language_set", { code }),
  config: () => invoke<Config>("config_get"),
  learn: {
    library: () => invoke<Library>("learn_library"),
    lesson: (id: string) => invoke<Lesson>("learn_lesson", { id }),
    see: (id: string, step: number) => invoke<void>("learn_see", { id, step }),
    answer: (id: string, step: number, given: string) => invoke<{ right: boolean; why: string }>("learn_answer", { id, step, given }),
    exercise: (id: string) => invoke<string>("learn_exercise", { id }),
    program: (id: string, step: number) => invoke<string>("learn_program", { id, step }),
    projectLesson: () => invoke<string | null>("learn_project_lesson"),
    check: (built: Built) => invoke<Checked>("learn_check", { built }),
    proposal: (id: string) => invoke<{ path: string; now: string; proposed: string }[]>("learn_proposal", { id }),
    decide: (id: string, accept: boolean) => invoke<void>("learn_decide", { id, accept }),
  },
  setConfig: (config: Config) => invoke<Config>("config_set", { config }),
  installCompiler: (on: (e: BuildEvent) => void) => invoke<void>("install_compiler", { on: channel(on) }),
  installVice: (on: (e: BuildEvent) => void) => invoke<string>("install_vice", { on: channel(on) }),
  installBuildTools: (on: (e: BuildEvent) => void) => invoke<void>("install_build_tools", { on: channel(on) }),
  /** The manual or the hardware reference, as a page in the browser. */
  helpShow: (book: "manual" | "hardware") => invoke<void>("help_show", { book }),
  /** A Markdown file as HTML, with its pictures inside; `file` is its place on the disk. */
  markdownHtml: (file: string, text: string) => invoke<string>("markdown_html", { file, text }),
  /** A link to the web, in the browser. */
  linkOpen: (url: string) => invoke<void>("link_open", { url }),
  /** rustdoc's pages of the SDK, built by the tool host, in the browser. */
  sdkReference: (on: (e: BuildEvent) => void) => invoke<void>("sdk_reference", { on: channel(on) }),
  sdkGuide: () => invoke<void>("sdk_guide"),
  createProject: (parent: string, name: string, template: string) => invoke<string>("project_create", { parent, name, template }),
  examples: () => invoke<ExampleInfo[]>("examples_list"),
  createExample: (parent: string, name: string, example: string) => invoke<string>("project_create_example", { parent, name, example }),
  openProject: (dir: string) => invoke<Opened>("project_open", { dir }),
  useSdk: () => invoke<void>("project_use_sdk"),
  closeProject: () => invoke<void>("project_close"),
  tree: () => invoke<Entry[]>("project_tree"),
  read: (path: string) => invoke<Text>("file_read", { path }),
  readOutside: (path: string) => invoke<Text>("file_read_outside", { path }),
  /** null: another program has changed the file; nothing was written. */
  write: (path: string, contents: string, base: string | null) => invoke<string | null>("file_write", { path, contents, base }),
  changed: (files: [string, string][]) => invoke<string[]>("file_changed", { files }),
  create: (path: string, folder: boolean) => invoke<void>("entry_create", { path, folder }),
  /** A file without sprites, and what the program needs to use it. */
  newSprites: (path: string) => invoke<void>("assets_new", { path }),
  /** Makes the Rust code from the files in `assets`. true: it has changed. */
  generate: () => invoke<boolean>("assets_generate"),
  /** Changed sprites into the program that runs. How many shapes? null: it must be built again. */
  live: () => invoke<number | null>("assets_live"),
  /** What changes in the text, and the first new sprite. */
  importSprites: (contents: string, after: number, file: string) => invoke<[Change | null, number]>("sprites_import", { contents, after, file }),
  exportSprites: (contents: string, sprite: number, file: string) => invoke<void>("sprites_export", { contents, sprite, file }),
  importTiles: (contents: string, map: number, file: string) => invoke<Change | null>("tiles_import", { contents, map, file }),
  exportTiles: (contents: string, part: "characters" | "map", map: number, file: string) => invoke<void>("tiles_export", { contents, part, map, file }),
  /** The C64's own characters, from VICE: 4096 bytes. null: VICE isn't there. */
  characterRom: () => invoke<number[] | null>("character_rom"),
  vicePalettes: () => invoke<VicePalette[]>("vice_palettes"),
  /** A file of another program: a picture's new text, or a photo that the window converts next. */
  openPicture: (contents: string, file: string) => invoke<PictureOpened>("picture_open", { contents, file }),
  /** The picture itself becomes the photo, to convert it into another mode. */
  pictureAsPhoto: (contents: string, palette: PaletteName) => invoke<PictureOpened>("picture_as_photo", { contents, palette }),
  /** The photo, at most so big: width and height (2 bytes each), then RGBA. */
  photo: (width: number, height: number) => invoke<ArrayBuffer>("picture_photo", { width, height }),
  /** The text of the converted photo. null: a newer question came meanwhile. */
  convert: (settings: ConvertSettings, palette: PaletteName) => invoke<string | null>("picture_convert", { settings, palette }),
  takePhoto: (contents: string, settings: ConvertSettings, palette: PaletteName) => invoke<Change | null>("picture_take", { contents, settings, palette }),
  forgetPhoto: () => invoke<void>("picture_forget"),
  exportPicture: (contents: string, format: PictureFormat, palette: PaletteName, file: string) => invoke<void>("picture_export", { contents, format, palette, file }),
  /** A part of the picture: left, top, right and bottom dot. PNG, or the C64's bytes of its fields. */
  exportPicturePart: (contents: string, format: PictureFormat, palette: PaletteName, file: string, area: [number, number, number, number]) =>
    invoke<void>("picture_export_part", { contents, format, palette, file, area }),
  /** A picture to trace: width and height (2 bytes each), then RGBA. */
  pictureReference: (file: string, palette: PaletteName) => invoke<ArrayBuffer>("picture_reference", { file, palette }),
  plan: (built: Built) => invoke<Plan>("memory_plan", { built }),
  rename: (from: string, to: string) => invoke<void>("entry_rename", { from, to }),
  remove: (path: string) => invoke<void>("entry_delete", { path }),
  keepUnsaved: (unsaved: Unsaved) => invoke<void>("unsaved_keep", { unsaved }),
  forgetUnsaved: (path: string) => invoke<void>("unsaved_forget", { path }),
  build: (on: (e: BuildEvent) => void) => invoke<Built>("build", { on: channel(on) }),
  run: (built: Built) => invoke<void>("run", { built }),
  /** Build > Clean: the project's compiled code and its folder `build`; the SDK stays compiled. */
  clean: (on: (e: BuildEvent) => void) => invoke<void>("clean", { on: channel(on) }),
  /** A program or disk of the project in VICE, without its symbols. */
  programRun: (path: string) => invoke<void>("program_run", { path }),
  /** A file chosen in Windows Explorer, or a folder opened: the project's path, or a whole one. */
  reveal: (path: string) => invoke<void>("reveal", { path }),
  /** `documents`: the editor's texts by the tool host's path; they count instead of the disk's. */
  findInFiles: (query: Query, lookIn: LookIn, documents: [string, string][]) => invoke<Found>("find_in_files", { find: { query, lookIn, documents } }),
  /** What the window keeps for the project in its folder `.clockcycle`. */
  projectState: {
    load: (name: "debug" | "bookmarks") => invoke<unknown>("project_state_load", { name }),
    save: (name: "debug" | "bookmarks", value: unknown) => invoke<void>("project_state_save", { name, value }),
  },
  cancel: () => invoke<void>("cancel"),
  startLanguage: (on: (message: string | null) => void) => invoke<{ cargoConfig: string }>("language_start", { on: channel(on) }),
  sendLanguage: (message: string) => invoke<void>("language_send", { message }),
  stopLanguage: () => invoke<void>("language_stop"),
  music: {
    /** A tune from 0; `from`: the entry of each voice's orderlist to begin with. */
    play: (song: string, tune: number, from: number[] | null) => invoke<void>("music_play", { song, tune, from }),
    stop: () => invoke<void>("music_stop"),
    jam: (song: string, note: number, instrument: number, voice: number) => invoke<void>("music_jam", { song, note, instrument, voice }),
    release: () => invoke<void>("music_release"),
    effect: (song: string, effect: number) => invoke<void>("music_effect", { song, effect }),
    mute: (voices: number) => invoke<void>("music_mute", { voices }),
    status: () => invoke<MusicStatus>("music_status"),
    /** By the file's extension: .sid, .prg, .wav or .sng. What didn't come over. */
    export: (song: string, file: string, tune: number) => invoke<string[]>("music_export", { song, file, tune }),
    import: (file: string) => invoke<{ text: string; report: string[] }>("music_import", { file }),
    readSid: (file: string) => invoke<SidShown>("sid_read", { file }),
    playSid: (file: string, tune: number) => invoke<void>("sid_play", { file, tune }),
    analyseSid: (file: string, tune: number, seconds: number) => invoke<Analysis>("sid_analyse", { file, tune, seconds }),
    exportSid: (file: string, tune: number, seconds: number, to: string) => invoke<void>("sid_export", { file, tune, seconds, to }),
    midiInputs: () => invoke<string[]>("midi_inputs"),
    midiOpen: (name: string | null, on: (n: MidiNote) => void) => invoke<void>("midi_open", { name, on: channel(on) }),
  },
  debug: {
    load: () => invoke<unknown>("project_state_load", { name: "debug" }),
    save: (value: unknown) => invoke<void>("project_state_save", { name: "debug", value }),
    start: (built: Built, stop: boolean, breakpoints: Breakpoint[], options: DebugOptions, on: (n: Notice) => void) =>
      invoke<Bound[]>("debug_start", { built, stop, breakpoints, options, on: channel(on) }),
    attach: (built: Built, breakpoints: Breakpoint[], options: DebugOptions, on: (n: Notice) => void) =>
      invoke<Bound[]>("debug_attach", { built, breakpoints, options, on: channel(on) }),
    connect: (built: Built, choice: Target, breakpoints: Breakpoint[], options: DebugOptions, on: (n: Notice) => void) =>
      invoke<Bound[]>("debug_connect", { built, choice, breakpoints, options, on: channel(on) }),
    abilities: () => invoke<Abilities>("debug_abilities"),
    chips: () => invoke<Chip[]>("debug_chips"),
    graphics: () => invoke<Graphics>("debug_graphics"),
    history: (count: number) => invoke<Executed[]>("debug_history", { count }),
    screen: () => invoke<Screen>("debug_screen"),
    saveScreen: (file: string, palette: PaletteName) => invoke<void>("debug_save_screen", { file, palette }),
    modules: () => invoke<Modules>("debug_modules"),
    end: (close: boolean) => invoke<void>("debug_end", { close }),
    breakpoints: (breakpoints: Breakpoint[]) => invoke<Bound[]>("debug_breakpoints", { breakpoints }),
    options: (options: DebugOptions) => invoke<void>("debug_options", { options }),
    resume: () => invoke<void>("debug_resume"),
    pause: () => invoke<void>("debug_pause"),
    step: (step: Step, instruction: boolean) => invoke<void>("debug_step", { step, instruction }),
    runTo: (place: BreakKind) => invoke<void>("debug_run_to", { place }),
    /** The function's variables, why there are none, and the static ones. */
    variables: (frame: number) => invoke<[Shown[], string | null, Shown[]]>("debug_variables", { frame }),
    children: (path: string, frame: number) => invoke<Shown[]>("debug_children", { path, frame }),
    evaluate: (text: string, frame: number) => invoke<Shown>("debug_evaluate", { text, frame }),
    assign: (path: string, value: string, frame: number) => invoke<Shown>("debug_assign", { path, value, frame }),
    register: (register: RegisterName, value: string) => invoke<void>("debug_register", { register, value }),
    read: (bank: Bank, first: number, count: number) => invoke<number[]>("debug_read", { bank, first, count }),
    write: (bank: Bank, first: number, data: number[]) => invoke<void>("debug_write", { bank, first, data }),
    address: (text: string, frame: number) => invoke<number>("debug_address", { text, frame }),
    code: (around: number, before: number, count: number) => invoke<CodeLine[]>("debug_code", { around, before, count }),
  },
};

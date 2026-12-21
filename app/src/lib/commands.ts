// Everything the IDE can do, once: the menus, the toolbar and the shortcuts are made from this.
// The order of the menus and the keys are those of Visual Studio.
import { getVersion } from "@tauri-apps/api/app";
import { save } from "@tauri-apps/plugin-dialog";
import { api } from "./api";
import { bookmarks } from "./bookmarks.svelte";
import { debug } from "./debug.svelte";
import { dialogs } from "./dialog.svelte";
import { finder } from "./find.svelte";
import { baseName } from "./format";
import { ide } from "./ide.svelte";
import { language } from "./language.svelte";
import { learn } from "./learn.svelte";
import type { Command, Item, Submenu } from "./menu";
import { trail } from "./navigation.svelte";
import { shared, SpriteDesigner, type Join, type Tool, type Turn } from "./sprites.svelte";
import { options, TileDesigner, type MapTool } from "./tiles.svelte";
import { lineBackgrounds, options as po, palette, PATTERNS, PictureDesigner, type Pattern, type PictureTool } from "./picture.svelte";
import { chooseMidi, MusicDesigner, options as mo, PRESETS, INSTRUMENTS, sound } from "./music.svelte";
import { t } from "./strings";

const m = t.menu;
const open = () => !!ide.project && ide.page === "main";
const file = () => open() && !!ide.active && ide.code !== "front" && !ide.player?.front;
/** The sprite editor or the map editor, if it is in front. */
const designer = () => (file() && ide.active!.designing ? ide.active!.designer : null);
const sprites = () => {
  const d = designer();
  return d instanceof SpriteDesigner ? d : null;
};
const tiles = () => {
  const d = designer();
  return d instanceof TileDesigner ? d : null;
};
const pictures = () => {
  const d = designer();
  return d instanceof PictureDesigner ? d : null;
};
const songs = () => {
  const d = designer();
  return d instanceof MusicDesigner ? d : null;
};
const text = () => file() && !ide.active!.designing && !ide.active!.reading;
/** A Markdown file, as a page or as text. */
const markdown = () => file() && !!ide.active!.page;
const own = () => text() && ide.active!.path !== null;
const idle = () => open() && !ide.busy;
const still = () => idle() && !debug.on;
/** Help opens in the browser, as Visual Studio's does. */
const help = (book: "manual" | "hardware") => api.helpShow(book).catch((e) => dialogs.tell(t.help, e));

/** Tools > Connect Claude: what to give Claude Code or Claude Desktop, to copy. */
async function connectClaude(): Promise<void> {
  try {
    const s = await api.mcpServer();
    const buttons = [
      { id: "code", label: t.copyClaudeCode },
      { id: "desktop", label: t.copyClaudeDesktop },
      { id: "close", label: t.close },
    ];
    // It stays open: the person may want both.
    for (let copied = ""; ; ) {
      const a = await dialogs.ask(t.connectClaude, t.connectClaudeText(s.path) + copied, buttons);
      if (a !== "code" && a !== "desktop") return;
      await navigator.clipboard.writeText(a === "code" ? s.claudeCode : s.claudeDesktop);
      copied = `\n\n${a === "code" ? t.copiedClaudeCode : t.copiedClaudeDesktop}`;
    }
  } catch (e) {
    await dialogs.tell(t.connectClaude, e);
  }
}
const debugging = () => open() && debug.on;
const stopped = () => open() && debug.isStopped;
/** An Ultimate can't go step by step. */
const steps = () => stopped() && debug.abilities.steps;
/** Where a breakpoint can be. */
const place = () => open() && (ide.code === "front" ? ide.address !== null : text());
const moreTabs = () => open() && ide.tabs.length + (ide.code === "closed" ? 0 : 1) > 1;
/** F8 goes through Find Results while they are shown below, else through the errors. */
const resultsShown = () => open() && ide.view.panels && ide.panel === "find" && !!finder.results?.entries.length;
/** The line of the text in front, for bookmarks. */
function lineHere(): { file: string; line: number } | null {
  const h = text() ? ide.here() : null;
  return h?.kind === "line" ? h : null;
}
async function goToBookmark(step: 1 | -1): Promise<void> {
  const b = bookmarks.next(step, lineHere());
  if (b) await ide.showLine(b.file, b.line);
}
async function clearBookmarks(): Promise<void> {
  const answer = await dialogs.ask(t.bookmarkWindow, t.clearBookmarksAsk, [{ id: "yes", label: t.clearBookmarksButton, danger: true }]);
  if (answer === "yes") bookmarks.clear();
}

function step(how: "into" | "over" | "out"): void {
  // Like Visual Studio: the first step starts the program.
  if (debug.on) void debug.step(how);
  else void ide.build("step");
}

async function toggleBreakpoint(): Promise<void> {
  const here = ide.here();
  if (here) await debug.toggle(here);
}

function breakpointHere() {
  const here = ide.here();
  if (here?.kind === "line") return debug.at(here.file, here.line);
  return here?.kind === "address" ? debug.atAddress(here.address) : undefined;
}

/** Something that Monaco does. */
function inEditor(label: string, action: string, more: Partial<Command> = {}): Command {
  return {
    label,
    enabled: text,
    run: () => {
      ide.editor?.focus();
      ide.editor?.trigger("menu", action, null);
    },
    ...more,
  };
}

/** F8 and Shift+F8: the next line of Find Results while they are shown, else the next error in the text. */
function location(label: string, step: 1 | -1, action: string, key: string): Command {
  const inText = inEditor(label, action, { keys: [key] });
  return {
    ...inText,
    enabled: () => resultsShown() || text(),
    run: () => (resultsShown() ? finder.next(step) : inText.run()),
  };
}

/** What a command does while a picture is in front; in the other editors it does nothing. */
function onPicture(c: Command, run: (d: PictureDesigner) => unknown, enabled: (d: PictureDesigner) => boolean): Command {
  return {
    ...c,
    enabled: () => {
      const d = designer();
      return d instanceof PictureDesigner ? enabled(d) : d ? false : c.enabled!();
    },
    run: () => {
      const d = designer();
      return d instanceof PictureDesigner ? run(d) : d ? undefined : c.run();
    },
  };
}

/** For songs, when the tracker is in front. */
function music(label: string, run: (d: MusicDesigner) => unknown, more: Partial<Command> & { icon?: string } = {}): Command {
  return { label, ownKeys: true, enabled: () => !!songs()?.song, run: () => run(songs()!), ...more };
}
/** Only in the tracker's patterns. */
const inPatterns = () => !!songs()?.song && songs()!.view === "tracker";
const mute = (v: number) =>
  music(m.muteVoice(v + 1), (d) => d.toggleMute(v), { keys: [`ctrl+${v + 1}`], icon: `voice${v + 1}`, checked: () => !!((songs()?.mute ?? 0) & (1 << v)) });
const u = {
  play: music(m.playTune, (d) => d.play(false), { keys: [" "], icon: "run", enabled: () => !!songs()?.song && !songs()!.playing }),
  playHere: music(m.playFromHere, (d) => d.play(true), { keys: ["shift+ "], icon: "runOnly", enabled: () => inPatterns() && !songs()!.playing }),
  stop: music(m.stopMusic, (d) => d.stop(), { keys: ["escape", " "], icon: "stop", enabled: () => !!songs()?.song && (songs()!.playing || !!sound.status?.effect) }),
  follow: music(m.follow, () => (mo.follow = !mo.follow), { keys: ["scrolllock"], icon: "follow", checked: () => mo.follow }),
  octaveUp: music(m.octaveUp, () => (mo.octave = Math.min(7, mo.octave + 1)), { keys: ["*", "shift+*"], icon: "octaveUp", enabled: () => !!songs()?.song && mo.octave < 7 }),
  octaveDown: music(m.octaveDown, () => (mo.octave = Math.max(0, mo.octave - 1)), { keys: ["/", "shift+/"], icon: "octaveDown", enabled: () => !!songs()?.song && mo.octave > 0 }),
  nextInstrument: music(m.nextInstrument, (d) => d.chooseInstrument(1), { keys: ["+", "shift++"] }),
  previousInstrument: music(m.previousInstrument, (d) => d.chooseInstrument(-1), { keys: ["-"] }),
  up: music(m.transposeUp, (d) => d.transpose(1), { keys: ["ctrl+arrowup"], icon: "transposeUp", enabled: inPatterns }),
  down: music(m.transposeDown, (d) => d.transpose(-1), { keys: ["ctrl+arrowdown"], icon: "transposeDown", enabled: inPatterns }),
  octaveHigher: music(m.octaveHigher, (d) => d.transpose(12), { keys: ["ctrl+shift+arrowup"], enabled: inPatterns }),
  octaveLower: music(m.octaveLower, (d) => d.transpose(-12), { keys: ["ctrl+shift+arrowdown"], enabled: inPatterns }),
  insertRow: music(m.insertRow, (d) => d.insertRow(), { keys: ["insert"], icon: "insertRow", enabled: inPatterns }),
  deleteRow: music(m.deleteRow, (d) => d.deleteRow(), { keys: ["shift+delete"], icon: "deleteRow", enabled: inPatterns }),
  clear: music(m.clearCell, (d) => d.clear(), { keys: ["delete"], enabled: inPatterns }),
  nextPattern: music(m.nextPattern, (d) => d.nextEntries(1), { keys: ["ctrl+pagedown"], enabled: inPatterns }),
  previousPattern: music(m.previousPattern, (d) => d.nextEntries(-1), { keys: ["ctrl+pageup"], enabled: inPatterns }),
  newPattern: music(m.newPattern, (d) => d.newPattern(false), { enabled: inPatterns }),
  copyPattern: music(m.copyPattern, (d) => d.newPattern(true), { enabled: inPatterns }),
  removeEntry: music(m.removeEntry, (d) => d.removeEntry(), { enabled: inPatterns }),
  newTune: music(m.newTune, (d) => d.newTune(false)),
  copyTune: music(m.copyTune, (d) => d.newTune(true)),
  removeTune: music(m.removeTune, (d) => d.removeTune(), { enabled: () => (songs()?.song?.tunes.length ?? 0) > 1 }),
  newInstrument: music(m.newInstrument, (d) => d.newInstrument(false)),
  copyInstrument: music(m.copyInstrument, (d) => d.newInstrument(true)),
  removeInstrument: music(m.removeInstrument, (d) => d.removeInstrument(), { enabled: () => (songs()?.song?.instruments.length ?? 0) > 1 }),
  tracker: music(m.trackerView, (d) => (d.view = "tracker"), { keys: ["ctrl+alt+1"], checked: () => songs()?.view === "tracker" }),
  effects: music(m.effectsView, (d) => (d.view = "effects"), { keys: ["ctrl+alt+2"], checked: () => songs()?.view === "effects" }),
  playEffect: music(m.playEffect, (d) => d.playEffect(), { keys: ["ctrl+enter"], icon: "play", enabled: () => !!songs()?.song?.effects.length }),
  removeEffect: music(m.removeEffect, (d) => d.removeEffect(), { enabled: () => !!songs()?.song?.effects.length }),
  mute1: mute(0),
  mute2: mute(1),
  mute3: mute(2),
  importSong: music(m.importSong, (d) => d.import(), { enabled: () => !!songs() }),
  exportSong: music(m.exportSong, (d) => d.export()),
  songFormats: { label: m.songFormats, run: () => dialogs.show(t.formatsTitle, t.formatsText, t.formatsTable) },
  mutateEffect: music(m.mutateEffect, (d) => d.mutateEffect(), { keys: ["ctrl+shift+m"], enabled: () => !!songs()?.song?.effects.length }),
  randomEffect: music(m.randomEffect, (d) => d.randomEffect()),
} satisfies Record<string, Command>;

/** What a command does while a song is in front. */
function onSong(c: Command, run: (d: MusicDesigner) => unknown, enabled: (d: MusicDesigner) => boolean): Command {
  return {
    ...c,
    enabled: () => {
      const d = designer();
      return d instanceof MusicDesigner ? enabled(d) : c.enabled!();
    },
    run: () => {
      const d = designer();
      return d instanceof MusicDesigner ? run(d) : c.run();
    },
  };
}

/** For sprites, when their editor is in front. Its keys are its own: they are for drawing, not for typing. */
function sprite(label: string, run: (d: SpriteDesigner) => unknown, more: Partial<Command> & { icon?: string } = {}): Command {
  return { label, ownKeys: true, enabled: () => !!sprites()?.now, run: () => run(sprites()!), ...more };
}
const tool = (label: string, id: Tool, key: string): Command => sprite(label, (d) => ((d.staging = false), (shared.tool = id)), { keys: [key], icon: id, checked: () => shared.tool === id });
const turn = (label: string, id: Turn, key: string, icon?: string): Command => sprite(label, (d) => d.turn(id), { keys: [key], ...(icon && { icon }) });
const joined = (label: string, id: Join): Command => sprite(label, (d) => (d.cancelMove(), shared.change({ join: id })), { checked: () => shared.options.join === id });
/** Two of the multicolour inks change places. */
const swapInks = (k: number, a: number, b: number): Command => ({
  ...sprite(m.swapInks[k - 1]!, (d) => d.swapInks(a, b)),
  enabled: () => !!sprites()?.now && sprites()!.multi,
});
const rotateInto = (n: number): Command => sprite(m.rotateInto(n), (d) => d.rotateFrames(n));

/** Cut and Select All for sprites: the other editors have theirs. */
function onSprites(c: Command, run: (d: SpriteDesigner) => unknown, enabled: (d: SpriteDesigner) => boolean): Command {
  return {
    ...c,
    enabled: () => {
      const d = designer();
      return d instanceof SpriteDesigner ? enabled(d) : c.enabled!();
    },
    run: () => {
      const d = designer();
      return d instanceof SpriteDesigner ? run(d) : c.run();
    },
  };
}

/** Undo and the like mean something in both editors. */
function both(c: Command, run: (d: NonNullable<ReturnType<typeof designer>>) => unknown, enabled: (d: NonNullable<ReturnType<typeof designer>>) => boolean): Command {
  return {
    ...c,
    enabled: () => {
      const d = designer();
      return d ? enabled(d) : c.enabled!();
    },
    run: () => {
      const d = designer();
      return d ? run(d) : c.run();
    },
  };
}

/** For pictures, when their editor is in front. */
function image(label: string, run: (d: PictureDesigner) => unknown, more: Partial<Command> & { icon?: string } = {}): Command {
  return { label, ownKeys: true, enabled: () => !!pictures()?.picture, run: () => run(pictures()!), ...more };
}
const imageTool = (label: string, id: PictureTool, key: string, icon: string = id, enabled?: () => boolean): Command =>
  image(label, (d) => (d.dropBrush(), (po.tool = id)), { keys: [key], icon, checked: () => po.tool === id && !pictures()?.brush, ...(enabled ? { enabled } : {}) });
const bitmap = () => !!pictures()?.picture && !pictures()!.petscii;
/** A layer over the picture's own is drawn on. */
const upperLayer = () => bitmap() && pictures()!.active > 0;
const zoom = (by: number) => (po.zoom = Math.max(1, Math.min(8, po.zoom + by)));
const penSize = (n: number): Command => image(m.penSize[n - 1]!, () => (po.pen = n), { enabled: bitmap, checked: () => po.pen === n });
const pattern = (id: Pattern): Command => image(m.patterns[id], () => (po.pattern = id), { enabled: bitmap, checked: () => po.pattern === id });
const move = (label: string, x: number, y: number, fields: boolean, key: string): Command => image(label, (d) => d.shift(x, y, fields), { keys: [key] });
/** A selection is there to work with. */
const selected = () => !!pictures()?.brush && !!pictures()?.selection;
const p = {
  pencil: imageTool(m.pencil, "pencil", "p"),
  line: imageTool(m.line, "line", "l"),
  curve: imageTool(m.curve, "curve", "u", "curve", bitmap),
  rectangle: imageTool(m.rectangle, "rectangle", "r"),
  box: imageTool(m.box, "box", "b"),
  ellipse: imageTool(m.ellipse, "ellipse", "e"),
  disc: imageTool(m.disc, "disc", "d"),
  polygon: imageTool(m.polygon, "polygon", "o", "polygon", bitmap),
  filledPolygon: imageTool(m.filledPolygon, "filledPolygon", "shift+o", "filledPolygon", bitmap),
  fill: imageTool(m.fill, "fill", "f"),
  gradient: imageTool(m.gradient, "gradient", "shift+f", "gradient", bitmap),
  spray: imageTool(m.airbrush, "spray", "a"),
  lines: imageTool(m.lineBackground, "lines", "k", "lines", () => !!pictures()?.picture && lineBackgrounds(pictures()!.mode)),
  picker: imageTool(m.pickColor, "picker", "i"),
  select: imageTool(m.selection, "select", "s"),
  across: image(m.mirrorAcross, () => (po.across = !po.across), { keys: ["m"], icon: "mirror", checked: () => po.across }),
  down: image(m.mirrorDown, () => (po.down = !po.down), { keys: ["shift+m"], icon: "mirrorDown", checked: () => po.down }),
  wrap: image(m.withoutSeams, () => (po.wrap = !po.wrap), { keys: ["w"], icon: "wrap", checked: () => po.wrap }),
  stencil: image(m.protectColor, (d) => d.toggleStencil(), { keys: ["shift+s"], icon: "stencil", enabled: bitmap, checked: () => !!pictures() && po.stencil.includes(pictures()!.paper) }),
  noStencil: image(m.noStencil, () => (po.stencil = []), { enabled: () => po.stencil.length > 0 }),
  bigger: image(m.brushBigger, (d) => d.scaleBrush(2), { keys: ["]"], enabled: () => !!pictures()?.brush }),
  smaller: image(m.brushSmaller, (d) => d.scaleBrush(0.5), { keys: ["["], enabled: () => !!pictures()?.brush }),
  magnifier: image(m.magnifier, () => (po.magnifier = !po.magnifier), { keys: ["z"], icon: "magnifier", checked: () => po.magnifier }),
  flipH: image(m.flipH, (d) => d.turn("flipHorizontally"), { keys: ["h"], icon: "flipH" }),
  flipV: image(m.flipV, (d) => d.turn("flipVertically"), { keys: ["v"], icon: "flipV" }),
  quarter: image(m.quarterBrush, (d) => d.turn("quarter"), { keys: ["t"], icon: "quarter", enabled: () => !!pictures()?.brush }),
  clear: image(m.clearImage, (d) => d.clear(), { keys: ["delete"], icon: "clear" }),
  replaceColor: image(m.replaceColor, (d) => d.replaceColor(), { enabled: bitmap }),
  exportSelection: image(m.exportSelection, (d) => d.exportSelection(), { enabled: selected }),
  text: image(m.textBrush, (d) => d.text(), { keys: ["shift+t"], icon: "text" }),
  dotLeft: move(m.moveDot.left, -1, 0, false, "ctrl+arrowleft"),
  dotRight: move(m.moveDot.right, 1, 0, false, "ctrl+arrowright"),
  dotUp: move(m.moveDot.up, 0, -1, false, "ctrl+arrowup"),
  dotDown: move(m.moveDot.down, 0, 1, false, "ctrl+arrowdown"),
  fieldLeft: move(m.moveField.left, -1, 0, true, "ctrl+shift+arrowleft"),
  fieldRight: move(m.moveField.right, 1, 0, true, "ctrl+shift+arrowright"),
  fieldUp: move(m.moveField.up, 0, -1, true, "ctrl+shift+arrowup"),
  fieldDown: move(m.moveField.down, 0, 1, true, "ctrl+shift+arrowdown"),
  pen1: penSize(1),
  pen2: penSize(2),
  pen3: penSize(3),
  pen4: penSize(4),
  pen5: penSize(5),
  round: image(m.roundPen, () => (po.round = !po.round), { enabled: bitmap, checked: () => po.round }),
  openReference: image(m.openReference, (d) => d.openReference()),
  showReference: image(m.showReference, (d) => (d.showReference = !d.showReference), { enabled: () => !!pictures()?.reference, checked: () => !!pictures()?.reference && pictures()!.showReference }),
  removeReference: image(m.removeReference, (d) => d.removeReference(), { enabled: () => !!pictures()?.reference }),
  fix: image(m.fixColors, (d) => d.fix(), { keys: ["ctrl+shift+f"], icon: "fix", enabled: () => !!pictures()?.picture?.clashes.length }),
  clashes: image(m.showClashes, () => (po.clashes = !po.clashes), { keys: ["c"], icon: "clash", checked: () => po.clashes }),
  grid: image(m.grid, () => (po.grid = !po.grid), { keys: ["g"], icon: "grid", checked: () => po.grid }),
  zoomIn: image(m.zoomIn, () => zoom(1), { keys: ["ctrl+="], icon: "zoomIn", enabled: () => !!pictures()?.picture && po.zoom < 8 }),
  zoomOut: image(m.zoomOut, () => zoom(-1), { keys: ["ctrl+-"], icon: "zoomOut", enabled: () => !!pictures()?.picture && po.zoom > 1 }),
  import: image(m.importPicture, (d) => d.import(), { enabled: () => !!pictures() }),
  export: image(m.exportPicture, (d) => d.export()),
  convert: image(m.convertPicture, (d) => d.convertSelf()),
  newLayer: image(m.newLayer, (d) => d.addLayer(), { keys: ["shift+n"], icon: "newLayer", enabled: () => bitmap() && pictures()!.mode !== "Ifli" }),
  deleteLayer: image(m.deleteLayer, (d) => d.deleteLayer(), { enabled: () => upperLayer() }),
  renameLayer: image(m.renameLayer, (d) => d.renameLayer(), { enabled: () => upperLayer() }),
  showLayer: image(m.showLayer, (d) => d.showLayer(d.active, !!d.layers[d.active]?.hidden), {
    enabled: () => upperLayer(),
    checked: () => !!pictures() && !pictures()!.layers[pictures()!.active]?.hidden,
  }),
  layerUp: image(m.moveLayerUp, (d) => d.moveLayer(1), { keys: ["ctrl+]"], enabled: () => upperLayer() && pictures()!.active < pictures()!.layers.length - 1 }),
  layerDown: image(m.moveLayerDown, (d) => d.moveLayer(-1), { keys: ["ctrl+["], enabled: () => upperLayer() && pictures()!.active > 1 }),
  mergeDown: image(m.mergeDown, (d) => d.mergeDown(), { keys: ["ctrl+e"], icon: "mergeDown", enabled: () => upperLayer() }),
  layerAbove: image(m.layerAbove, (d) => d.chooseLayer(d.active + 1), { keys: ["alt+]"], enabled: () => !!pictures() && pictures()!.active < pictures()!.layers.length - 1 }),
  layerBelow: image(m.layerBelow, (d) => d.chooseLayer(d.active - 1), { keys: ["alt+["], enabled: () => !!pictures() && pictures()!.active > 0 }),
} satisfies Record<string, Command>;

const s = {
  pencil: tool(m.pencil, "pencil", "p"),
  line: tool(m.line, "line", "l"),
  rectangle: tool(m.rectangle, "rectangle", "r"),
  box: tool(m.box, "box", "b"),
  ellipse: tool(m.ellipse, "ellipse", "e"),
  disc: tool(m.disc, "disc", "d"),
  fill: tool(m.fill, "fill", "f"),
  select: tool(m.selection, "select", "a"),
  across: sprite(m.mirrorAcross, () => shared.change({ across: !shared.options.across }), { keys: ["m"], icon: "mirror", checked: () => shared.options.across }),
  mirrorDown: sprite(m.mirrorDown, () => shared.change({ down: !shared.options.down }), { keys: ["shift+m"], icon: "mirrorDown", checked: () => shared.options.down }),
  every: sprite(m.allFrames, () => shared.change({ every: !shared.options.every }), { keys: ["shift+a"], icon: "allFrames", checked: () => shared.options.every }),
  flipH: turn(m.flipH, "flipHorizontally", "h", "flipH"),
  flipV: turn(m.flipV, "flipVertically", "v", "flipV"),
  quarter: turn(m.quarter, "quarter", "t", "quarter"),
  left: turn(m.left, "left", "ctrl+arrowleft"),
  right: turn(m.right, "right", "ctrl+arrowright"),
  up: turn(m.up, "up", "ctrl+arrowup"),
  down: turn(m.down, "down", "ctrl+arrowdown"),
  clear: sprite(m.clear, (d) => d.deleteSelection(), { keys: ["delete"], icon: "clear" }),
  clearSprite: sprite(m.clearSprite, (d) => d.clearSprite(), { keys: ["ctrl+delete"] }),
  invert: sprite(m.invert, (d) => d.invert(), { keys: ["i"], icon: "invert" }),
  swap12: swapInks(1, 1, 2),
  swap23: swapInks(2, 2, 3),
  swap13: swapInks(3, 1, 3),
  mirroredCopy: sprite(m.mirroredCopy, (d) => d.mirroredCopy()),
  rotate4: rotateInto(4),
  rotate8: rotateInto(8),
  rotate16: rotateInto(16),
  one: joined(m.oneSprite, "1x1"),
  twoWide: joined(m.twoWide, "2x1"),
  twoHigh: joined(m.twoHigh, "1x2"),
  four: joined(m.fourSprites, "2x2"),
  bytes: sprite(m.showBytes, () => shared.change({ bytes: !shared.options.bytes }), { keys: ["y"], icon: "bytes", checked: () => shared.options.bytes }),
  newSprite: sprite(m.newSprite, (d) => d.addSprite(false), { enabled: () => !!sprites()?.sheet }),
  copySprite: sprite(m.copySprite, (d) => d.addSprite(true)),
  removeSprite: sprite(m.removeSprite, (d) => d.removeSprite()),
  spriteUp: sprite(m.spriteUp, (d) => d.moveSprite(-1), { enabled: () => !!sprites()?.now && sprites()!.sprite > 0 }),
  spriteDown: sprite(m.spriteDown, (d) => d.moveSprite(1), { enabled: () => !!sprites()?.now && sprites()!.sprite < sprites()!.sheet!.sprites.length - 1 }),
  newFrame: sprite(m.newFrame, (d) => d.addFrame(true), { keys: ["insert"], icon: "newFrame" }),
  emptyFrame: sprite(m.emptyFrame, (d) => d.addFrame(false), { keys: ["shift+insert"] }),
  removeFrame: sprite(m.removeFrame, (d) => d.removeFrame(), { keys: ["shift+delete"], icon: "removeFrame" }),
  frameLeft: sprite(m.frameLeft, (d) => d.moveFrame(-1), { keys: ["<"], enabled: () => !!sprites()?.now && sprites()!.frame > 0 }),
  frameRight: sprite(m.frameRight, (d) => d.moveFrame(1), { keys: [">"], enabled: () => !!sprites()?.now && sprites()!.frame < sprites()!.now!.frames.length - 1 }),
  previousFrame: sprite(m.previousFrame, (d) => d.chooseFrame(-1), { keys: [","] }),
  nextFrame: sprite(m.nextFrame, (d) => d.chooseFrame(1), { keys: ["."] }),
  play: sprite(m.playAnimation, (d) => (d.playing = !d.playing), { keys: ["enter"], icon: "play", checked: () => !!sprites()?.playing }),
  onion: sprite(m.onion, () => shared.change({ onion: !shared.options.onion }), { keys: ["o"], icon: "onion", checked: () => shared.options.onion }),
  grid: sprite(m.grid, () => shared.change({ grid: !shared.options.grid }), { keys: ["g"], icon: "grid", checked: () => shared.options.grid }),
  stage: sprite(m.stage, (d) => (d.staging = !d.staging), { keys: ["s"], icon: "stage", checked: () => !!sprites()?.staging }),
  import: sprite(m.importSprites, (d) => d.import(), { enabled: () => !!sprites()?.sheet }),
  export: sprite(m.exportSprites, (d) => d.export()),
} satisfies Record<string, Command>;

/** For characters, tiles and maps, when their editor is in front. */
function world(label: string, run: (d: TileDesigner) => unknown, more: Partial<Command> & { icon?: string } = {}): Command {
  return { label, ownKeys: true, enabled: () => !!tiles()?.world, run: () => run(tiles()!), ...more };
}
const mapTool = (label: string, id: MapTool, key: string, icon = id): Command =>
  world(label, (d) => ((d.previewing = false), (options.tool = id)), { keys: [key], icon, checked: () => options.tool === id });
const w = {
  pencil: mapTool(m.pencil, "pencil", "p"),
  line: mapTool(m.line, "line", "l"),
  box: mapTool(m.box, "box", "b"),
  fill: mapTool(m.fill, "fill", "f"),
  random: mapTool(m.random, "random", "r"),
  objects: mapTool(m.objects, "objects", "o"),
  newCharacter: world(m.newCharacter, (d) => d.addCharacter(false)),
  copyCharacter: world(m.copyCharacter, (d) => d.addCharacter(true)),
  removeCharacter: world(m.removeCharacter, (d) => d.removeCharacter(), { enabled: () => (tiles()?.world?.characters.length ?? 0) > 1 }),
  newTile: world(m.newTile, (d) => d.addTile(false)),
  copyTile: world(m.copyTile, (d) => d.addTile(true)),
  removeTile: world(m.removeTile, (d) => d.removeTile(), { enabled: () => (tiles()?.world?.tiles.length ?? 0) > 1 }),
  tileSize: world(m.tileSize, (d) => d.tileSize()),
  newMap: world(m.newMap, (d) => d.addMap(false)),
  copyMap: world(m.copyMap, (d) => d.addMap(true)),
  removeMap: world(m.removeMap, (d) => d.removeMap(), { enabled: () => (tiles()?.world?.maps.length ?? 0) > 1 }),
  newKind: world(m.newKind, (d) => d.addKind()),
  removeObject: world(m.removeObject, (d) => d.removeObject(), { keys: ["delete"], enabled: () => tiles()?.thing !== null && !!tiles()?.world }),
  importCharacters: world(m.importCharacters, (d) => d.importCharacters()),
  exportCharacters: world(m.exportCharacters, (d) => d.export("characters")),
  exportMap: world(m.exportMap, (d) => d.export("map")),
  preview: world(m.previewScrolling, (d) => (d.previewing = !d.previewing), { keys: ["s"], icon: "preview", checked: () => !!tiles()?.previewing }),
  grid: world(m.grid, () => (options.grid = !options.grid), { keys: ["g"], icon: "grid", checked: () => options.grid }),
  zoomIn: world(m.zoomIn, () => (options.zoom = Math.min(6, options.zoom + 1)), { keys: ["ctrl+="], icon: "zoomIn", enabled: () => !!tiles()?.world && options.zoom < 6 }),
  zoomOut: world(m.zoomOut, () => (options.zoom = Math.max(1, options.zoom - 1)), { keys: ["ctrl+-"], icon: "zoomOut", enabled: () => !!tiles()?.world && options.zoom > 1 }),
} satisfies Record<string, Command>;

const c = {
  newProject: { label: m.newProject, keys: ["ctrl+shift+n"], icon: "newProject", enabled: () => ide.ready && !ide.busy, run: () => (ide.page = "new") },
  openProject: { label: m.openProject, keys: ["ctrl+shift+o"], icon: "open", enabled: () => ide.ready && !ide.busy, run: () => ide.chooseProject() },
  openSid: { label: m.openSid, run: () => ide.chooseSid() },
  close: {
    label: m.close,
    keys: ["ctrl+f4", "ctrl+w"],
    enabled: () => file() || (open() && ide.code === "front") || !!ide.player?.front,
    run: () => (ide.player?.front ? ide.closeSid() : ide.code === "front" ? ide.closeCode() : ide.closeTab(ide.active!)),
  },
  closeProject: { label: m.closeProject, enabled: open, run: () => ide.closeProject() },
  save: { label: m.save, keys: ["ctrl+s"], icon: "save", enabled: () => file() && ide.active!.path !== null && ide.active!.dirty, run: () => ide.save() },
  saveAll: { label: m.saveAll, keys: ["ctrl+shift+s"], icon: "saveAll", enabled: () => open() && ide.tabs.some((d) => d.dirty), run: () => ide.saveAll() },
  exit: { label: m.exit, keys: ["alt+f4"], ownKeys: true, run: () => ide.exit() },

  newSong: { label: m.newSong, enabled: open, run: () => ide.addAssets("song") },

  undo: both(inEditor(m.undo, "undo", { keys: ["ctrl+z"], ownKeys: true, icon: "undo", enabled: own }), (d) => d.undo(), () => true),
  redo: both(inEditor(m.redo, "redo", { keys: ["ctrl+y"], ownKeys: true, icon: "redo", enabled: own }), (d) => d.redo(), () => true),
  cut: onSprites(
    onSong(
      onPicture(inEditor(m.cut, "editor.action.clipboardCutAction", { keys: ["ctrl+x"], ownKeys: true, enabled: own }), (d) => d.cut(), (d) => !!d.brush && !!d.selection),
      (d) => d.cut(),
      (d) => !!d.here && d.view === "tracker",
    ),
    (d) => d.cut(),
    (d) => !!d.selection && !d.mixed,
  ),
  copy: both(
    inEditor(m.copy, "editor.action.clipboardCopyAction", { keys: ["ctrl+c"], ownKeys: true }),
    (d) => d.copy(),
    (d) => (d instanceof PictureDesigner ? !!d.brush : d instanceof MusicDesigner ? !!d.here && d.view === "tracker" : !!d.now),
  ),
  paste: both(inEditor(m.paste, "editor.action.clipboardPasteAction", { keys: ["ctrl+v"], ownKeys: true, enabled: own }), (d) => d.paste(), (d) => d.canPaste),
  selectAll: onSprites(
    onSong(
      onPicture(inEditor(m.selectAll, "editor.action.selectAll", { keys: ["ctrl+a"], ownKeys: true }), (d) => d.selectAll(), (d) => !!d.picture),
      (d) => d.selectAll(),
      (d) => !!d.here && d.view === "tracker",
    ),
    (d) => d.selectAll(),
    (d) => !!d.now && !d.staging,
  ),
  find: inEditor(m.find, "actions.find", { keys: ["ctrl+f"], icon: "find" }),
  replace: inEditor(m.replace, "editor.action.startFindReplaceAction", { keys: ["ctrl+h"], enabled: own }),
  findInFiles: { label: m.findInFiles, keys: ["ctrl+shift+f"], icon: "findInFiles", enabled: () => open() && !finder.busy, run: () => finder.show("find") },
  replaceInFiles: { label: m.replaceInFiles, keys: ["ctrl+shift+h"], enabled: () => open() && !finder.busy, run: () => finder.show("replace") },
  toggleBookmark: { label: m.toggleBookmark, keys: ["ctrl+k ctrl+k"], icon: "bookmark", enabled: text, run: () => (lineHere() ? bookmarks.toggle(lineHere()!.file, lineHere()!.line) : undefined) },
  previousBookmark: { label: m.previousBookmark, keys: ["ctrl+k ctrl+p"], icon: "previousBookmark", enabled: () => open() && !!bookmarks.all.length, run: () => goToBookmark(-1) },
  nextBookmark: { label: m.nextBookmark, keys: ["ctrl+k ctrl+n"], icon: "nextBookmark", enabled: () => open() && !!bookmarks.all.length, run: () => goToBookmark(1) },
  clearBookmarks: { label: m.clearBookmarks, keys: ["ctrl+k ctrl+l"], icon: "clearBookmarks", enabled: () => open() && !!bookmarks.all.length, run: clearBookmarks },
  goToLine: { label: m.goToLine, keys: ["ctrl+g"], enabled: text, run: () => ide.goToLine() },
  goToDefinition: inEditor(m.goToDefinition, "editor.action.revealDefinition", { keys: ["f12"] }),
  findReferences: inEditor(m.findReferences, "editor.action.goToReferences", { keys: ["shift+f12"] }),
  rename: inEditor(m.rename, "editor.action.rename", { keys: ["ctrl+r ctrl+r"], enabled: own }),
  format: inEditor(m.format, "editor.action.formatDocument", { keys: ["ctrl+k ctrl+d"], enabled: own }),
  comment: inEditor(m.comment, "editor.action.addCommentLine", { keys: ["ctrl+k ctrl+c"], icon: "comment", enabled: own }),
  uncomment: inEditor(m.uncomment, "editor.action.removeCommentLine", { keys: ["ctrl+k ctrl+u"], icon: "uncomment", enabled: own }),
  complete: inEditor(m.complete, "editor.action.triggerSuggest", { keys: ["ctrl+space"], ownKeys: true, enabled: own }),
  quickActions: inEditor(m.quickActions, "editor.action.quickFix", { keys: ["ctrl+."], enabled: own }),

  viewCode: { label: m.viewCode, keys: ["f7"], enabled: () => !!designer() || (markdown() && ide.active!.reading), run: () => (ide.active!.asCode = true) },
  viewPreview: { label: m.viewPreview, keys: ["shift+f7"], enabled: () => markdown() && !ide.active!.reading, run: () => (ide.active!.asCode = false) },
  viewDesigner: { label: m.viewDesigner, keys: ["shift+f7"], enabled: () => text() && !!ide.active!.designer, run: () => (ide.active!.asCode = false) },
  files: { label: m.files, keys: ["ctrl+alt+l"], enabled: open, run: () => ide.showFiles() },
  problems: { label: m.problems, enabled: open, run: () => ide.showPanel("problems") },
  output: { label: m.output, keys: ["ctrl+alt+o"], enabled: open, run: () => ide.showPanel("output") },
  findResults: { label: m.findResults, enabled: open, run: () => ide.showPanel("find") },
  bookmarkWindow: { label: m.bookmarkWindow, keys: ["ctrl+k ctrl+w"], enabled: open, run: () => ide.showPanel("bookmarks") },
  back: { label: m.back, keys: ["ctrl+-"], icon: "back", enabled: () => open() && trail.canBack, run: () => trail.back((s) => ide.goTo(s)) },
  forward: { label: m.forward, keys: ["ctrl+shift+-"], icon: "forward", enabled: () => open() && trail.canForward, run: () => trail.forward((s) => ide.goTo(s)) },
  map: { label: m.map, enabled: open, run: () => ide.showPanel("map") },
  size: { label: m.size, enabled: open, run: () => ide.showPanel("size") },
  nextProblem: location(m.nextProblem, 1, "editor.action.marker.nextInFiles", "f8"),
  previousProblem: location(m.previousProblem, -1, "editor.action.marker.prevInFiles", "shift+f8"),
  toolbar: { label: m.toolbar, checked: () => ide.view.toolbar, run: () => ide.changeView({ toolbar: !ide.view.toolbar }) },
  cycles: { label: m.cycles, checked: () => ide.view.cycles, run: () => ide.changeView({ cycles: !ide.view.cycles }) },
  lessons: { label: m.lessons, checked: () => ide.view.lessons, run: () => learn.toggle() },

  newFile: { label: m.newFile, keys: ["ctrl+shift+a", "ctrl+n"], icon: "newFile", enabled: open, run: () => ide.add(false) },
  newSprites: { label: m.newSprites, enabled: open, run: () => ide.addAssets("sprites") },
  newWorld: { label: m.newWorld, enabled: open, run: () => ide.addAssets("tiles") },
  newPicture: { label: m.newPicture, enabled: open, run: () => ide.addAssets("picture") },
  newFolder: { label: m.newFolder, enabled: open, run: () => ide.add(true) },
  settings: { label: m.settings, enabled: open, run: () => ide.open("project.toml") },
  cargo: { label: m.cargo, enabled: open, run: () => ide.open("Cargo.toml") },
  useSdk: { label: m.useSdk, enabled: () => open() && !!ide.project?.sdk, run: () => ide.useSdk() },

  build: { label: m.build, keys: ["ctrl+shift+b"], icon: "build", enabled: still, run: () => ide.build("nothing") },
  rebuild: { label: m.rebuild, keys: ["ctrl+alt+f7"], enabled: still, run: () => ide.rebuild() },
  clean: { label: m.clean, enabled: still, run: () => ide.clean() },
  /** Builds the exercise of a lesson and runs it in a VICE nobody sees. */
  checkExercise: { label: m.checkExercise, enabled: () => still() && !!learn.exercise, run: () => ide.build("check") },
  stop: { label: m.stop, keys: ["ctrl+cancel"], icon: "cancel", enabled: () => (open() && (ide.busy === "building" || ide.busy === "cleaning")) || ide.busy === "documenting", run: () => ide.cancel() },

  start: { label: m.start, keys: ["f5"], icon: "run", enabled: still, run: () => ide.build("debug") },
  resume: { label: m.resume, keys: ["f5"], icon: "run", enabled: stopped, run: () => debug.resume() },
  run: { label: m.run, keys: ["ctrl+f5"], icon: "runOnly", enabled: still, run: () => ide.build("run") },
  attach: { label: m.attach, keys: ["ctrl+alt+p"], enabled: () => still() && !!ide.built, run: () => ide.attach() },
  pause: { label: m.pause, keys: ["ctrl+alt+cancel", "ctrl+alt+pause"], icon: "pause", enabled: () => open() && debug.state === "running", run: () => debug.pause() },
  stopDebugging: { label: m.stopDebugging, keys: ["shift+f5"], icon: "stop", enabled: debugging, run: () => debug.end(true) },
  detach: { label: m.detach, enabled: debugging, run: () => debug.end(false) },
  restart: { label: m.restart, keys: ["ctrl+shift+f5"], icon: "restart", enabled: () => idle() && debug.on, run: () => ide.build("debug") },
  stepInto: { label: m.stepInto, keys: ["f11"], icon: "stepInto", enabled: () => steps() || still(), run: () => step("into") },
  stepOver: { label: m.stepOver, keys: ["f10"], icon: "stepOver", enabled: () => steps() || still(), run: () => step("over") },
  stepOut: { label: m.stepOut, keys: ["shift+f11"], icon: "stepOut", enabled: steps, run: () => debug.step("out") },
  runToCursor: {
    label: m.runToCursor,
    keys: ["ctrl+f10"],
    enabled: () => place() && ((stopped() && debug.abilities.breakpoints) || (still() && ide.code !== "front")),
    run: () => {
      const here = ide.here();
      if (here) void (debug.on ? debug.runTo(here) : ide.build(here));
    },
  },
  toggleBreakpoint: { label: m.toggleBreakpoint, keys: ["f9"], enabled: place, run: toggleBreakpoint },
  newBreakpoint: { label: m.newBreakpoint, enabled: open, run: () => ide.newBreakpoint() },
  switchBreakpoint: {
    label: m.switchBreakpoint,
    keys: ["ctrl+f9"],
    enabled: () => place() && !!breakpointHere(),
    run: () => {
      const b = breakpointHere();
      if (b) void debug.set({ ...b, enabled: !b.enabled });
    },
  },
  editBreakpoint: { label: m.editBreakpoint, enabled: () => place() && !!breakpointHere(), run: () => (debug.editing = breakpointHere() ?? null) },
  deleteBreakpoints: { label: m.deleteBreakpoints, keys: ["ctrl+shift+f9"], enabled: () => open() && !!debug.breakpoints.length, run: () => debug.removeAll() },
  onlyOurs: { label: m.onlyOurs, checked: () => debug.options.onlyOurs, run: () => debug.change({ onlyOurs: !debug.options.onlyOurs }) },
  interrupts: { label: m.interrupts, checked: () => debug.options.interrupts, run: () => debug.change({ interrupts: !debug.options.interrupts }) },
  breakpoints: { label: m.breakpoints, keys: ["ctrl+alt+b"], enabled: open, run: () => ide.showPanel("breakpoints") },
  stack: { label: m.stack, keys: ["ctrl+alt+c"], enabled: debugging, run: () => ide.showPanel("stack") },
  locals: { label: m.locals, keys: ["ctrl+alt+v l"], enabled: debugging, run: () => ide.showData("locals") },
  watch: { label: m.watch, keys: ["ctrl+alt+w 1"], enabled: debugging, run: () => ide.showData("watch") },
  registers: { label: m.registers, keys: ["ctrl+alt+g"], enabled: debugging, run: () => ide.showData("registers") },
  memory: { label: m.memory, keys: ["ctrl+alt+m 1"], enabled: debugging, run: () => ide.showData("memory") },
  disassembly: { label: m.disassembly, keys: ["ctrl+alt+d"], enabled: debugging, run: () => ide.showCode() },
  chips: { label: m.chips, enabled: debugging, run: () => ide.showData("chips") },
  history: { label: m.history, enabled: () => debugging() && debug.abilities.history, run: () => ide.showData("history") },
  graphics: { label: m.graphics, enabled: debugging, run: () => ide.showPanel("graphics") },
  modules: { label: m.modules, keys: ["ctrl+alt+u"], enabled: debugging, run: () => ide.showPanel("modules") },
  saveScreen: {
    label: m.saveScreen,
    enabled: () => stopped() && debug.abilities.screen,
    run: async () => {
      const file = await save({ defaultPath: "screen.png", filters: [{ name: "PNG", extensions: ["png"] }] });
      if (file) await api.debug.saveScreen(file, palette()).catch((e) => dialogs.tell(t.debugger, e));
    },
  },

  setup: { label: m.setup, enabled: () => ide.page !== "setup", run: () => (ide.page = "setup") },
  restartRust: { label: m.restartRust, enabled: open, run: () => language.restart() },
  connectClaude: { label: m.connectClaude, run: () => connectClaude() },
  options: { label: m.options, enabled: () => !!ide.config, run: () => (ide.options = true) },

  nextTab: { label: m.nextTab, keys: ["ctrl+tab"], enabled: moreTabs, run: () => ide.nextTab(1) },
  previousTab: { label: m.previousTab, keys: ["ctrl+shift+tab"], enabled: moreTabs, run: () => ide.nextTab(-1) },
  closeAll: { label: m.closeAll, enabled: file, run: () => ide.closeAll() },

  viewHelp: { label: m.viewHelp, keys: ["ctrl+f1"], run: () => help("manual") },
  hardware: { label: m.hardware, run: () => help("hardware") },
  sdkGuide: { label: m.sdkGuide, run: () => api.sdkGuide().catch((e) => dialogs.tell(m.sdkGuide.replace("&", ""), e)) },
  sdkReference: { label: m.sdkReference, enabled: () => !ide.busy, run: () => ide.reference() },
  courses: { label: m.courses, run: () => learn.showCourses() },
  about: { label: m.about, run: async () => dialogs.tell(t.app, t.aboutText(await getVersion())) },
} satisfies Record<string, Command>;

export const commands: Record<keyof typeof c, Command> = c;

/** With numbers to press, as Visual Studio does it. */
const numbered = (i: number, text: string) => (i < 9 ? `&${i + 1} ${text}` : text);

const recent: Submenu = {
  label: m.recent,
  items: () => {
    const all = ide.config?.recent ?? [];
    if (!all.length) return [{ label: m.none, enabled: () => false, run: () => {} }];
    return all.map((dir, i): Item => ({ label: numbered(i, `${baseName(dir)} (${dir})`), enabled: c.openProject.enabled, run: () => ide.openProject(dir) }));
  },
};

const openFiles = (): Item[] =>
  open() && ide.tabs.length ? ["-", ...ide.tabs.map((d, i): Item => ({ label: numbered(i, d.name), checked: () => ide.active === d && ide.code !== "front", run: () => ide.choose(d) }))] : [];

const debugWindows: Submenu = {
  label: m.windows,
  items: () => [c.breakpoints, "-", c.locals, c.watch, c.stack, c.modules, "-", c.memory, c.registers, c.disassembly, c.history, "-", c.chips, c.graphics],
};

const shift: Submenu = { label: m.shift, items: () => [s.left, s.right, s.up, s.down] };
const tools: Submenu = { label: m.spriteTool, items: () => [s.pencil, s.line, s.rectangle, s.box, s.ellipse, s.disc, s.fill, s.select] };
const mirroring: Submenu = { label: m.mirrorWhileDrawing, items: () => [s.across, s.mirrorDown] };
const animation: Submenu = {
  label: m.animation,
  items: () => [s.newFrame, s.emptyFrame, s.removeFrame, "-", s.previousFrame, s.nextFrame, s.frameLeft, s.frameRight, "-", s.play, s.onion, "-", rotation, s.mirroredCopy],
};
const rotation: Submenu = { label: m.rotateIntoFrames, items: () => [s.rotate4, s.rotate8, s.rotate16] };
const swapping: Submenu = { label: m.swapInksMenu, items: () => [s.swap12, s.swap23, s.swap13] };
const joining: Submenu = { label: m.joinedSprites, items: () => [s.one, s.twoWide, s.twoHigh, s.four] };
/** As Visual Studio has a menu for pictures while one is being drawn. */
const spriteMenu: Submenu = {
  label: m.spriteMenu,
  items: () => [
    ...[s.newSprite, s.copySprite, s.removeSprite, s.spriteUp, s.spriteDown, "-", s.import, s.export, "-", tools, mirroring, animation, "-"] as const,
    ...[s.flipH, s.flipV, s.quarter, shift, s.invert, swapping, s.every, "-", s.clear, s.clearSprite, "-", joining, s.stage, s.grid, s.bytes] as const,
  ],
};

const findAndReplace: Submenu = { label: m.findAndReplace, items: () => [c.find, c.replace, "-", c.findInFiles, c.replaceInFiles] };
const bookmarking: Submenu = { label: m.bookmarks, items: () => [c.toggleBookmark, "-", c.previousBookmark, c.nextBookmark, "-", c.clearBookmarks] };

const always: Submenu[] = [
  { label: m.fileMenu, items: () => [c.newProject, c.openProject, c.openSid, recent, "-", c.close, c.closeProject, "-", c.save, c.saveAll, "-", c.exit] },
  {
    label: m.editMenu,
    items: () => [
      ...[c.undo, c.redo, "-", c.cut, c.copy, c.paste, "-", c.selectAll, "-", findAndReplace, c.goToLine, "-", bookmarking, "-"] as const,
      ...[c.goToDefinition, c.findReferences, c.rename, "-", c.format, c.comment, c.uncomment, "-", c.complete, c.quickActions] as const,
    ],
  },
  // Designer or Preview, as the file is: both are Shift+F7, as in Visual Studio, and a shortcut is in the menus once.
  {
    label: m.viewMenu,
    items: () => [
      ...[c.viewCode, markdown() ? c.viewPreview : c.viewDesigner, "-", c.files, c.problems, c.output, c.findResults, c.bookmarkWindow, c.size, c.map, c.lessons, "-"] as const,
      ...[c.back, c.forward, "-", c.nextProblem, c.previousProblem, "-", c.toolbar, c.cycles] as const,
    ],
  },
  { label: m.projectMenu, items: () => [c.newSprites, c.newWorld, c.newPicture, c.newSong, c.newFile, c.newFolder, "-", c.settings, c.cargo, c.useSdk] },
  { label: m.buildMenu, items: () => [c.build, c.rebuild, c.clean, "-", c.checkExercise, "-", c.stop] },
  {
    label: m.debugMenu,
    items: () => [
      ...[debugWindows, "-"] as const,
      ...(debug.on ? [c.resume, c.pause, c.stopDebugging, c.detach, c.restart, c.saveScreen] : [c.start, c.run, c.attach]),
      ...["-", c.stepInto, c.stepOver, c.stepOut, c.runToCursor, "-"] as const,
      ...[c.toggleBreakpoint, c.switchBreakpoint, c.editBreakpoint, c.newBreakpoint, c.deleteBreakpoints, "-", c.onlyOurs, c.interrupts] as const,
    ],
  },
  { label: m.toolsMenu, items: () => [c.setup, c.restartRust, "-", c.connectClaude, "-", c.options] },
  { label: m.windowMenu, items: () => [c.nextTab, c.previousTab, c.closeAll, ...openFiles()] },
  { label: m.helpMenu, items: () => [c.viewHelp, c.hardware, c.sdkGuide, c.sdkReference, c.courses, "-", c.about] },
];

const mapTools: Submenu = { label: m.spriteTool, items: () => [w.pencil, w.line, w.box, w.fill, w.random, w.objects] };
/** For characters, tiles and maps: what is drawn with them. */
const mapMenu: Submenu = {
  label: m.mapMenu,
  items: () => [
    ...[w.newCharacter, w.copyCharacter, w.removeCharacter, "-", w.newTile, w.copyTile, w.removeTile, w.tileSize, "-"] as const,
    ...[w.newMap, w.copyMap, w.removeMap, "-", w.newKind, w.removeObject, "-", w.importCharacters, w.exportCharacters, w.exportMap, "-"] as const,
    ...[mapTools, "-", w.preview, w.grid, w.zoomIn, w.zoomOut] as const,
  ],
};

const imageTools: Submenu = {
  label: m.spriteTool,
  items: () => [p.pencil, p.line, p.curve, p.rectangle, p.box, p.ellipse, p.disc, p.polygon, p.filledPolygon, "-", p.fill, p.gradient, p.spray, p.lines, "-", p.picker, p.select],
};
const mirror: Submenu = { label: m.mirror, items: () => [p.across, p.down, "-", p.wrap] };
const stencil: Submenu = { label: m.stencil, items: () => [p.stencil, p.noStencil] };
const brush: Submenu = { label: m.brush, items: () => [p.quarter, "-", p.bigger, p.smaller, "-", p.text] };
const pen: Submenu = { label: m.pen, items: () => [p.pen1, p.pen2, p.pen3, p.pen4, p.pen5, "-", p.round, "-", ...PATTERNS.map(pattern)] };
const moving: Submenu = { label: m.movePicture, items: () => [p.dotLeft, p.dotRight, p.dotUp, p.dotDown, "-", p.fieldLeft, p.fieldRight, p.fieldUp, p.fieldDown] };
const reference: Submenu = { label: m.reference, items: () => [p.openReference, p.showReference, p.removeReference] };
const layers: Submenu = {
  label: m.layers,
  items: () => [p.newLayer, p.deleteLayer, p.renameLayer, "-", p.showLayer, "-", p.layerUp, p.layerDown, p.mergeDown, "-", p.layerAbove, p.layerBelow],
};
/** As Visual Studio has a menu Image while one is open. */
const imageMenu: Submenu = {
  label: m.imageMenu,
  items: () => [
    ...[p.import, p.export, p.exportSelection, p.convert, "-", imageTools, pen, mirror, stencil, layers, "-", p.flipH, p.flipV, moving, brush, "-"] as const,
    ...[p.replaceColor, p.clear, "-", reference, "-", p.fix, p.clashes, p.grid, p.magnifier, "-", p.zoomIn, p.zoomOut] as const,
  ],
};

const presets: Submenu = {
  label: m.newEffect,
  items: () => PRESETS.map((p): Command => music(m.presets[p], (d) => d.newEffect(p))),
};
const library: Submenu = {
  label: m.instrumentLibrary,
  items: () => INSTRUMENTS.map((s): Command => music(m.sounds[s], (d) => d.newPresetInstrument(s, false))),
};
const midi: Submenu = {
  label: m.midiInput,
  items: () => [
    { label: m.none, checked: () => mo.midi === null, run: () => chooseMidi(null) },
    ...midiInputs.map((name): Command => ({ label: name.replaceAll("&", "&&"), checked: () => mo.midi === name, run: () => chooseMidi(name) })),
  ],
};
/** The MIDI inputs, as they were when the menu was opened last. */
let midiInputs: string[] = [];
export async function refreshMidi(): Promise<void> {
  midiInputs = await api.music.midiInputs().catch(() => []);
}
/** The tracker's own menu. */
const musicMenu: Submenu = {
  label: m.musicMenu,
  items: () => [
    ...[u.play, u.playHere, u.stop, u.follow, "-", u.tracker, u.effects, "-", u.octaveUp, u.octaveDown, u.nextInstrument, u.previousInstrument, "-"] as const,
    ...[u.up, u.down, u.octaveHigher, u.octaveLower, u.insertRow, u.deleteRow, u.clear, "-"] as const,
    ...[u.nextPattern, u.previousPattern, u.newPattern, u.copyPattern, u.removeEntry, "-", u.newTune, u.copyTune, u.removeTune, "-"] as const,
    ...[u.newInstrument, library, u.copyInstrument, u.removeInstrument, "-"] as const,
    ...[presets, u.randomEffect, u.mutateEffect, u.playEffect, u.removeEffect, "-"] as const,
    ...[u.mute1, u.mute2, u.mute3, "-", midi, "-", u.importSong, u.exportSong, u.songFormats] as const,
  ],
};

export const menus = (): Submenu[] =>
  sprites()
    ? always.toSpliced(4, 0, spriteMenu)
    : tiles()
      ? always.toSpliced(4, 0, mapMenu)
      : pictures()
        ? always.toSpliced(4, 0, imageMenu)
        : songs()
          ? always.toSpliced(4, 0, musicMenu)
          : always;

/** Each menu bar there can be, for the test that every letter is underlined once. */
export const allMenuBars = (): Submenu[][] => [always, ...[spriteMenu, mapMenu, imageMenu, musicMenu].map((x) => always.toSpliced(4, 0, x))];

/** The tracker's own bar. */
export const musicToolbar = (): (Command | "-")[] => [
  ...[u.play, u.playHere, u.stop, u.follow, "-", u.octaveDown, u.octaveUp, "-", u.down, u.up, "-", u.insertRow, u.deleteRow, "-"] as const,
  ...[u.mute1, u.mute2, u.mute3] as const,
];
export const musicKeys = (): Command[] => [...Object.values(u), c.undo, c.redo, c.cut, c.copy, c.paste, c.selectAll];

/** The sprite editor's own bar. */
export const spriteTools = (): (Command | "-")[] => [
  ...[s.pencil, s.line, s.rectangle, s.box, s.ellipse, s.disc, s.fill, s.select, "-", s.across, s.mirrorDown, "-"] as const,
  ...[s.flipH, s.flipV, s.quarter, s.invert, s.every, s.clear, "-", s.newFrame, s.removeFrame, s.play, s.onion, "-", s.grid, s.bytes, s.stage] as const,
];
/** The keys of the designer in front: where it has the focus, they mean what it says, as in Visual Studio. */
export const designerKeys = (): Command[] => (sprites() ? spriteKeys() : tiles() ? mapKeys() : pictures() ? imageKeys() : songs() ? musicKeys() : []);

/** What its keys do. */
export const spriteKeys = (): Command[] => [...Object.values(s), c.undo, c.redo, c.cut, c.copy, c.paste, c.selectAll];

/** The map editor's own bar. */
export const mapToolbar = (): (Command | "-")[] => [w.pencil, w.line, w.box, w.fill, w.random, w.objects, "-", w.grid, w.zoomOut, w.zoomIn, "-", w.preview];
export const mapKeys = (): Command[] => [...Object.values(w), c.undo, c.redo, c.copy, c.paste];

/** The image editor's own bar. */
export const imageToolbar = (): (Command | "-")[] => [
  ...[p.pencil, p.line, p.curve, p.rectangle, p.box, p.ellipse, p.disc, p.polygon, p.filledPolygon, p.fill, p.gradient, p.spray, p.lines, p.picker, p.select, "-"] as const,
  ...[p.text, "-", p.across, p.down, p.wrap, p.stencil, "-", p.flipH, p.flipV, p.quarter, p.clear, "-", p.newLayer, p.mergeDown, "-"] as const,
  ...[p.grid, p.clashes, p.fix, p.magnifier, "-", p.zoomOut, p.zoomIn] as const,
];
export const imageKeys = (): Command[] => [...Object.values(p), c.undo, c.redo, c.cut, c.copy, c.paste, c.selectAll];

/** For a click with the right button in the editor. */
export const editorMenu: Item[] = [
  ...[c.quickActions, c.rename, "-", c.goToDefinition, c.findReferences, "-"] as const,
  ...[c.toggleBreakpoint, c.runToCursor, "-"] as const,
  ...[c.cut, c.copy, c.paste, "-", c.comment, c.uncomment, c.format] as const,
];

/** For a click with the right button beside the line numbers. */
export const marginMenu: Item[] = [c.toggleBreakpoint, c.switchBreakpoint, c.editBreakpoint];

export const toolbar = (): (Command | "-")[] => [
  ...[c.back, c.forward, "-", c.newProject, c.openProject, c.save, c.saveAll, "-", c.undo, c.redo, "-", c.newFile, c.find, c.findInFiles, "-"] as const,
  ...[c.comment, c.uncomment, "-", c.toggleBookmark, c.previousBookmark, c.nextBookmark, c.clearBookmarks, "-"] as const,
  ...(debug.on ? ([c.resume, c.pause, c.stopDebugging, c.restart, "-", c.stepInto, c.stepOver, c.stepOut] as const) : ([c.start, c.run, c.build, c.stop] as const)),
];

export const everything = (): Command[] => Object.values(c);

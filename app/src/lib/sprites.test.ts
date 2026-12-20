// @vitest-environment node
import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, test, vi } from "vitest";
import { frameAtTime, PALETTES, playOrder } from "./c64";
import { bytes, byteOf, clearBox, cut, invert, join, put, rotate, split, swap } from "./dots";
import { startEngine } from "./engine";
import { FakeModel } from "./model.fake";

// The window's parts that aren't there.
vi.stubGlobal("localStorage", { getItem: () => null, setItem: () => undefined });
const chosen = vi.hoisted(() => ({ file: "" }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: async () => chosen.file, save: async () => chosen.file }));
const backend = vi.hoisted(() => ({
  importSprites: vi.fn(),
  exportSprites: vi.fn(async () => undefined),
  vicePalettes: vi.fn(async () => [{ file: "grey", name: "Shades", colors: Array.from({ length: 16 }, (_, i) => [i * 17, i * 17, i * 17]) }]),
}));
vi.mock("./api", () => ({ api: backend }));
const { SpriteDesigner, shared } = await import("./sprites.svelte");
type Model = ConstructorParameters<typeof SpriteDesigner>[0];

beforeAll(() => startEngine(readFileSync(new URL("../engine/engine.wasm", import.meta.url))));

function begin() {
  const model = new FakeModel();
  const d = new SpriteDesigner(model as unknown as Model);
  d.edit({ op: "addSprite", at: 0, copy: null, name: "SHIP" });
  return { model, d };
}

describe("sprites", () => {
  test("what is drawn gets into the text, and can be undone", () => {
    const { model, d } = begin();
    expect(d.now?.name).toBe("SHIP");
    shared.tool = "line";
    d.draw([[0, 0], [23, 0]], 1);
    expect(model.text).not.toContain("#");
    expect(d.dots.slice(0, 25)).toBe("1".repeat(24) + "0");
    d.finish();
    expect(model.text).toContain(`"${"#".repeat(24)}"`);
    d.undo();
    expect(d.dots).toBe("0".repeat(24 * 21));
  });

  test("frames, copies, and the stage", () => {
    const { d } = begin();
    d.addFrame(true);
    expect([d.now!.frames.length, d.frame]).toEqual([2, 1]);
    d.setStage([{ sprite: "SHIP", x: 3, y: -4 }]);
    d.look({ name: "BOAT" });
    expect(d.sheet!.stage).toEqual([{ sprite: "BOAT", x: 3, y: -4 }]);
    d.removeSprite();
    expect([d.sheet!.sprites.length, d.sheet!.stage.length, d.now]).toEqual([0, 0, null]);
  });

  test("a change of every frame, or of the whole sprite, is one step", () => {
    const { model, d } = begin();
    shared.change({ every: true, across: false, down: false, join: "1x1" });
    shared.tool = "pencil";
    d.draw([[0, 0]], 1);
    d.finish();
    d.addFrame(true);
    d.invert();
    // Both frames: the dot is gone, all else is set.
    expect(d.now!.frames.map((f) => f[0].slice(0, 2))).toEqual(["01", "01"]);
    d.undo();
    expect(d.now!.frames.map((f) => f[0].slice(0, 2))).toEqual(["10", "10"]);
    d.clearSprite();
    expect(d.now!.frames.map((f) => f[0])).toEqual(["0".repeat(504), "0".repeat(504)]);
    d.undo();
    shared.change({ every: false });
    d.setFrameHold(7);
    expect(d.now!.holds).toEqual([null, 7]);
    expect(model.text).toContain("hold: 7,");
    d.mirroredCopy();
    expect([d.sheet!.sprites.map((s) => s.name), d.sprite, d.now!.holds]).toEqual([["SHIP", "SHIP_MIRRORED"], 1, [null, 7]]);
    expect(d.now!.frames[0]![0].slice(0, 24)).toBe("0".repeat(23) + "1");
    d.undo();
    d.choose(0, 0);
    d.rotateFrames(4);
    expect(d.now!.frames.length).toBe(5);
    expect(d.now!.holds).toEqual([null, null, null, null, 7]);
  });

  test("mirrored while drawing", () => {
    const { d } = begin();
    shared.change({ across: true, down: true, every: false, join: "1x1" });
    shared.tool = "pencil";
    d.draw([[1, 2]], 1);
    d.finish();
    const at = (x: number, y: number) => d.dots[y * 24 + x];
    expect([at(1, 2), at(22, 2), at(1, 18), at(22, 18), at(2, 2)]).toEqual(["1", "1", "1", "1", "0"]);
    shared.change({ across: false, down: false });
  });

  test("a part is chosen, moved, and pasted into another frame", () => {
    const { model, d } = begin();
    shared.change({ join: "1x1", every: false });
    shared.tool = "box";
    d.draw([[0, 0], [1, 1]], 1);
    d.finish();
    d.select([0, 0, 1, 1]);
    d.lift();
    d.moveTo(4, 3);
    // Nothing counts before it is put down.
    expect(model.text).toContain(`"##${"."}`);
    d.drop();
    const at = (x: number, y: number) => d.dots[y * 24 + x];
    expect([at(0, 0), at(4, 3), at(5, 4)]).toEqual(["0", "1", "1"]);
    d.undo();
    expect([at(0, 0), at(4, 3)]).toEqual(["1", "0"]);
    d.select([0, 0, 1, 1]);
    d.copy();
    d.addFrame(false);
    expect(d.dots).toBe("0".repeat(504));
    d.paste();
    expect(d.floating).not.toBeNull();
    d.moveTo(10, 10);
    d.drop();
    expect([at(10, 10), at(11, 11), at(0, 0)]).toEqual(["1", "1", "0"]);
    // Delete takes only the part.
    d.select([10, 10, 10, 10]);
    d.deleteSelection();
    expect([at(10, 10), at(11, 11)]).toEqual(["0", "1"]);
  });

  test("joined sprites are drawn as one", () => {
    const { model, d } = begin();
    d.edit({ op: "addSprite", at: 1, copy: null, name: "ROCK" });
    d.choose(0);
    shared.change({ join: "2x1", across: false, down: false, every: false });
    expect([d.joined, d.boardWidth, d.boardHeight, d.group]).toEqual([true, 48, 21, [0, 1]]);
    shared.tool = "line";
    d.draw([[20, 5], [27, 5]], 1);
    d.finish();
    const row = (s: number) => d.sheet!.sprites[s]!.frames[0]![0].slice(5 * 24, 6 * 24);
    expect(row(0)).toBe("0".repeat(20) + "1111");
    expect(row(1)).toBe("1111" + "0".repeat(20));
    // One step for both.
    d.undo();
    expect([row(0), row(1)]).toEqual(["0".repeat(24), "0".repeat(24)]);
    expect(model.text.match(/#/g)).toBeNull();
    d.choose(1);
    d.look({ multicolor: true });
    d.choose(0);
    expect(d.mixed).toBe(true);
    shared.change({ join: "1x1" });
  });

  test("each layer keeps its ink, and a new overlay can be seen", () => {
    const { d } = begin();
    d.look({ multicolor: true });
    d.chooseInk(3);
    d.setOverlay(true);
    expect([d.sheet!.background, d.now!.color, d.sheet!.multicolor0, d.sheet!.multicolor1]).not.toContain(d.now!.overlay);
    d.chooseLayer(true);
    d.chooseInk(0);
    expect(d.ink).toBe(0);
    d.chooseLayer(false);
    expect(d.ink).toBe(3);
  });

  test("files of other programs", async () => {
    const { model, d } = begin();
    chosen.file = "C:/rock.png";
    // As the backend answers: the sprite once more, with another name.
    const lines = model.text.split("\n");
    const [from, to] = [lines.indexOf("        ("), lines.indexOf("        ),") + 1];
    const other = lines.slice(from, to).join("\n").replace("SHIP", "ROCK") + "\n";
    backend.importSprites.mockResolvedValue([{ first: to, end: to, text: other }, 1]);
    await d.import();
    expect(backend.importSprites).toHaveBeenCalledWith(lines.join("\n"), 0, "C:/rock.png");
    expect([d.sheet!.sprites.length, d.now!.name]).toEqual([2, "ROCK"]);
    await d.export();
    expect(backend.exportSprites).toHaveBeenCalledWith(model.text, 1, "C:/rock.png");
    d.undo();
    expect(d.now!.name).toBe("SHIP");
  });

  test("a mistake in the text is told, and nothing is lost", () => {
    const { model, d } = begin();
    const good = model.text;
    model.pushEditOperations(null, [{ range: { startLineNumber: 3, startColumn: 1, endLineNumber: 3, endColumn: 1 }, text: "what?" }]);
    expect(d.sheet).toBeNull();
    expect(d.problem!.line).toBe(3);
    d.undo();
    expect(model.text).toBe(good);
    expect(d.now?.name).toBe("SHIP");
  });

  test("animations", () => {
    const first = (play: "Loop" | "PingPong" | "Once") => Array.from({ length: 8 }, (_, i) => playOrder(3, play, i)).join("");
    expect([first("Loop"), first("PingPong"), first("Once"), playOrder(1, "PingPong", 5)]).toEqual(["01201201", "01210121", "01222222", 0]);
  });

  test("a frame can stay longer", () => {
    const at = (play: "Loop" | "PingPong" | "Once") => Array.from({ length: 12 }, (_, i) => frameAtTime(3, play, [1, 3, 2], i)).join("");
    expect([at("Loop"), at("PingPong"), at("Once")]).toEqual(["011122011122", "011122111011", "011122222222"]);
    // The same holds everywhere: as playOrder with the sprite's hold.
    expect(Array.from({ length: 8 }, (_, i) => frameAtTime(3, "PingPong", [2, 2, 2], i)).join("")).toBe("00112211");
  });

  test("dots without the engine", () => {
    expect(invert("0110", false)).toBe("1001");
    expect(invert("0123", true)).toBe("3210");
    expect(swap("01232", 2, 3)).toBe("01323");
    // A 4 x 3 board: the part in the middle, and back.
    const board = "0000" + "0120" + "0000";
    const part = cut(board, 4, [2, 1, 1, 1]);
    expect(part).toEqual({ width: 2, dots: "12" });
    expect(clearBox(board, 4, [1, 1, 2, 1])).toBe("0".repeat(12));
    expect(put("0".repeat(12), 4, part, 3, 2)).toBe("0000" + "0000" + "0001");
    expect(put("3".repeat(4), 4, { width: 2, dots: "01" }, 0, 0, true)).toBe("3133");
    // A quarter turn of a line on a square board.
    expect(rotate("010" + "010" + "010", 3, 90, 1)).toBe("000" + "111" + "000");
    expect(rotate("010" + "010" + "010", 3, 360, 1)).toBe("010" + "010" + "010");
  });

  test("joined sprites are one picture", () => {
    const a = "1".repeat(24 * 21);
    const b = "0".repeat(24 * 21);
    const all = join([a, b, null, a], 24, 2, 2);
    expect(all.length).toBe(48 * 42);
    expect(all.slice(0, 48)).toBe("1".repeat(24) + "0".repeat(24));
    expect(split(all, 24, 2, 2)).toEqual([a, b, b, a]);
  });

  test("the bytes", () => {
    const row = (s: string) => s.padEnd(24, "0");
    const hires = row("10000001" + "11111111" + "0000000") + "0".repeat(24 * 20);
    expect(bytes(hires, false).slice(0, 4)).toEqual([0x81, 0xff, 0x00, 0x00]);
    // Multicolour: two bits for a dot, the left one highest.
    expect(bytes("1230".padEnd(12, "0") + "0".repeat(12 * 20), true)[0]).toBe(0b01101100);
    expect([byteOf(9, 2, false), byteOf(4, 0, true), byteOf(11, 20, true)]).toEqual([7, 1, 62]);
  });

  test("colors are the same on both sides", () => {
    const rust = readFileSync(new URL("../../../crates/cc-vic/src/lib.rs", import.meta.url), "utf8").toLowerCase().replaceAll("_", "");
    for (const c of Object.values(PALETTES).flat()) expect(rust).toContain(c.slice(1));
  });

  test("VICE's palettes", async () => {
    shared.change({ palette: "vice:grey" });
    // Not loaded yet: Colodore, for the window and for Rust.
    expect([shared.colors, shared.paletteName]).toEqual([PALETTES.colodore, "colodore"]);
    await shared.loadPalettes();
    expect(shared.vicePalettes.map((p) => p.name)).toEqual(["Shades"]);
    expect([shared.colors[0], shared.colors[1], shared.colors[15]]).toEqual(["#000000", "#111111", "#ffffff"]);
    expect(shared.paletteName).toEqual({ colors: shared.vicePalettes[0]!.colors });
    shared.change({ palette: "pepto" });
    expect([shared.colors, shared.paletteName]).toEqual([PALETTES.pepto, "pepto"]);
  });
});

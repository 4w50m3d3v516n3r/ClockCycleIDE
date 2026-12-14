// @vitest-environment node
import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, test, vi } from "vitest";
import { PALETTES, playOrder } from "./c64";
import { startEngine } from "./engine";

// The window's parts that aren't there.
vi.stubGlobal("localStorage", { getItem: () => null, setItem: () => undefined });
const chosen = vi.hoisted(() => ({ file: "" }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: async () => chosen.file, save: async () => chosen.file }));
const backend = vi.hoisted(() => ({ importSprites: vi.fn(), exportSprites: vi.fn(async () => undefined) }));
vi.mock("./api", () => ({ api: backend }));
const { SpriteDesigner, shared } = await import("./sprites.svelte");
type Model = ConstructorParameters<typeof SpriteDesigner>[0];

interface Edit {
  range: { startLineNumber: number; startColumn: number; endLineNumber: number; endColumn: number };
  text: string;
}

/** As much of Monaco's model as the designer uses. */
class FakeModel {
  text = "";
  #old: string[] = [];
  #heard = () => {};
  getValue = () => this.text;
  getLineCount = () => this.text.split("\n").length;
  getLineMaxColumn = (n: number) => this.text.split("\n")[n - 1]!.length + 1;
  onDidChangeContent = (f: () => void) => (this.#heard = f);
  pushStackElement = () => {};
  pushEditOperations(_: unknown, [e]: [Edit]) {
    const at = (line: number, column: number) => this.text.split("\n").slice(0, line - 1).join("\n").length + (line > 1 ? 1 : 0) + column - 1;
    this.#old.push(this.text);
    this.text = this.text.slice(0, at(e.range.startLineNumber, e.range.startColumn)) + e.text + this.text.slice(at(e.range.endLineNumber, e.range.endColumn));
    this.#heard();
  }
  undo() {
    this.text = this.#old.pop()!;
    this.#heard();
  }
}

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

  test("colors are the same on both sides", () => {
    const rust = readFileSync(new URL("../../../crates/cc-vic/src/lib.rs", import.meta.url), "utf8").toLowerCase().replaceAll("_", "");
    for (const c of Object.values(PALETTES).flat()) expect(rust).toContain(c.slice(1));
  });
});

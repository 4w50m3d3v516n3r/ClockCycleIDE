// @vitest-environment node
import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, test, vi } from "vitest";
import { startEngine } from "./engine";
import { FakeModel } from "./model.fake";

vi.stubGlobal("localStorage", { getItem: () => null, setItem: () => undefined });
const chosen = vi.hoisted(() => ({ file: "" }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: async () => chosen.file, save: async () => chosen.file }));
const backend = vi.hoisted(() => ({ importTiles: vi.fn(), exportTiles: vi.fn(async () => undefined) }));
vi.mock("./api", () => ({ api: backend }));
const asked = vi.hoisted(() => ({ answer: "" as string | null }));
vi.mock("./dialog.svelte", () => ({ dialogs: { prompt: async () => asked.answer, tell: vi.fn(async () => undefined) } }));
const { TileDesigner, options } = await import("./tiles.svelte");
type Model = ConstructorParameters<typeof TileDesigner>[0];

beforeAll(() => startEngine(readFileSync(new URL("../engine/engine.wasm", import.meta.url))));

function begin() {
  const model = new FakeModel();
  const d = new TileDesigner(model as unknown as Model);
  return { model, d };
}

describe("characters, tiles and maps", () => {
  test("an empty file is a world to begin with", () => {
    const { d } = begin();
    expect(d.world?.maps[0]?.name).toBe("LEVEL_1");
    expect([d.world?.tiles.length, d.world?.characters.length, d.world?.blocks]).toEqual([1, 1, 1]);
  });

  test("dots of a character, also in multicolor", () => {
    const { model, d } = begin();
    d.drawDots([[0, 0], [7, 0]], 1);
    expect(model.text).not.toContain("########");
    d.finishDots();
    expect(model.text).toContain('(dots: ["########", "........"');
    d.setMulticolor(true);
    expect(d.now?.dots.slice(0, 4)).toBe("3333");
    d.chooseInk(2);
    d.drawDots([[0, 1]], d.ink);
    d.finishDots();
    expect(model.text).toContain('(dots: ["####", "o..."');
    d.undo();
    d.undo();
    expect(d.now?.multicolor).toBe(false);
  });

  test("a tile of characters, with a color for each block", async () => {
    const { model, d } = begin();
    d.addCharacter(false);
    expect(d.character).toBe(1);
    d.placeCharacter(3);
    d.setBlockColor(5);
    expect(d.nowTile).toEqual({ name: "EMPTY", characters: [0, 0, 0, 1], colors: [5] });
    asked.answer = "wall";
    await d.addTile(false);
    expect([d.tile, d.nowTile?.name]).toEqual([1, "WALL"]);
    asked.answer = "4 x 2";
    await d.tileSize();
    expect([d.world?.tileWidth, d.nowTile?.characters.length, d.nowTile?.colors.length]).toEqual([4, 8, 2]);
    expect(model.text).toContain("tile_width: 4,");
  });

  test("tools on the map, a stamp, and chance", () => {
    const { d } = begin();
    d.edit({ op: "addTile", copy: null, name: "WALL" });
    d.chooseTile(1);
    options.tool = "box";
    d.paint([[0, 0], [2, 1]]);
    expect(d.cells.slice(0, 4)).toEqual([1, 1, 1, 0]);
    expect(d.level!.cells.slice(0, 4)).toEqual([0, 0, 0, 0]);
    d.finishPaint([[0, 0], [2, 1]]);
    expect(d.level!.cells.slice(20, 24)).toEqual([1, 1, 1, 0]);
    // The corner as a stamp, put down at 10, 5.
    d.takeStamp([1, 0], [3, 1]);
    expect(d.brush).toEqual([[1, 1, 0], [1, 1, 0]]);
    d.finishPaint([[10, 5]]);
    expect(d.level!.cells.slice(5 * 20 + 10, 5 * 20 + 13)).toEqual([1, 1, 0]);
    // Two tiles by chance.
    d.chooseTile(0);
    d.chooseTile(1, true);
    options.tool = "random";
    d.finishPaint([[0, 6], [19, 11]]);
    const part = d.level!.cells.slice(6 * 20);
    expect(part.includes(0) && part.includes(1)).toBe(true);
    d.pick([0, 0]);
    expect(d.brush).toEqual([[1]]);
    options.tool = "pencil";
  });

  test("maps, kinds and objects", async () => {
    const { d } = begin();
    asked.answer = "cave";
    await d.addMap(false);
    expect([d.map, d.level?.name]).toEqual([1, "CAVE"]);
    d.setMap({ width: 30 });
    expect(d.level?.cells.length).toBe(30 * 12);
    asked.answer = "enemy";
    await d.addKind();
    d.setKinds([{ name: "ENEMY", fields: [{ name: "speed", type: "U8" }] }]);
    d.addObject(40, 20, "ENEMY");
    expect([d.thing, d.level?.objects]).toEqual([0, [{ kind: "ENEMY", x: 40, y: 20, values: [0] }]]);
    d.setValue(0, 0, 7);
    d.moveObject(0, 41.6, -3);
    expect(d.level?.objects[0]).toEqual({ kind: "ENEMY", x: 42, y: 0, values: [7] });
    d.removeObject();
    expect(d.level?.objects).toEqual([]);
  });

  test("what the C64 can't show is said", () => {
    const { d } = begin();
    d.addCharacter(false);
    d.setMulticolor(true);
    d.placeCharacter(1);
    expect(d.world?.rules[0]?.text).toContain("all are multicolor or none");
    expect(d.world?.blocks).toBe(null);
  });

  test("files of other programs", async () => {
    const { model, d } = begin();
    d.addCharacter(false);
    const line = model.text.split("\n").findIndex((l) => l.includes("background:"));
    backend.importTiles.mockResolvedValueOnce({ first: line, end: line + 1, text: "    background: Blue,\n" });
    chosen.file = "C:/x/font.64c";
    await d.importCharacters();
    expect(backend.importTiles).toHaveBeenCalledWith(expect.stringContaining("background: Black"), 0, "C:/x/font.64c");
    expect(model.text).toContain("background: Blue,");
    chosen.file = "C:/x/level.bin";
    await d.export("map");
    expect(backend.exportTiles).toHaveBeenCalledWith(expect.any(String), "map", 0, "C:/x/level.bin");
  });
});

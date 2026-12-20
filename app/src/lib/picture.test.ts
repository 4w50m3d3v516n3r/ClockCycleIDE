// @vitest-environment node
import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, test, vi } from "vitest";
import { startEngine } from "./engine";
import { FakeModel } from "./model.fake";

vi.stubGlobal("localStorage", { getItem: () => null, setItem: () => undefined });
vi.stubGlobal(
  "ImageData",
  class {
    data: Uint8ClampedArray;
    constructor(
      public width: number,
      public height: number,
    ) {
      this.data = new Uint8ClampedArray(width * height * 4);
    }
  },
);
const chosen = vi.hoisted(() => ({ file: "" }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: async () => chosen.file, save: async () => chosen.file }));
const backend = vi.hoisted(() => ({
  characterRom: vi.fn(async () => null),
  openPicture: vi.fn(),
  pictureAsPhoto: vi.fn(),
  takePhoto: vi.fn(),
  forgetPhoto: vi.fn(async () => undefined),
  exportPicture: vi.fn(async () => undefined),
  exportPicturePart: vi.fn(async () => undefined),
}));
vi.mock("./api", () => ({ api: backend }));
vi.mock("./dialog.svelte", () => ({ dialogs: { prompt: async () => null, tell: vi.fn(async () => undefined) } }));
const { CLEAR_INK, PictureDesigner, options, render, screenCodes, textBrush } = await import("./picture.svelte");
type Model = ConstructorParameters<typeof PictureDesigner>[0];

beforeAll(() => startEngine(readFileSync(new URL("../engine/engine.wasm", import.meta.url))));

function begin() {
  const model = new FakeModel();
  const d = new PictureDesigner(model as unknown as Model);
  return { model, d };
}

/** The first row of dots in the text. */
const firstRow = (text: string) => text.split("\n").find((l) => /^ {8}"[0-9A-F]+",$/.test(l))!.trim();

describe("pictures", () => {
  test("pens, patterns, colours replaced, and the picture moved", () => {
    const { model, d } = begin();
    const at = (x: number, y: number) => d.picture!.dots[y * 160 + x];
    options.tool = "line";
    [options.pen, options.round, options.pattern] = [3, false, "solid"];
    d.ink = 2;
    d.finish([[10, 10], [20, 10]], false);
    expect([at(15, 9), at(15, 10), at(15, 11), at(15, 12)]).toEqual(["2", "2", "2", "0"]);
    [options.pen, options.pattern] = [1, "half"];
    options.tool = "box";
    d.ink = 5;
    d.finish([[0, 0], [3, 3]], false);
    expect([at(0, 0), at(1, 0), at(1, 1)]).toEqual(["5", "0", "5"]);
    options.pattern = "solid";
    // The right button's colour becomes the left one's.
    [d.ink, d.paper] = [7, 2];
    d.replaceColor();
    expect(at(15, 10)).toBe("7");
    d.undo();
    expect(at(15, 10)).toBe("2");
    // A field to the right: 4 wide dots; and back by single dots.
    d.shift(1, 0, true);
    expect([at(4, 0), at(0, 0)]).toEqual(["5", "0"]);
    for (let i = 0; i < 4; i++) d.shift(-1, 0);
    expect(at(0, 0)).toBe("5");
    // Delete with a selection clears only it, in the right button's colour.
    d.paper = 0;
    options.tool = "select";
    d.take([0, 0], [3, 3]);
    d.clear();
    expect([at(0, 0), at(15, 10), d.brush]).toEqual(["0", "2", null]);
    expect(model.text).toContain("format");
  });

  test("text in the C64's characters", async () => {
    expect(screenCodes("HI @1")).toEqual({ codes: [8, 9, 32, 0, 49], lower: false });
    expect(screenCodes("Hi")).toEqual({ codes: [72, 9], lower: true });
    // A ROM where every character is a bar on its left.
    const rom = new Uint8Array(4096).fill(0x80);
    const b = textBrush("AB", rom, "Hires", 3);
    expect([b.width, b.dots.length, b.dots[0], b.dots[1], b.dots[8]]).toEqual([16, 128, 3, null, 3]);
    expect(textBrush("AB", rom, "Petscii", 3)).toEqual({ mode: "Petscii", width: 2, dots: [1, 2], colors: [3, 3] });
  });

  test("a selection goes out by itself", async () => {
    const { model, d } = begin();
    options.tool = "select";
    d.take([4, 3], [9, 8]);
    chosen.file = "C:/part.png";
    await d.exportSelection();
    expect(backend.exportPicturePart).toHaveBeenCalledWith(model.text, "png", "colodore", "C:/part.png", [4, 3, 9, 8]);
    chosen.file = "C:/part.bin";
    await d.exportSelection();
    expect(backend.exportPicturePart).toHaveBeenLastCalledWith(model.text, "raw", "colodore", "C:/part.bin", [4, 3, 9, 8]);
  });

  test("an empty file is a multicolor picture", () => {
    const { d } = begin();
    expect([d.mode, d.width, d.height, d.picture?.dots.length]).toEqual(["Multicolor", 160, 200, 32000]);
  });

  test("tools draw with the color of each button, and the cell rules hold", () => {
    const { model, d } = begin();
    options.tool = "line";
    d.ink = 1;
    d.draw([[0, 0], [3, 0]], false);
    expect(d.shown?.dots.slice(0, 5)).toBe("11110");
    expect(model.text).not.toContain('"1111');
    d.finish([[0, 0], [3, 0]], false);
    expect(firstRow(model.text).startsWith('"1111')).toBe(true);
    // Three more colors in the same field: the least used one gives way.
    d.ink = 2;
    options.tool = "pencil";
    d.finish([[0, 1]], false);
    d.ink = 3;
    d.finish([[1, 1]], false);
    d.ink = 4;
    d.finish([[2, 1]], false);
    expect(d.picture?.clashes).toEqual([]);
    // The right button draws with the second color.
    d.paper = 5;
    d.finish([[10, 10]], true);
    expect(d.picture?.dots[10 * 160 + 10]).toBe("5");
    d.undo();
    expect(d.picture?.dots[10 * 160 + 10]).toBe("0");
  });

  test("brushes: take, turn, put down, cut and paste", () => {
    const { d } = begin();
    options.tool = "box";
    d.ink = 7;
    d.finish([[0, 0], [1, 2]], false);
    options.tool = "select";
    d.take([0, 0], [2, 2]);
    // The second color (black) is empty in the brush.
    expect(d.brush).toMatchObject({ width: 3, dots: [7, 7, null, 7, 7, null, 7, 7, null] });
    d.turn("quarter");
    expect(d.brush?.width).toBe(2);
    d.copy();
    d.dropBrush();
    expect(d.canPaste).toBe(true);
    d.paste();
    d.finishStamp([[50, 50]]);
    expect(d.picture?.dots[50 * 160 + 50]).toBe("7");
    d.take([0, 0], [1, 0]);
    d.cut();
    expect(d.picture?.dots.slice(0, 2)).toBe("00");
    d.selectAll();
    expect(d.brush?.width).toBe(160);
  });

  test("background, border, flips and fixing", () => {
    const { model, d } = begin();
    d.setColors({ background: 6, border: 2 });
    expect(model.text).toContain("background: Blue,");
    expect(model.text).toContain("border: Red,");
    expect(d.picture?.dots[0]).toBe("6");
    options.tool = "pencil";
    d.ink = 1;
    d.finish([[0, 0]], false);
    d.turn("flipHorizontally");
    expect(d.picture?.dots[159]).toBe("1");
    // Too many colors, from the text: Fix Colors makes the field right.
    const rows = model.text.split("\n");
    const i = rows.findIndex((l) => l.startsWith('        "'));
    rows[i] = rows[i]!.replace(/^( {8}")..../, "$12345");
    model.setValue(rows.join("\n"));
    expect(d.picture?.clashes).toEqual([0]);
    d.fix();
    expect(d.picture?.clashes).toEqual([]);
  });

  test("PETSCII: characters and colors", () => {
    const { model, d } = begin();
    const rows = `        "${Array(40).fill("20E").join(" ")}",\n`.repeat(25);
    model.setValue(`(\n    format: 1,\n    mode: Petscii,\n    background: Blue,\n    border: LightBlue,\n    lower: false,\n    rows: [\n${rows}    ],\n)\n`);
    expect([d.mode, d.width, d.height]).toEqual(["Petscii", 40, 25]);
    options.tool = "pencil";
    d.code = 0x41;
    d.ink = 2;
    d.finish([[1, 0]], false);
    expect(d.picture?.dots.slice(0, 6)).toBe("204120");
    expect(d.picture?.colors.slice(0, 3)).toBe("E2E");
    options.put = "color";
    d.ink = 5;
    d.finish([[1, 0]], false);
    expect([d.picture?.dots.slice(2, 4), d.picture?.colors[1]]).toEqual(["41", "5"]);
    options.put = "both";
    d.pick([0, 0], false);
    expect([d.code, d.ink]).toEqual([0x20, 14]);
    d.setLower(true);
    expect(model.text).toContain("lower: true,");
    // Without the C64's characters a block stands for each one that isn't a space.
    const img = render(d.picture!, ["#000000", ...Array(15).fill("#ffffff")], null);
    expect([img.data[8 * 4], img.data[0]]).toEqual([255, 255]);
  });

  test("FLI: a background for each line, pieces of a line, the bug", () => {
    const { model, d } = begin();
    const rows = Array.from({ length: 200 }, () => `        "${"0".repeat(160)}",`).join("\n");
    model.setValue(`(\n    format: 1,\n    mode: Fli,\n    background: Black,\n    border: Black,\n    backgrounds: "${"0".repeat(200)}",\n    rows: [\n${rows}\n    ],\n)\n`);
    expect([d.mode, d.width, d.picture?.clashHeight, d.picture?.backgrounds.length]).toEqual(["Fli", 160, 1, 200]);
    // Lines 10 to 19 get a blue background: their dots of the old one change with it.
    options.tool = "lines";
    d.ink = 6;
    d.finish([[50, 10], [50, 19]], false);
    expect([d.picture?.backgrounds.slice(9, 21), d.picture?.dots[15 * 160 + 80]]).toEqual(["066666666660", "6"]);
    // Drawing in a line keeps three colors besides the line's background in each piece of 4.
    options.tool = "pencil";
    for (const [x, c] of [[40, 1], [41, 2], [42, 3], [43, 4]] as const) {
      d.ink = c;
      d.finish([[x, 30]], false);
    }
    expect(d.picture?.clashes).toEqual([]);
    expect(new Set(d.picture?.dots.slice(30 * 160 + 40, 30 * 160 + 44)).size).toBeLessThanOrEqual(3);
    // 160 wide dots fill the screen.
    const img = render(d.picture!, Array(16).fill("#102030"), null);
    expect([img.width, img.data[319 * 4 + 2]]).toEqual([320, 0x30]);
  });

  test("characters: shared colours, a field's own colour, the count of shapes", () => {
    const { model, d } = begin();
    const rows = Array.from({ length: 200 }, () => `        "${"0".repeat(160)}",`).join("\n");
    model.setValue(`(\n    format: 1,\n    mode: MulticolorCharacters,\n    background: Black,\n    border: Black,\n    shared: [Gray, LightGray],\n    rows: [\n${rows}\n    ],\n)\n`);
    expect([d.mode, d.width, d.picture?.shared, d.picture?.shapes]).toEqual(["MulticolorCharacters", 160, [12, 15], 1]);
    // A field has the shared colours and one of the first eight: a light blue dot becomes one of those.
    options.tool = "pencil";
    for (const [x, c] of [[0, 12], [1, 15], [2, 14]] as const) {
      d.ink = c;
      d.finish([[x, 0]], false);
    }
    expect(d.picture?.clashes).toEqual([]);
    const field = d.picture!.dots.slice(0, 4);
    expect([field.slice(0, 2), Number.parseInt(field[2]!, 16) < 8]).toEqual(["CF", true]);
    expect(d.picture?.shapes).toBe(2);
    // The shared colours change their dots with them.
    d.setShared(0, 3);
    expect([model.text.includes("shared: [Cyan, LightGray],"), d.picture?.dots[0]]).toEqual([true, "3"]);
    const img = render(d.picture!, Array(16).fill("#102030"), null);
    expect(img.width).toBe(320);
  });

  test("layers: drawn on one, shown together, hidden, merged", () => {
    const { model, d } = begin();
    options.tool = "line";
    d.ink = 2;
    d.finish([[0, 0], [159, 0]], false);
    d.addLayer();
    expect([d.layers.length, d.active, d.layers[1]?.name]).toEqual([2, 1, "Layer 1"]);
    expect(model.text).toContain('name: "Layer 1",');
    // On the layer: seen over the picture's own.
    d.ink = 6;
    d.finish([[0, 0], [9, 0]], false);
    expect(d.picture?.dots.slice(0, 12)).toBe("666666666622");
    // The clear color shows what is below.
    d.ink = CLEAR_INK;
    d.finish([[0, 0], [1, 0]], false);
    expect(d.picture?.dots.slice(0, 4)).toBe("2266");
    // Hidden: only the picture's own.
    d.showLayer(1, false);
    expect([d.picture?.dots.slice(0, 12), model.text.includes("hidden: true,")]).toEqual(["222222222222", true]);
    d.showLayer(1, true);
    // Below the layer, drawn on the picture's own: still under the layer.
    d.chooseLayer(0);
    d.ink = 1;
    d.finish([[0, 0], [5, 0]], false);
    expect(d.picture?.dots.slice(0, 12)).toBe("116666666622");
    // Merged, it is one picture again.
    d.chooseLayer(1);
    d.mergeDown();
    expect([d.layers.length, d.active, model.text.includes("layers:"), d.picture?.dots.slice(0, 12)]).toEqual([1, 0, false, "116666666622"]);
    // Undo brings the layer back.
    d.undo();
    expect(d.layers.length).toBe(2);
  });

  test("IFLI: two pictures, drawn on both or one, seen as one", () => {
    const { model, d } = begin();
    const rows = Array.from({ length: 200 }, () => `        "${"0".repeat(160)}",`).join("\n");
    model.setValue(`(\n    format: 1,\n    mode: Ifli,\n    background: Black,\n    border: Black,\n    backgrounds: "${"0".repeat(200)}",\n    rows: [\n${rows}\n    ],\n    second: [\n${rows}\n    ],\n)\n`);
    expect([d.mode, d.width, d.picture?.dots.length, d.picture?.clashHeight]).toEqual(["Ifli", 160, 64000, 1]);
    options.tool = "line";
    d.ink = 1;
    d.finish([[40, 10], [50, 10]], false);
    expect([d.picture?.dots[10 * 160 + 45], d.picture?.dots[32000 + 10 * 160 + 45]]).toEqual(["1", "1"]);
    d.frame = 2;
    d.ink = 2;
    d.finish([[40, 20], [50, 20]], false);
    expect([d.picture?.dots[20 * 160 + 45], d.picture?.dots[32000 + 20 * 160 + 45]]).toEqual(["0", "2"]);
    // Seen as one: white over white stays white, black and red mix.
    const img = render(d.picture!, ["#000000", "#ffffff", "#ff0000", ...Array(13).fill("#000000")], null);
    expect([img.data[(10 * 320 + 91) * 4], img.data[(20 * 320 + 91) * 4]! > 100 && img.data[(20 * 320 + 91) * 4]! < 255]).toEqual([255, true]);
    expect(d.picture?.clashes).toEqual([]);
  });

  test("curves, polygons, gradients, the stencil, without seams", () => {
    const { model, d } = begin();
    // A polygon: corners one after the other.
    options.tool = "filledPolygon";
    d.ink = 1;
    d.finish([[10, 10], [30, 10], [30, 30], [10, 30]], false);
    expect([d.picture?.dots[20 * 160 + 20], d.picture?.dots[5 * 160 + 20]]).toEqual(["1", "0"]);
    // A gradient in the area around: black to white, over the colors between by brightness.
    options.tool = "gradient";
    options.shape = "linear";
    options.dither = "none";
    [d.ink, d.paper] = [0, 1];
    d.draw([[0, 100], [159, 100]], false);
    expect(model.text).not.toContain('"02');
    d.finish([[0, 100], [159, 100]], false);
    const row = d.picture!.dots.slice(100 * 160, 101 * 160);
    expect([row[0], row[159], new Set(row).size > 4]).toEqual(["0", "1", true]);
    expect(d.picture?.dots[20 * 160 + 20]).toBe("1");
    expect(d.picture?.clashes).toEqual([]);
    // The stencil keeps red: a line over a red dot leaves it.
    d.undo();
    d.undo();
    options.tool = "pencil";
    d.ink = 2;
    d.finish([[5, 50]], false);
    d.paper = 2;
    d.toggleStencil();
    expect(options.stencil).toEqual([2]);
    options.tool = "line";
    d.ink = 7;
    d.finish([[0, 50], [10, 50]], false);
    expect(d.picture?.dots.slice(50 * 160, 50 * 160 + 7)).toBe("7777727");
    d.toggleStencil();
    expect(options.stencil).toEqual([]);
    // Without seams: a line over the right edge comes in on the left.
    options.wrap = true;
    d.finish([[158, 60], [161, 60]], false);
    options.wrap = false;
    expect([d.picture?.dots[60 * 160], d.picture?.dots[60 * 160 + 1], d.picture?.dots[60 * 160 + 2]]).toEqual(["7", "7", "0"]);
    // A curve through the middle of the stroke.
    options.tool = "curve";
    d.finish([[20, 150], [40, 120], [60, 150]], false);
    expect(d.picture?.dots[120 * 160 + 40]).toBe("7");
  });

  test("brushes grow and shrink, with colors chosen anew", () => {
    const { d } = begin();
    options.tool = "box";
    d.ink = 1;
    d.finish([[0, 0], [3, 3]], false);
    d.paper = 9;
    d.take([0, 0], [3, 3]);
    d.scaleBrush(2);
    expect([d.brush?.width, d.brush?.dots.length, d.brush?.dots[0]]).toEqual([8, 64, 1]);
    d.scaleBrush(0.5);
    d.scaleBrush(0.5);
    expect([d.brush?.width, d.brush?.dots.length]).toEqual([2, 4]);
  });

  test("photos are converted in a dialog; C64 pictures come in as they are", async () => {
    const { d } = begin();
    chosen.file = "town.ocp";
    await d.export();
    expect(backend.exportPicture).toHaveBeenLastCalledWith(expect.any(String), "advancedArtStudio", "colodore", "town.ocp");
    chosen.file = "photo.jpg";
    backend.openPicture.mockResolvedValueOnce({ photo: { width: 640, height: 480 } });
    await d.import();
    expect(d.converting).toEqual({ width: 640, height: 480 });
    backend.takePhoto.mockResolvedValueOnce({ first: 3, end: 4, text: "    mode: Hires,\n" });
    await d.takePhoto({ target: "hires", fit: "fill", brightness: 0, contrast: 0, saturation: 0, dither: "none", strength: 1, background: null, lower: false });
    expect(d.converting).toBe(null);
    // The formats that fit the mode, and a program that shows the picture.
    chosen.file = "town.prg";
    await d.export();
    expect(backend.exportPicture).toHaveBeenLastCalledWith(expect.any(String), "viewer", "colodore", "town.prg");
    chosen.file = "town.ami";
    await d.export();
    expect(backend.exportPicture).toHaveBeenLastCalledWith(expect.any(String), "amica", "colodore", "town.ami");
    chosen.file = "town.koa";
    backend.openPicture.mockResolvedValueOnce({ change: null });
    await d.import();
    expect(d.converting).toBe(null);
  });
});

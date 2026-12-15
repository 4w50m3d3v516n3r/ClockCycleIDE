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
}));
vi.mock("./api", () => ({ api: backend }));
vi.mock("./dialog.svelte", () => ({ dialogs: { prompt: async () => null, tell: vi.fn(async () => undefined) } }));
const { PictureDesigner, options, render } = await import("./picture.svelte");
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
    chosen.file = "town.koa";
    backend.openPicture.mockResolvedValueOnce({ change: null });
    await d.import();
    expect(d.converting).toBe(null);
  });
});

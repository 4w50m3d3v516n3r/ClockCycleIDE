// @vitest-environment node
import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, test, vi } from "vitest";
import { startEngine } from "./engine";
import { FakeModel } from "./model.fake";

vi.stubGlobal("localStorage", { getItem: () => null, setItem: () => undefined });
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: async () => null, save: async () => null }));
const backend = vi.hoisted(() => ({
  music: {
    play: vi.fn(async () => undefined),
    stop: vi.fn(async () => undefined),
    jam: vi.fn(async () => undefined),
    release: vi.fn(async () => undefined),
    effect: vi.fn(async () => undefined),
    mute: vi.fn(async () => undefined),
    status: vi.fn(async () => null),
    export: vi.fn(async () => undefined),
    midiInputs: vi.fn(async () => []),
    midiOpen: vi.fn(async () => undefined),
  },
}));
vi.mock("./api", () => ({ api: backend }));
const told = vi.hoisted(() => vi.fn(async () => undefined));
vi.mock("./dialog.svelte", () => ({ dialogs: { prompt: async () => null, tell: told } }));
const m = await import("./music.svelte");
const { MusicDesigner, options } = m;
type Model = ConstructorParameters<typeof MusicDesigner>[0];

beforeAll(() => startEngine(readFileSync(new URL("../engine/engine.wasm", import.meta.url))));

function begin() {
  const model = new FakeModel();
  const d = new MusicDesigner(model as unknown as Model);
  return { model, d };
}

describe("rows and orderlists", () => {
  test("notes and their names", () => {
    expect([m.noteName(48), m.noteName(1), m.noteName(95)]).toEqual(["C-4", "C#0", "B-7"]);
    expect([m.parseNote("C-4"), m.parseNote("a#2"), m.parseNote("H-1"), m.parseNote("C-8")]).toEqual([48, 34, null, null]);
    expect(m.transpose(["C-4 01 ...", "=== .. ...", "B-7 .. 301"], 1)).toEqual(["C#4 01 ...", "=== .. ...", "B-7 .. 301"]);
  });
  test("digits go into their column", () => {
    expect(m.putDigit("C-4 .. ...", 1, "1")).toBe("C-4 10 ...");
    expect(m.putDigit("C-4 10 ...", 2, "a")).toBe("C-4 1A ...");
    // Instruments go up to 3F.
    expect(m.putDigit("C-4 0A ...", 1, "7")).toBe("C-4 3A ...");
    expect(m.putDigit("C-4 .. ...", 3, "4")).toBe("C-4 .. 400");
    expect(m.putDigit("C-4 .. 400", 5, "f")).toBe("C-4 .. 40F");
    expect(m.clearColumn("C-4 01 40F", 0)).toBe("... .. 40F");
    expect(m.clearColumn("C-4 01 40F", 4)).toBe("C-4 01 ...");
  });
  test("orderlists", () => {
    const o = m.orders("00 +5 01 loop 1");
    expect(o).toEqual([{ kind: "pattern", n: 0 }, { kind: "transpose", n: 5 }, { kind: "pattern", n: 1 }, { kind: "loop", n: 1 }]);
    expect(m.ordersText(o)).toBe("00 +5 01 loop 1");
    expect([m.patternAt(o, 0), m.patternAt(o, 1), m.patternAt(o, 3)]).toEqual([0, 1, null]);
  });
});

describe("the tracker", () => {
  test("an empty file is the song to begin with", () => {
    const { d } = begin();
    expect(d.song?.tunes[0]?.name).toBe("TITLE");
    expect(d.patterns).toEqual([0, 1, 2]);
    expect(d.rows).toBe(16);
  });

  test("typing notes, digits and key offs", () => {
    const { model, d } = begin();
    options.octave = 3;
    options.step = 1;
    d.goTo(0, 1, 0);
    d.note(7);
    expect(d.song!.patterns[0]![1]).toBe("G-3 01 ...");
    expect(d.row).toBe(2);
    expect(backend.music.jam).toHaveBeenLastCalledWith(model.getValue(), 43, 1, 0);
    d.keyOff();
    expect(d.song!.patterns[0]![2]).toBe("=== .. ...");
    d.goTo(0, 3, 3);
    d.digit("4");
    d.digit("2");
    d.digit("5");
    expect(d.song!.patterns[0]![3]).toBe("... .. 425");
    expect([d.row, d.column]).toEqual([4, 3]);
    // Undo takes back one change at a time.
    d.undo();
    expect(d.song!.patterns[0]![3]).toBe("... .. 420");
  });

  test("rows: insert, delete, copy, paste and transpose", () => {
    const { d } = begin();
    const first = [...d.song!.patterns[0]!];
    d.goTo(0, 0, 0);
    d.insertRow();
    expect(d.song!.patterns[0]!.slice(0, 2)).toEqual(["... .. ...", first[0]]);
    expect(d.song!.patterns[0]!.length).toBe(16);
    d.deleteRow();
    expect(d.song!.patterns[0]).toEqual(first);
    d.move(1, true);
    d.move(1, true);
    expect(d.chosen).toEqual([0, 2]);
    d.copy();
    d.goTo(1, 4, 0);
    d.paste();
    expect(d.song!.patterns[1]!.slice(4, 7)).toEqual(first.slice(0, 3));
    d.goTo(0, 0, 0);
    d.transpose(12);
    expect(d.song!.patterns[0]![0]).toBe("E-5 01 ...");
  });

  test("a mistake is told, and nothing changes", () => {
    const { model, d } = begin();
    const before = model.getValue();
    expect(d.setOrders(0, "00 77")).toContain("no pattern 77");
    expect(model.getValue()).toBe(before);
    expect(d.setOrders(0, "00 00 loop 1")).toBeNull();
    expect(d.song!.tunes[0]!.voices[0]).toBe("00 00 loop 1");
  });

  test("new patterns go into the orderlist", () => {
    const { d } = begin();
    d.goTo(1, 0, 0);
    d.newPattern(false);
    expect(d.song!.patterns.length).toBe(4);
    expect(d.song!.tunes[0]!.voices[1]).toBe("01 03 loop 0");
    expect(d.patterns[1]).toBe(3);
    d.removeEntry();
    expect(d.song!.tunes[0]!.voices[1]).toBe("01 loop 0");
    expect(d.song!.patterns.length).toBe(3);
  });

  test("instruments and sound effects", () => {
    const { d } = begin();
    expect(d.setInstrument({ wave: ["41 +0", "loop 7"] })).toContain("wave 1");
    expect(d.setInstrument({ attackDecay: 0x2a })).toBeNull();
    expect(d.song!.instruments[0]!.attackDecay).toBe(0x2a);
    d.newEffect("laser");
    expect([d.view, d.effect, d.song!.effects[1]!.name]).toEqual(["effects", 1, "LASER"]);
    d.playEffect();
    expect(backend.music.effect).toHaveBeenLastCalledWith(expect.any(String), 2);
    expect(d.setEffect({ voice: 5 })).toContain("voice is 1, 2 or 3");
  });

  test("play and follow", async () => {
    const { d } = begin();
    await d.play(true);
    expect(backend.music.play).toHaveBeenLastCalledWith(expect.any(String), 0, [0, 0, 0]);
    m.sound.status = {
      tune: 0,
      positions: [{ entry: 3, pattern: 0, row: 5 }, { entry: 0, pattern: 1, row: 5 }, { entry: 0, pattern: 2, row: 5 }],
      raster: { last: 400, average: 400, peak: 500 },
      registers: [],
      envelopes: [0, 0, 0],
      effect: false,
      mute: 0,
      scope: [],
      size: [1800, 600],
      error: null,
    };
    d.follow();
    expect([d.entries, d.row]).toEqual([[3, 0, 0], 5]);
    d.toggleMute(1, true);
    expect(d.mute).toBe(0b101);
    expect(backend.music.mute).toHaveBeenLastCalledWith(0b101);
  });
});

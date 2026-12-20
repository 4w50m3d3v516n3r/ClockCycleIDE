import { describe, expect, it } from "vitest";
import { Bookmarks } from "./bookmarks.svelte";
import type { Change } from "./lines";
import { Trail, type Spot } from "./navigation.svelte";

const at = (uri: string, line: number, column = 1): Spot => ({ uri, line, column });

describe("Navigate Backward and Forward", () => {
  /** Shows places as the IDE would, and remembers which. Files in `gone` can't be opened. */
  function window(trail: Trail, gone: string[] = []) {
    const shown: Spot[] = [];
    const go = async (s: Spot) => {
      if (gone.includes(s.uri)) return false;
      shown.push(s);
      // Where the cursor lands is reported back, as the editor does.
      trail.moved(s);
      return true;
    };
    return { shown, go };
  }

  it("remembers places far apart, and moves the last one with the cursor", () => {
    const trail = new Trail();
    trail.moved(at("a", 1));
    trail.moved(at("a", 5));
    trail.moved(at("a", 9));
    expect(trail.spots).toEqual([at("a", 9)]);
    trail.moved(at("a", 40));
    trail.moved(at("b", 41));
    // The drawing of a file is a place apart from its text.
    trail.moved(at("b", 0, 0));
    expect(trail.spots.map((s) => `${s.uri}${s.line}`)).toEqual(["a9", "a40", "b41", "b0"]);
    expect([trail.at, trail.canBack, trail.canForward]).toEqual([3, true, false]);
  });

  it("goes back and forward, and a new place ends the way forward", async () => {
    const trail = new Trail();
    const w = window(trail);
    for (const s of [at("a", 1), at("a", 50), at("b", 3)]) trail.moved(s);
    await trail.back(w.go);
    await trail.back(w.go);
    expect(w.shown).toEqual([at("a", 50), at("a", 1)]);
    expect([trail.canBack, trail.canForward]).toEqual([false, true]);
    await trail.forward(w.go);
    expect(trail.at).toBe(1);
    // Once the cursor stays where it went to.
    await new Promise((r) => setTimeout(r, 200));
    trail.moved(at("c", 7));
    expect(trail.spots.map((s) => s.uri)).toEqual(["a", "a", "c"]);
    expect(trail.canForward).toBe(false);
  });

  it("leaves out files that are gone", async () => {
    const trail = new Trail();
    const w = window(trail, ["gone"]);
    for (const s of [at("a", 1), at("gone", 1), at("gone", 90), at("b", 1)]) trail.moved(s);
    await trail.back(w.go);
    expect(w.shown).toEqual([at("a", 1)]);
    expect(trail.spots.map((s) => s.uri)).toEqual(["a", "b"]);
    expect(trail.at).toBe(0);
    // Nothing behind: it stays where it is.
    await trail.back(w.go);
    expect(trail.at).toBe(0);
  });
});

describe("bookmarks", () => {
  function make() {
    const saved: unknown[] = [];
    const b = new Bookmarks({ load: async () => ({ bookmarks: [{ file: "src/main.rs", line: 4, name: "Bookmark1" }] }), save: async (v) => void saved.push(v) });
    return { b, saved };
  }
  const paths = { inProject: (f: string) => (f.startsWith("E:/game/") ? f.slice(8) : null), onHost: (p: string) => `E:/game/${p}` };
  const insert = (line: number, text: string): Change => ({ range: { startLineNumber: line, startColumn: 1, endLineNumber: line, endColumn: 1 }, text });

  it("are toggled, named as Visual Studio names them, and kept with the project", async () => {
    const { b, saved } = make();
    await b.open(paths);
    expect(b.all).toEqual([{ id: 1, file: "E:/game/src/main.rs", line: 4, name: "Bookmark1" }]);
    b.toggle("E:/game/src/main.rs", 10);
    b.toggle("C:/sdk/lib.rs", 3);
    expect(b.all.map((x) => x.name)).toEqual(["Bookmark1", "Bookmark2", "Bookmark3"]);
    b.toggle("E:/game/src/main.rs", 4);
    b.toggle("E:/game/src/main.rs", 20);
    // The first free number again.
    expect(b.all.map((x) => `${x.name}@${x.line}`)).toEqual(["Bookmark2@10", "Bookmark3@3", "Bookmark1@20"]);
    await b.close();
    expect(saved.at(-1)).toEqual({
      bookmarks: [
        { file: "src/main.rs", line: 10, name: "Bookmark2" },
        { file: "C:/sdk/lib.rs", line: 3, name: "Bookmark3" },
        { file: "src/main.rs", line: 20, name: "Bookmark1" },
      ],
    });
    expect(b.all).toEqual([]);
  });

  it("go round in the window's order, from the one on the cursor's line", async () => {
    const { b } = make();
    await b.open(paths);
    b.toggle("E:/game/src/a.rs", 7);
    b.toggle("E:/game/src/a.rs", 2);
    const lines = (step: 1 | -1, here: { file: string; line: number } | null) => b.next(step, here)?.line;
    expect(lines(1, { file: "E:/game/src/main.rs", line: 4 })).toBe(7);
    expect([lines(1, null), lines(1, null), lines(-1, null)]).toEqual([2, 4, 2]);
    b.clear();
    expect(b.next(1, null)).toBe(null);
  });

  it("move with the lines while somebody types", async () => {
    const { b } = make();
    await b.open(paths);
    b.toggle("E:/game/src/main.rs", 6);
    b.typed("E:/game/src/main.rs", [insert(1, "use c64::*;\n\n")]);
    expect(b.all.map((x) => x.line)).toEqual([6, 8]);
    // Another file's stay.
    b.typed("E:/game/src/other.rs", [insert(1, "\n")]);
    expect(b.all.map((x) => x.line)).toEqual([6, 8]);
    // Lines 6 to 8 go: both are where the change is, and two on one line are one.
    b.typed("E:/game/src/main.rs", [{ range: { startLineNumber: 5, startColumn: 3, endLineNumber: 9, endColumn: 1 }, text: "" }]);
    expect(b.all.map((x) => x.line)).toEqual([5]);
  });
});

import { describe, expect, it } from "vitest";
import type { Diagnostic, Entry } from "./api";
import { completionKind, editsOf, fromLspRange, toLocations, toLspRange, toMarkdown } from "./convert";
import { aboutPart, baseName, folderOf, hex, hostPath, isAbsolute, isProjectName, join, thousands } from "./format";
import { LineMap, moved, type Change } from "./lines";
import { keyText, parts, plain, Shortcuts, strokeOf, type Command } from "./menu";
import { fromBuild, fromServer, merge, treeChanges } from "./problems";
import { chooseLanguage } from "./strings";

describe("format", () => {
  it("writes numbers", () => {
    expect([0, 999, 1000, 1234567].map(thousands)).toEqual(["0", "999", "1,000", "1,234,567"]);
    expect([hex(2049), hex(0xcc00), hex(5, 2)]).toEqual(["0801", "CC00", "05"]);
  });
  it("knows names of projects", () => {
    expect(["my-game", "a1"].every(isProjectName)).toBe(true);
    expect(["", "My", "1a", "a b", "a-", "ä"].some(isProjectName)).toBe(false);
  });
  it("takes paths apart", () => {
    expect([baseName("C:\\a\\b c"), baseName("/a/b/"), folderOf("src/x/a.rs"), folderOf("a.rs")]).toEqual(["b c", "b", "src/x", ""]);
    expect([join("", "a"), join("src", "a")]).toEqual(["a", "src/a"]);
  });
  it("writes paths as the tool host does", () => {
    // Monaco's URI of E:/src/game/src/main.rs, and of a file on Linux.
    expect([hostPath({ path: "/e:/src/game/src/main.rs" }), hostPath({ path: "/home/x/main.rs" })]).toEqual(["E:/src/game/src/main.rs", "/home/x/main.rs"]);
    expect(["E:/src", "e:\\x", "/home", "src/main.rs", "E:", ""].map(isAbsolute)).toEqual([true, true, true, false, false, false]);
  });
  it("explains parts", () => {
    expect(aboutPart("my_game", "my-game")).toContain("your code");
    expect(aboutPart("something_new", "my-game")).toBe("");
  });
});

describe("convert", () => {
  it("there and back", () => {
    const r = { start: { line: 0, character: 4 }, end: { line: 2, character: 0 } };
    expect(fromLspRange(r)).toEqual({ startLineNumber: 1, startColumn: 5, endLineNumber: 3, endColumn: 1 });
    expect(toLspRange(fromLspRange(r))).toEqual(r);
  });
  it("hover texts of all kinds", () => {
    expect(toMarkdown([{ language: "rust", value: "fn a()" }, { kind: "markdown", value: "*x*" }, { kind: "plaintext", value: "*x*" }])).toEqual(["```rust\nfn a()\n```", "*x*", "\\*x\\*"]);
  });
  it("completion kinds", () => {
    expect([completionKind(3), completionKind(22), completionKind(undefined), completionKind(99)]).toEqual(["Function", "Struct", "Text", "Text"]);
  });
  it("both kinds of workspace edits", () => {
    const edits = [{ range: { start: { line: 0, character: 0 }, end: { line: 0, character: 1 } }, newText: "x" }];
    const want = [{ uri: "file:///a", edits }];
    expect(editsOf({ changes: { "file:///a": edits } })).toEqual(want);
    expect(editsOf({ documentChanges: [{ textDocument: { uri: "file:///a" }, edits }] })).toEqual(want);
  });
  it("locations and links", () => {
    const range = { start: { line: 1, character: 0 }, end: { line: 1, character: 3 } };
    expect(toLocations(null)).toEqual([]);
    expect(toLocations({ uri: "u", range })[0]?.range.startLineNumber).toBe(2);
    expect(toLocations([{ targetUri: "v", targetRange: range, targetSelectionRange: range }])[0]?.uri).toBe("v");
  });
});

describe("problems", () => {
  const place = { file: "/p/src/main.rs", line: 11, column: 17, endLine: 11, endColumn: 21 };
  const d = (level: Diagnostic["level"], message: string): Diagnostic => ({ level, message, code: null, rendered: message, place });
  it("shows each once, errors first", () => {
    const range = { start: { line: 10, character: 16 }, end: { line: 10, character: 20 } };
    const server = fromServer(place.file, [
      { range, severity: 1, message: "mismatched types\nexpected `u8`" },
      { range, severity: 4, message: "a hint" },
      { range, severity: 2, message: "other" },
    ]);
    const all = merge([fromBuild(d("warning", "unused")), fromBuild(d("error", "mismatched types"))], server);
    expect(all.map((p) => p.message)).toEqual(["mismatched types", "unused", "other"]);
  });
  it("problems without a place", () => {
    expect(fromBuild({ ...d("error", "x"), place: null }).file).toBeNull();
  });
  it("sees what other programs did", () => {
    const f = (path: string, modified: number): Entry => ({ name: path, path, modified, children: null, output: false });
    const dir = (children: Entry[]): Entry => ({ name: "src", path: "src", modified: 0, children, output: false });
    expect(treeChanges([dir([f("src/a", 1), f("src/b", 1)])], [dir([f("src/b", 2), f("src/c", 1)])])).toEqual([
      { path: "src/b", kind: "changed" },
      { path: "src/c", kind: "created" },
      { path: "src/a", kind: "deleted" },
    ]);
  });
});

describe("menus and shortcuts", () => {
  it("takes labels apart", () => {
    expect(parts("Save A&ll")).toEqual(["Save A", "l", "l"]);
    expect(parts("None")).toEqual(["None", "", ""]);
    expect(plain("&New Project…")).toBe("New Project");
  });
  it("writes keys as people know them", () => {
    expect(["ctrl+k ctrl+d", "f5", "ctrl+cancel", "ctrl+.", "shift+ ", " ", "shift++", "ctrl+pagedown"].map(keyText)).toEqual([
      ...["Ctrl+K, Ctrl+D", "F5", "Ctrl+Break", "Ctrl+."],
      ...["Shift+Space", "Space", "Shift++", "Ctrl+PgDn"],
    ]);
  });
  it("writes keys in German as German keyboards do", () => {
    chooseLanguage("de", "de");
    try {
      expect(["ctrl+shift+z", "ctrl+cancel", "shift+ ", "ctrl+space", "ctrl+arrowup", "shift+delete", "f5"].map(keyText)).toEqual([
        ...["Strg+Umschalt+Z", "Strg+Pause", "Umschalt+Leertaste", "Strg+Leertaste"],
        ...["Strg+Pfeil nach oben", "Umschalt+Entf", "F5"],
      ]);
    } finally {
      chooseLanguage("en", "en");
    }
  });
  it("reads keys", () => {
    const e = { key: "S", ctrlKey: true, altKey: false, shiftKey: true };
    expect([strokeOf(e), strokeOf({ ...e, key: "Control" })]).toEqual(["ctrl+shift+s", ""]);
    // Navigate Forward: the key with - on it, whatever Shift writes.
    expect([strokeOf({ ...e, key: "_" }), strokeOf({ ...e, key: "-", shiftKey: false })]).toEqual(["ctrl+shift+-", "ctrl+-"]);
  });
  it("finds commands, also for two strokes", () => {
    const c = (...keys: string[]): Command => ({ label: "", keys, run: () => {} });
    const [format, save, copy] = [c("ctrl+k ctrl+d"), c("ctrl+s", "f2"), { ...c("ctrl+c"), ownKeys: true }];
    const s = new Shortcuts(() => [format, save, copy]);
    expect([s.press("f2"), s.press("ctrl+c"), s.press("ctrl+d")]).toEqual([save, null, null]);
    expect([s.press("ctrl+k"), s.press(""), s.press("ctrl+d")]).toEqual(["waiting", null, format]);
    // A wrong second stroke does nothing, and then all is as before.
    expect([s.press("ctrl+k"), s.press("ctrl+s"), s.press("ctrl+s")]).toEqual(["waiting", "waiting", save]);
  });
});

describe("lines", () => {
  const change = (l1: number, c1: number, l2: number, c2: number, text: string): Change => ({ range: { startLineNumber: l1, startColumn: c1, endLineNumber: l2, endColumn: c2 }, text });
  /** Does the same with a real text, whose lines say where they come from. */
  const same = (c: Change) => {
    const map = new LineMap(5);
    map.change(c);
    return [1, 2, 3, 4, 5].map((l) => map.toEditor(l));
  };
  it("follow what somebody types", () => {
    expect(same(change(2, 3, 2, 3, "x"))).toEqual([1, 2, 3, 4, 5]);
    expect(same(change(2, 9, 2, 9, "\n    "))).toEqual([1, 2, 4, 5, 6]);
    expect(same(change(2, 1, 2, 1, "new\n"))).toEqual([1, 3, 4, 5, 6]);
    expect(same(change(2, 1, 4, 1, ""))).toEqual([1, 0, 0, 2, 3]);
    expect(same(change(2, 5, 4, 2, "x"))).toEqual([1, 2, 0, 0, 3]);
    expect(same(change(1, 1, 1, 1, "a\nb\n"))).toEqual([3, 4, 5, 6, 7]);
  });
  it("know what is new", () => {
    const map = new LineMap(3);
    map.change(change(1, 5, 1, 5, "\nnew"));
    expect([1, 2, 3, 4, 5].map((l) => map.toBuilt(l))).toEqual([1, 0, 2, 3, 0]);
  });
  it("carry breakpoints along", () => {
    expect([1, 2, 3].map((l) => moved(l, change(2, 1, 2, 1, "new\n")))).toEqual([1, 3, 4]);
    expect([1, 2, 3, 4, 5].map((l) => moved(l, change(2, 5, 4, 2, "")))).toEqual([1, 2, 2, 2, 3]);
    expect([1, 2].map((l) => moved(l, change(1, 1, 2, 1, "")))).toEqual([1, 1]);
  });
});

describe("markdown", async () => {
  const { codeLanguage, linkOf } = await import("./markdown.svelte");
  it("follows links", () => {
    expect(linkOf("#how-it-works", "README.md")).toEqual({ kind: "here", anchor: "how-it-works" });
    expect(linkOf("https://vice-emu.sourceforge.io/", "README.md")).toEqual({ kind: "web", url: "https://vice-emu.sourceforge.io/" });
    expect(linkOf("src/main.rs", "README.md")).toEqual({ kind: "file", path: "src/main.rs", anchor: null });
    expect(linkOf("../README.md#the-code", "docs/a.md")).toEqual({ kind: "file", path: "README.md", anchor: "the-code" });
    expect(linkOf("./my%20notes.md", "docs/a.md")).toEqual({ kind: "file", path: "docs/my notes.md", anchor: null });
    expect(linkOf("c.md", "E:/src/game/b.md")).toEqual({ kind: "file", path: "E:/src/game/c.md", anchor: null });
    // Out of the project, and other kinds of addresses, lead nowhere.
    for (const href of ["../raster/README.md", "mailto:x@y.z", "file:///C:/x", "/etc/passwd", "javascript:alert(1)"]) expect(linkOf(href, "README.md")).toEqual({ kind: "none" });
  });
  it("colours code", () => {
    expect(["rust", "toml", "asm", "text", "RS"].map(codeLanguage)).toEqual(["rust", "ini", "mos-asm", null, "rust"]);
  });
});

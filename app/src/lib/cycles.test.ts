// The margin's cycles and the status bar's sum, with the real engine.
import { readFileSync } from "node:fs";
import { beforeAll, expect, test } from "vitest";
import { beside, countCycles, cycleClass, includedNames, sum } from "./cycles.svelte";
import { startEngine } from "./engine";

beforeAll(() => startEngine(readFileSync(new URL("../engine/engine.wasm", import.meta.url))));

const TEXT = `; waits for the line
        .zeropage ptr
.Lwait: lda     $d012           ; 4
        cmp     ptr             ; 3
        bne     .Lwait          ; 2/3
        lda     table,x
        rts`;

test("each line, as the SDK's comments count", () => {
  const c = countCycles(TEXT);
  expect(c.map((x) => x?.[2] ?? "")).toEqual(["", "", "4", "3", "2/3", "4+", "6"]);
});

test("a selection's sum leaves lines without an instruction out", () => {
  const c = countCycles(TEXT);
  expect(sum(c, 1, 5)).toEqual({ least: 9, most: 11, lines: 3 });
  expect(sum(c, 6, 7)).toEqual({ least: 10, most: 11, lines: 2 });
});

test("a class for each count", () => {
  expect([cycleClass("4"), cycleClass("4+"), cycleClass("2/3")]).toEqual(["cyc-4", "cyc-4p", "cyc-2s3"]);
});

test("names from an included file count too", () => {
  const text = `        .include "drive.inc"   ; the KERNAL's variables
        lda     status`;
  expect(includedNames(text)).toEqual(["drive.inc"]);
  expect(countCycles(text)[1]?.[2]).toBe("4");
  expect(countCycles(text, { "drive.inc": "        .set    status, $90" })[1]?.[2]).toBe("3");
});

test("an include's path beside the file", () => {
  expect(beside("E:/src/game/src", "drive.inc")).toBe("E:/src/game/src/drive.inc");
  expect(beside("E:/src/game/src", "../asm/./x.inc")).toBe("E:/src/game/asm/x.inc");
  expect(beside("/home/a/src", "x.inc")).toBe("/home/a/src/x.inc");
});

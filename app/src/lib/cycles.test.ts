// The margin's cycles and the status bar's sum, with the real engine.
import { readFileSync } from "node:fs";
import { beforeAll, expect, test } from "vitest";
import { countCycles, cycleClass, sum } from "./cycles.svelte";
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

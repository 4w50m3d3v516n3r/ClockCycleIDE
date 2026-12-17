import { readFileSync } from "node:fs";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { ask, EngineError, startEngine } from "./engine";

beforeAll(() => startEngine(readFileSync(new URL("../engine/engine.wasm", import.meta.url))));
afterAll(() => ask({ ask: "language", german: false }));

const newer = () => {
  try {
    ask({ ask: "readPicture", text: "(format: 99)" });
  } catch (e) {
    return (e as EngineError).message;
  }
  return "no error";
};

// The engine's messages come from Rust (cc-lang): the window tells it the language once, when it starts.
describe("the engine's messages", () => {
  it("are English, or German when the window speaks German", () => {
    expect(newer()).toBe("this file comes from a newer ClockCycleIDE");
    ask({ ask: "language", german: true });
    expect(newer()).toBe("diese Datei stammt von einer neueren ClockCycleIDE");
  });
});

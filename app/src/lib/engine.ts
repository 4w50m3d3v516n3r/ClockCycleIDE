// The editors' engine: Rust as WebAssembly (crates/cc-web). It is asked and answers at once.
import url from "../engine/engine.wasm?url";

interface Exports {
  memory: WebAssembly.Memory;
  room(bytes: number): number;
  answer_to(at: number, bytes: number): bigint;
  done(at: number, bytes: number): void;
}

/** What the engine says is wrong. With a place if it is about a file's text. */
export class EngineError extends Error {
  readonly line: number | undefined;
  readonly column: number | undefined;
  constructor(e: { text: string; line?: number; column?: number }) {
    super(e.text);
    this.line = e.line;
    this.column = e.column;
  }
}

let engine: Exports | null = null;

export async function startEngine(bytes?: BufferSource): Promise<void> {
  const code = bytes ?? (await (await fetch(url)).arrayBuffer());
  engine ??= (await WebAssembly.instantiate(code)).instance.exports as unknown as Exports;
  // Its messages in the window's language, chosen before anything was loaded (main.ts).
  ask({ ask: "language", german: typeof document !== "undefined" && document.documentElement.lang === "de" });
}

export function ask<T>(question: { ask: string } & Record<string, unknown>): T {
  const e = engine!;
  const q = new TextEncoder().encode(JSON.stringify(question));
  const at = e.room(q.length);
  new Uint8Array(e.memory.buffer, at, q.length).set(q);
  const packed = e.answer_to(at, q.length);
  const [where, length] = [Number(packed >> 32n), Number(packed & 0xffffffffn)];
  // The memory may have grown meanwhile: look at it anew.
  const answer = JSON.parse(new TextDecoder().decode(new Uint8Array(e.memory.buffer, where, length))) as { ok: T } | { error: { text: string } };
  e.done(where, length);
  if ("error" in answer) throw new EngineError(answer.error);
  return answer.ok;
}

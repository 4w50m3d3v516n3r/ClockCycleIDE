// The cycles of a `.s` file's lines, for the editor's margin and the status bar. `cc-6502` counts them
// (`timing.rs`), the same way the SDK's comments do: `4`, `4+` (a page crossed), `2/3` (a branch).

import { ask } from "./engine";

/** Fewest, most, and as the margin shows it; null where a line has no instruction. */
export type LineCycles = [number, number, string] | null;

export function countCycles(text: string): LineCycles[] {
  return ask<LineCycles[]>({ ask: "cycles", text });
}

/** The selected lines' sum, for the status bar; null without a `.s` file. */
export const selected = $state<{ sum: { least: number; most: number; lines: number } | null }>({ sum: null });

export function sum(counts: LineCycles[], first: number, last: number): { least: number; most: number; lines: number } {
  let least = 0, most = 0, lines = 0;
  for (const c of counts.slice(first - 1, last)) {
    if (!c) continue;
    least += c[0];
    most += c[1];
    lines += 1;
  }
  return { least, most, lines };
}

/** A CSS class for a count: `4+` → `cyc-4p`, `2/3` → `cyc-2s3`. */
export const cycleClass = (text: string): string => `cyc-${text.replace("+", "p").replace("/", "s")}`;

const made = new Set<string>();
let sheet: HTMLStyleElement | null = null;

/** Monaco draws a margin's text only through a class: one rule for each count that occurs. */
export function styleFor(text: string): string {
  const name = cycleClass(text);
  if (!made.has(name)) {
    made.add(name);
    sheet ??= document.head.appendChild(document.createElement("style"));
    sheet.append(`.monaco-editor .${name}::before { content: "${text}"; }\n`);
  }
  return name;
}

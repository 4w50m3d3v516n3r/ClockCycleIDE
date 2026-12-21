// The cycles of a `.s` file's lines, for the editor's margin and the status bar. `cc-6502` counts them
// (`timing.rs`), the same way the SDK's comments do: `4`, `4+` (a page crossed), `2/3` (a branch).

import { ask } from "./engine";

/** Fewest, most, and as the margin shows it; null where a line has no instruction. */
export type LineCycles = [number, number, string] | null;

/** `includes`: the texts of the files that `text` includes, by the names in its `.include` lines. Their
 *  constants count too: `.set status, $90` in `drive.inc` makes `lda status` a zero page access. */
export function countCycles(text: string, includes: Record<string, string> = {}): LineCycles[] {
  return ask<LineCycles[]>({ ask: "cycles", text, includes });
}

/** The names in a text's `.include "…"` lines. */
export function includedNames(text: string): string[] {
  return [...text.matchAll(/^[ \t]*\.include[ \t]+"([^"]+)"/gm)].map((m) => m[1] ?? "");
}

/** A name of an `.include` as a path beside the file in `dir`, with `..` resolved. */
export function beside(dir: string, name: string): string {
  const out: string[] = [];
  for (const part of `${dir}/${name}`.split("/")) {
    if (part === "..") out.pop();
    else if (part !== ".") out.push(part);
  }
  return out.join("/");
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

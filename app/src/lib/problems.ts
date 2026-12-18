// The list of problems: from the last build, and from rust-analyzer while typing.
import type { Diagnostic, Entry, Level } from "./api";
import type { LspDiagnostic } from "./convert";

export interface Problem {
  level: Level;
  message: string;
  code: string | null;
  /** The compiler's whole text, with the source around it. */
  rendered: string;
  /** The tool host's path, or null. */
  file: string | null;
  line: number;
  column: number;
  endLine: number;
  endColumn: number;
}

/** The memory plan's findings have no place in a file. */
export const fromPlan = (message: string): Problem => ({ level: "warning", message, code: null, rendered: message, file: null, line: 1, column: 1, endLine: 1, endColumn: 1 });

export function fromBuild(d: Diagnostic): Problem {
  const p = d.place;
  return {
    level: d.level, message: d.message, code: d.code, rendered: d.rendered,
    file: p?.file ?? null, line: p?.line ?? 0, column: p?.column ?? 0, endLine: p?.endLine ?? 0, endColumn: p?.endColumn ?? 0,
  };
}

/** Hints (severity 4) are for the editor only. */
export function fromServer(file: string, all: LspDiagnostic[]): Problem[] {
  return all
    .filter((d) => (d.severity ?? 1) <= 3)
    .map((d) => ({
      level: d.severity === 2 ? "warning" : d.severity === 3 ? "note" : "error",
      message: d.message, code: d.code === undefined ? null : String(d.code), rendered: d.data?.rendered ?? d.message,
      file, line: d.range.start.line + 1, column: d.range.start.character + 1, endLine: d.range.end.line + 1, endColumn: d.range.end.character + 1,
    }));
}

const RANK: Record<Level, number> = { error: 0, warning: 1, note: 2 };
/** rust-analyzer adds lines to the compiler's message; the first is the same. */
const same = (p: Problem) => `${p.file}:${p.line}:${p.message.split("\n")[0]}`;

/** Both lists as one: errors first, each problem once. */
export function merge(build: Problem[], server: Problem[]): Problem[] {
  const seen = new Set<string>();
  return [...build, ...server]
    .filter((p) => !seen.has(same(p)) && seen.add(same(p)))
    .sort((a, b) => RANK[a.level] - RANK[b.level] || (a.file ?? "").localeCompare(b.file ?? "") || a.line - b.line || a.column - b.column);
}

export const count = (all: Problem[], level: Level): number => all.filter((p) => p.level === level).length;

export interface Change { path: string; kind: "created" | "changed" | "deleted" }

const files = (tree: Entry[]): [string, number][] => tree.flatMap((e) => (e.children ? files(e.children) : [[e.path, e.modified] as [string, number]]));

/** What other programs did to the project's files between two looks. */
export function treeChanges(before: Entry[], after: Entry[]): Change[] {
  const old = new Map(files(before));
  const now = files(after);
  const changes: Change[] = [];
  for (const [path, modified] of now) {
    const was = old.get(path);
    if (was === undefined) changes.push({ path, kind: "created" });
    else if (was !== modified) changes.push({ path, kind: "changed" });
    old.delete(path);
  }
  for (const path of old.keys()) changes.push({ path, kind: "deleted" });
  return changes;
}

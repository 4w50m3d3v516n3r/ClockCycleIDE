// Between the language server protocol (lines and columns from 0) and Monaco (from 1).
import type { languages, IRange, IPosition, editor } from "monaco-editor";

export interface LspPosition { line: number; character: number }
export interface LspRange { start: LspPosition; end: LspPosition }
export interface LspTextEdit { range: LspRange; newText: string }
export interface LspLocation { uri: string; range: LspRange }
export interface LspLink { targetUri: string; targetRange: LspRange; targetSelectionRange: LspRange; originSelectionRange?: LspRange }
export interface LspDiagnostic {
  range: LspRange;
  severity?: number;
  code?: string | number;
  source?: string;
  message: string;
  tags?: number[];
  data?: { rendered?: string };
}
export interface LspWorkspaceEdit {
  changes?: Record<string, LspTextEdit[]>;
  documentChanges?: { textDocument: { uri: string }; edits: LspTextEdit[] }[];
}
export interface LspMarkup { kind?: string; language?: string; value: string }

export const toLspPosition = (p: IPosition): LspPosition => ({ line: p.lineNumber - 1, character: p.column - 1 });

export const toLspRange = (r: IRange): LspRange => ({
  start: { line: r.startLineNumber - 1, character: r.startColumn - 1 },
  end: { line: r.endLineNumber - 1, character: r.endColumn - 1 },
});

export const fromLspRange = (r: LspRange): IRange => ({
  startLineNumber: r.start.line + 1,
  startColumn: r.start.character + 1,
  endLineNumber: r.end.line + 1,
  endColumn: r.end.character + 1,
});

/** Monaco's changes come with the last one first, so each fits the text after the ones before. */
export const toLspChanges = (changes: readonly editor.IModelContentChange[]) => changes.map((c) => ({ range: toLspRange(c.range), text: c.text }));

/** Hover texts come as a string, as code in a language, or as Markdown. */
export function toMarkdown(c: string | LspMarkup | (string | LspMarkup)[]): string[] {
  if (Array.isArray(c)) return c.flatMap(toMarkdown);
  if (typeof c === "string") return [c];
  if (c.language) return ["```" + c.language + "\n" + c.value + "\n```"];
  return [c.kind === "plaintext" ? c.value.replace(/[\\`*_{}[\]()#+\-.!<>|]/g, "\\$&") : c.value];
}

// The protocol's kinds of completions, in its order, and Monaco's names for them.
const KINDS: (keyof typeof languages.CompletionItemKind)[] = [
  "Text", "Method", "Function", "Constructor", "Field", "Variable", "Class", "Interface", "Module", "Property", "Unit", "Value", "Enum",
  "Keyword", "Snippet", "Color", "File", "Reference", "Folder", "EnumMember", "Constant", "Struct", "Event", "Operator", "TypeParameter",
];
export const completionKind = (kind: number | undefined): keyof typeof languages.CompletionItemKind => KINDS[(kind ?? 1) - 1] ?? "Text";

/** All edits of a change, by file. */
export function editsOf(e: LspWorkspaceEdit): { uri: string; edits: LspTextEdit[] }[] {
  if (e.documentChanges) return e.documentChanges.filter((d) => d.edits).map((d) => ({ uri: d.textDocument.uri, edits: d.edits }));
  return Object.entries(e.changes ?? {}).map(([uri, edits]) => ({ uri, edits }));
}

export const toLocations = (r: LspLocation | (LspLocation | LspLink)[] | null): { uri: string; range: IRange; full: IRange; origin?: IRange }[] =>
  (r === null ? [] : Array.isArray(r) ? r : [r]).map((l) =>
    "targetUri" in l
      ? {
          uri: l.targetUri,
          range: fromLspRange(l.targetSelectionRange),
          full: fromLspRange(l.targetRange),
          ...(l.originSelectionRange && { origin: fromLspRange(l.originSelectionRange) }),
        }
      : { uri: l.uri, range: fromLspRange(l.range), full: fromLspRange(l.range) },
  );

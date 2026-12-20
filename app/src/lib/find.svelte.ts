// Edit > Find and Replace > Find in Files and Replace in Files, and the window Find Results: as Visual Studio has them.
import { api, type Found, type Hit, type LookIn, type Query } from "./api";
import { dialogs } from "./dialog.svelte";
import { hostPath, thousands } from "./format";
import { ide } from "./ide.svelte";
import { monaco } from "./monaco";
import { t } from "./strings";

/** Where to look, as the dialog offers it. */
export type Where = "project" | "document" | "open" | "sdk";
export type Mode = "find" | "replace";

export interface Form {
  text: string;
  replace: string;
  matchCase: boolean;
  wholeWord: boolean;
  regex: boolean;
  types: string;
  where: Where;
  /** Replace All leaves the changed files open, to look at and to save; else it saves them. */
  keepOpen: boolean;
}

/** One line of Find Results. */
export interface Entry {
  file: string;
  hit: Hit;
}

export interface Results {
  /** What was looked for, as the first line says it. */
  title: string;
  /** Replace All did it; else the replacements are only shown. */
  replaced: boolean;
  files: { file: string; hits: Hit[] }[];
  /** All lines, one after the other, for F8. */
  entries: Entry[];
  searched: number;
  more: boolean;
}

const HISTORY = 20;
/** The Rust side lists no more (`cc_project::find::MOST_HITS`). */
export const MOST_HITS = 10_000;
const KEPT: (keyof Form)[] = ["matchCase", "wholeWord", "regex", "types", "where", "keepOpen"];
export const TYPES = ["*.*", "*.rs", "*.rs;*.s", "*.s", "*.md", "*.toml", "*.ron", "!*.ron"];

/** The editor's selection or the word at the cursor: what Visual Studio puts into "Find what". */
export function wordAtCursor(): string {
  const e = ide.editor;
  const model = e?.getModel();
  const s = e?.getSelection();
  if (!model || !s || !ide.active || ide.active.designing || ide.active.reading) return "";
  if (!s.isEmpty()) return s.startLineNumber === s.endLineNumber ? model.getValueInRange(s) : "";
  return model.getWordAtPosition(s.getStartPosition())?.word ?? "";
}

class Finder {
  /** The dialog, if it is open. */
  mode = $state<Mode | null>(null);
  form = $state<Form>({ text: "", replace: "", matchCase: false, wholeWord: false, regex: false, types: "*.*", where: "project", keepOpen: true, ...this.#kept() });
  /** What was looked for before, the newest first. */
  texts = $state<string[]>(this.#saved().texts ?? []);
  replacements = $state<string[]>(this.#saved().replacements ?? []);
  results = $state.raw<Results | null>(null);
  /** The line of Find Results gone to last. */
  current = $state(-1);
  busy = $state(false);

  #saved(): { texts?: string[]; replacements?: string[]; form?: Partial<Form> } {
    try {
      return JSON.parse(localStorage.getItem("find") ?? "{}");
    } catch {
      return {};
    }
  }

  #kept(): Partial<Form> {
    const f = this.#saved().form ?? {};
    return Object.fromEntries(KEPT.filter((k) => k in f).map((k) => [k, f[k]]));
  }

  #remember(): void {
    const remember = (list: string[], s: string) => (s ? [s, ...list.filter((x) => x !== s)].slice(0, HISTORY) : list);
    this.texts = remember(this.texts, this.form.text);
    if (this.mode === "replace") this.replacements = remember(this.replacements, this.form.replace);
    const form = Object.fromEntries(KEPT.map((k) => [k, this.form[k]]));
    localStorage.setItem("find", JSON.stringify({ texts: this.texts, replacements: this.replacements, form }));
  }

  /** Ctrl+Shift+F and Ctrl+Shift+H. */
  show(mode: Mode): void {
    const word = wordAtCursor();
    if (word) this.form.text = word;
    else if (!this.form.text) this.form.text = this.texts[0] ?? "";
    // The SDK can't be changed.
    if (mode === "replace" && this.form.where === "sdk") this.form.where = "project";
    this.mode = mode;
  }

  close(): void {
    this.mode = null;
  }

  #query(replace: boolean): Query {
    const f = this.form;
    return { text: f.text, matchCase: f.matchCase, wholeWord: f.wholeWord, regex: f.regex, types: f.types.trim(), replace: replace ? f.replace : null };
  }

  /** What the Rust side searches, and the editor's texts that count instead of the disk's. */
  #where(): [LookIn, [string, string][]] {
    const text = (d: { model: { uri: { path: string }; getValue: () => string } }): [string, string] => [hostPath(d.model.uri), d.model.getValue()];
    switch (this.form.where) {
      case "document":
        return ["documents", ide.active ? [text(ide.active)] : []];
      case "open":
        return ["documents", ide.tabs.map(text)];
      case "sdk":
        return ["sdk", []];
      default:
        return ["project", ide.tabs.filter((d) => d.dirty && d.path !== null).map(text)];
    }
  }

  #title(replace: boolean): string {
    const f = this.form;
    const how = [f.matchCase && t.matchCase, f.wholeWord && t.wholeWord, f.regex && t.regularExpressions].filter((x): x is string => !!x).map((x) => x.replace("&", ""));
    const where = t.lookIns[f.where];
    return replace ? t.replaceTitle(f.text, f.replace, how, where, f.types) : t.findTitle(f.text, how, where, f.types);
  }

  async #search(replace: boolean): Promise<Found | null> {
    const [lookIn, documents] = this.#where();
    this.busy = true;
    ide.status = t.searching;
    try {
      return await api.findInFiles(this.#query(replace), lookIn, documents);
    } catch (e) {
      ide.status = "";
      await dialogs.tell(t.findInFiles, e);
      return null;
    } finally {
      this.busy = false;
    }
  }

  #show(found: Found, title: string, replaced: boolean): void {
    const entries = found.files.flatMap((f) => f.hits.map((hit) => ({ file: f.file, hit })));
    this.results = { title, replaced, files: found.files, entries, searched: found.searched, more: found.more };
    this.current = -1;
    ide.showPanel("find");
  }

  /** Find All: in Replace in Files it shows what would change, and changes nothing. */
  async findAll(): Promise<void> {
    if (!this.form.text || this.busy) return;
    const replace = this.mode === "replace";
    this.#remember();
    this.mode = null;
    const found = await this.#search(replace);
    if (!found) return;
    this.#show(found, this.#title(replace), false);
    const lines = found.files.reduce((n, f) => n + new Set(f.hits.map((h) => h.line)).size, 0);
    ide.status = lines ? t.foundStatus(thousands(lines), thousands(found.files.length)) : t.notFound;
  }

  /** Replace All: each file changes in the editor, as one step that Undo takes back. */
  async replaceAll(): Promise<void> {
    if (!this.form.text || this.busy || this.form.where === "sdk") return;
    this.#remember();
    this.mode = null;
    const found = await this.#search(true);
    if (!found) return;
    let count = 0;
    let files = 0;
    const failed: string[] = [];
    for (const f of found.files) {
      const edits = f.hits.map((h) => ({ range: { startLineNumber: h.line, startColumn: h.column, endLineNumber: h.endLine, endColumn: h.endColumn }, text: h.replacement ?? "" }));
      if (await ide.editFile(f.file, edits, this.form.keepOpen)) {
        count += edits.length;
        files++;
      } else failed.push(ide.inProject(f.file) ?? f.file);
    }
    this.#show(found, this.#title(true), true);
    ide.status = count ? t.replacedStatus(thousands(count), thousands(files)) : t.notFound;
    if (failed.length) await dialogs.tell(t.replaceInFiles, t.notReplaced(failed.join(", ")));
  }

  /** A line of Find Results in the editor. */
  async go(i: number): Promise<void> {
    const e = this.results?.entries[i];
    if (!e) return;
    this.current = i;
    const h = e.hit;
    // After Replace All the match is the replacement.
    const end =
      this.results!.replaced && h.replacement !== null
        ? h.replacement.includes("\n")
          ? { endLineNumber: h.line, endColumn: h.column }
          : { endLineNumber: h.line, endColumn: h.column + h.replacement.length }
        : { endLineNumber: h.endLine, endColumn: h.endColumn };
    await ide.openUri(monaco.Uri.file(e.file).toString(), { startLineNumber: h.line, startColumn: h.column, ...end });
  }

  /** F8 and Shift+F8 while Find Results is shown: round and round. */
  async next(step: 1 | -1): Promise<void> {
    const n = this.results?.entries.length ?? 0;
    if (!n) return;
    await this.go(this.current < 0 ? (step > 0 ? 0 : n - 1) : (this.current + step + n) % n);
  }

  clear(): void {
    this.results = null;
    this.current = -1;
  }
}

export const finder = new Finder();
ide.onClose.add(() => finder.clear());

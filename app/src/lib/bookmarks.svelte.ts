// Edit > Bookmarks and View > Bookmark Window: lines to come back to, as Visual Studio has them. They are the
// person's, kept for each project in `.clockcycle/bookmarks.json`, and they move with the lines while somebody types.
import { api } from "./api";
import { moved, type Change } from "./lines";
import { t } from "./strings";

export interface Bookmark {
  id: number;
  /** By the tool host's path, as the editor knows the file. */
  file: string;
  line: number;
  name: string;
}

/** How the project's paths are written in the file, and read again. */
export interface Paths {
  inProject: (file: string) => string | null;
  onHost: (path: string) => string;
}

/** How long after a change they are written. */
const SAVE_AFTER = 500;

export class Bookmarks {
  all = $state.raw<Bookmark[]>([]);
  /** The one gone to last: Next goes on from it. */
  current = $state<number | null>(null);
  #paths: Paths | null = null;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** For tests: writes nothing. */
  #store: { load: () => Promise<unknown>; save: (v: unknown) => Promise<void> };

  constructor(store = { load: () => api.projectState.load("bookmarks"), save: (v: unknown) => api.projectState.save("bookmarks", v) }) {
    this.#store = store;
  }

  async open(paths: Paths): Promise<void> {
    this.#paths = paths;
    const saved = (await this.#store.load().catch(() => null)) as { bookmarks?: Omit<Bookmark, "id">[] } | null;
    this.all = (saved?.bookmarks ?? []).map((b, i) => ({ ...b, file: paths.onHost(b.file), id: i + 1 }));
    this.current = null;
  }

  async close(): Promise<void> {
    if (this.#timer) await this.#write();
    this.#paths = null;
    this.all = [];
    this.current = null;
  }

  #change(all: Bookmark[]): void {
    this.all = all;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => void this.#write(), SAVE_AFTER);
  }

  async #write(): Promise<void> {
    clearTimeout(this.#timer);
    this.#timer = undefined;
    const p = this.#paths;
    if (!p) return;
    const bookmarks = this.all.map(({ file, line, name }) => ({ file: p.inProject(file) ?? file, line, name }));
    await this.#store.save({ bookmarks }).catch(() => {});
  }

  inFile(file: string): Bookmark[] {
    return this.all.filter((b) => b.file === file);
  }

  at(file: string, line: number): Bookmark | undefined {
    return this.all.find((b) => b.file === file && b.line === line);
  }

  /** Edit > Bookmarks > Toggle Bookmark: one on this line, or none any more. */
  toggle(file: string, line: number): void {
    const there = this.at(file, line);
    if (there) return this.remove(there);
    const id = 1 + Math.max(0, ...this.all.map((b) => b.id));
    // Visual Studio's names: Bookmark1, Bookmark2, the first number that is free.
    const names = new Set(this.all.map((b) => b.name));
    let n = 1;
    while (names.has(t.bookmarkName(n))) n++;
    this.#change([...this.all, { id, file, line, name: t.bookmarkName(n) }]);
    this.current = id;
  }

  remove(b: Bookmark): void {
    if (this.current === b.id) this.current = null;
    this.#change(this.all.filter((x) => x.id !== b.id));
  }

  rename(b: Bookmark, name: string): void {
    this.#change(this.all.map((x) => (x.id === b.id ? { ...x, name } : x)));
  }

  clear(): void {
    this.current = null;
    this.#change([]);
  }

  /** Next or Previous Bookmark, in the window's order, round and round. From the one on this line, or the last one gone to. */
  next(step: 1 | -1, here: { file: string; line: number } | null): Bookmark | null {
    const n = this.all.length;
    if (!n) return null;
    const on = here ? this.at(here.file, here.line) : undefined;
    const from = this.all.findIndex((b) => b.id === (on?.id ?? this.current));
    const i = from < 0 ? (step > 0 ? 0 : n - 1) : (from + step + n) % n;
    const b = this.all[i]!;
    this.current = b.id;
    return b;
  }

  /** Lines move while somebody types; a bookmark on a line that goes stays where the change is. */
  typed(file: string, changes: readonly Change[]): void {
    for (const c of changes) {
      if (!this.all.some((b) => b.file === file && moved(b.line, c) !== b.line)) continue;
      const all = this.all.map((b) => (b.file === file ? { ...b, line: moved(b.line, c) } : b));
      // Two on one line are one.
      this.#change(all.filter((b, i) => all.findIndex((x) => x.file === b.file && x.line === b.line) === i));
    }
  }
}

export const bookmarks = new Bookmarks();

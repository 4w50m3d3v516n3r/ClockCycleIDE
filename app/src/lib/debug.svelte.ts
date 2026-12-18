// The debugger as the window sees it. The work is done in crates/cc-debug.
import type { editor } from "monaco-editor";
import { api, type Abilities, type Bank, type Bound, type BreakKind, type Breakpoint, type Built, type CodeLine, type Notice, type RegisterName, type Registers, type Shown, type Step, type Stopped, type Target } from "./api";
import { dialogs } from "./dialog.svelte";
import { hostPath } from "./format";
import { LineMap, moved, type Change } from "./lines";
import { t } from "./strings";

/** What the debugger needs from the rest of the window. */
export interface Window {
  /** Opens a file at a line. false: there is no such file. */
  show: (file: string, line: number) => Promise<boolean>;
  /** The disassembly comes to the front. */
  showCode: () => void;
  codeInFront: () => boolean;
  status: (text: string) => void;
  /** Counts the changes of the status line: the same text can come twice. */
  statusChanges: () => number;
  /** Full path, as the tool host writes it -> the one in the project, or null. And back. */
  inProject: (file: string) => string | null;
  onHost: (path: string) => string;
}

/** A value, and whether it was another one at the last stop. */
export type Row = Shown & { changed: boolean };

type LineBreak = Breakpoint & { kind: "line" };
export type NewBreakpoint = BreakKind & Partial<Omit<Breakpoint, "id">>;
type State = "off" | "starting" | "running" | "stopped";
const ALL: Abilities = { breakpoints: true, steps: true, registers: true, banks: true, history: true, screen: true };
/** How long after a change breakpoints and watches are written. */
const SAVE_AFTER = 500;

class Debug {
  state = $state<State>("off");
  stopped = $state.raw<Stopped | null>(null);
  /** The frame that the windows show. */
  frame = $state(0);
  /** Higher whenever the values must be read anew. */
  round = $state(0);
  breakpoints = $state.raw<Breakpoint[]>([]);
  #bounds = $state.raw<Map<number, Bound>>(new Map());
  watches = $state.raw<string[]>([]);
  /** The breakpoint that the dialog shows. */
  editing = $state.raw<Breakpoint | null>(null);
  options = $state.raw<{ onlyOurs: boolean; interrupts: boolean }>({ onlyOurs: true, interrupts: false, ...JSON.parse(localStorage.getItem("debug") ?? "{}") });
  registersBefore = $state.raw<Registers | null>(null);
  /** Of the C64 being debugged: an Ultimate can't do everything VICE can. */
  abilities = $state.raw<Abilities>(ALL);

  #window: Window | null = null;
  /** Notices of an older session mean nothing any more. */
  #session = 0;
  /** For each open file, where its lines are in the program. */
  #lines = $state.raw<Map<string, LineMap>>(new Map());
  #before = new Map<string, string>();
  #now = new Map<string, string>();
  #then: (() => Promise<unknown>) | null = null;

  get on(): boolean {
    return this.state !== "off";
  }

  get isStopped(): boolean {
    return this.state === "stopped";
  }

  // --- a project

  async open(window: Window): Promise<void> {
    this.#window = window;
    const saved = (await api.debug.load().catch(() => null)) as { breakpoints?: Breakpoint[]; watches?: string[] } | null;
    this.breakpoints = (saved?.breakpoints ?? []).map((b, i) => ({ ...b, id: i + 1, ...(b.kind === "line" && { file: window.onHost(b.file) }) }));
    this.watches = saved?.watches ?? [];
  }

  async close(): Promise<void> {
    if (this.on) await this.end(true);
    if (this.#timer) await this.#write();
    this.#window = null;
    this.breakpoints = [];
    this.watches = [];
    this.#lines = new Map();
  }

  #timer: ReturnType<typeof setTimeout> | undefined;
  #save(): void {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => void this.#write(), SAVE_AFTER);
  }

  async #write(): Promise<void> {
    clearTimeout(this.#timer);
    this.#timer = undefined;
    const breakpoints = this.breakpoints.map((b) => (b.kind === "line" ? { ...b, file: this.#window?.inProject(b.file) ?? b.file } : b));
    await api.debug.save({ breakpoints, watches: this.watches }).catch(() => {});
  }

  // --- lines

  opened(model: editor.ITextModel): void {
    if (!this.#lines.has(hostPath(model.uri))) this.#lines.set(hostPath(model.uri), new LineMap(model.getLineCount()));
  }

  typed(file: string, changes: readonly Change[]): void {
    for (const c of changes) {
      this.#lines.get(file)?.change(c);
      if (this.breakpoints.some((b) => b.kind === "line" && b.file === file && moved(b.line, c) !== b.line)) {
        this.breakpoints = this.breakpoints.map((b) => (b.kind === "line" && b.file === file ? { ...b, line: moved(b.line, c) } : b));
        this.#save();
      }
    }
  }

  /** What was typed since the last save is gone. */
  forgotten(file: string): void {
    this.#lines.delete(file);
  }

  /** These are the texts that are built now. */
  building(models: editor.ITextModel[]): void {
    this.#lines = new Map(models.map((m) => [hostPath(m.uri), new LineMap(m.getLineCount())]));
  }

  #toBuilt = (file: string, line: number): number => this.#lines.get(file)?.toBuilt(line) ?? line;
  toEditor = (file: string, line: number): number => this.#lines.get(file)?.toEditor(line) ?? line;

  // --- breakpoints

  bound(b: Breakpoint): Bound | null {
    return this.on ? (this.#bounds.get(b.id) ?? null) : null;
  }

  /** Where the editor shows it. While the program runs: at the line that it really is. */
  lineOf(b: LineBreak): number {
    const line = this.bound(b)?.line;
    return (line && this.toEditor(b.file, line)) || b.line;
  }

  inFile(file: string): LineBreak[] {
    return this.breakpoints.filter((b): b is LineBreak => b.kind === "line" && b.file === file);
  }

  at(file: string, line: number): LineBreak | undefined {
    return this.inFile(file).find((b) => this.lineOf(b) === line);
  }

  atAddress(address: number): Breakpoint | undefined {
    return this.breakpoints.find((b) => b.kind === "address" && b.address === address);
  }

  async #change(all: Breakpoint[]): Promise<void> {
    this.breakpoints = all;
    this.#save();
    await this.#send();
  }

  add(b: NewBreakpoint): Promise<void> {
    const id = 1 + Math.max(0, ...this.breakpoints.map((x) => x.id));
    return this.#change([...this.breakpoints, { enabled: true, condition: "", hits: { rule: "always" }, ...b, id }]);
  }

  set(b: Breakpoint): Promise<void> {
    const known = this.breakpoints.some((x) => x.id === b.id);
    return known ? this.#change(this.breakpoints.map((x) => (x.id === b.id ? b : x))) : this.add(b);
  }

  remove(b: Breakpoint): Promise<void> {
    return this.#change(this.breakpoints.filter((x) => x.id !== b.id));
  }

  toggle(b: BreakKind): Promise<void> {
    const there = b.kind === "line" ? this.at(b.file, b.line) : b.kind === "address" ? this.atAddress(b.address) : undefined;
    return there ? this.remove(there) : this.add(b);
  }

  async removeAll(): Promise<void> {
    const answer = await dialogs.ask(t.deleteBreakpoints, t.deleteBreakpointsAsk, [{ id: "yes", label: t.remove, danger: true }]);
    if (answer === "yes") await this.#change([]);
  }

  enableAll(enabled: boolean): Promise<void> {
    return this.#change(this.breakpoints.map((b) => ({ ...b, enabled })));
  }

  /** For the debugger, with the lines of the program that was built. */
  #wishes(): Breakpoint[] {
    return this.breakpoints.flatMap((b): Breakpoint[] => {
      if (b.kind !== "line") return [b];
      const line = this.#toBuilt(b.file, b.line);
      return line ? [{ ...b, line }] : [];
    });
  }

  #accept(all: Bound[]): void {
    const bounds = new Map(all.map((b) => [b.id, b]));
    for (const b of this.breakpoints) if (!bounds.has(b.id)) bounds.set(b.id, { id: b.id, line: null, addresses: [], problem: t.newLine, count: 0 });
    this.#bounds = bounds;
  }

  #sending: Promise<unknown> = Promise.resolve();
  /** One after the other: the last one counts. */
  #send(): Promise<void> {
    const done = this.#sending.then(async () => {
      if (!this.on || this.state === "starting") return;
      const session = this.#session;
      const all = await api.debug.breakpoints(this.#wishes());
      if (session === this.#session) this.#accept(all);
    });
    this.#sending = done.catch(() => {});
    return this.#try(done);
  }

  // --- the program

  /** Starts what was built. `to`: it runs until this place and stops there. */
  async start(built: Built, how: "run" | "step" | "attach", to?: BreakKind, target: Target = { kind: "ide" }): Promise<void> {
    const session = ++this.#session;
    this.state = "starting";
    this.#clear();
    this.#then = to ? () => this.#runTo(to) : null;
    const on = (n: Notice) => session === this.#session && this.#hear(n);
    const options: [boolean, boolean] = [this.options.onlyOurs, this.options.interrupts];
    try {
      const all =
        how === "attach"
          ? await api.debug.connect(built, target, this.#wishes(), options, on)
          : await api.debug.start(built, how === "step" || !!to, this.#wishes(), options, on);
      if (session !== this.#session) return;
      this.abilities = await api.debug.abilities().catch(() => ALL);
      this.#accept(all);
      if (this.state === "starting") this.state = "running";
    } catch (e) {
      if (session === this.#session) this.state = "off";
      throw e;
    }
  }

  /** `close`: with VICE. */
  /** `text` comes into the status line when VICE is done, unless something else has come there meanwhile. */
  async end(close: boolean, text = close ? "" : t.running): Promise<void> {
    this.#session++;
    this.state = "off";
    this.#clear();
    const before = this.#window?.statusChanges();
    // Closing VICE can take seconds. A new build may have begun by then.
    await api.debug.end(close).catch(() => {});
    if (this.#window?.statusChanges() === before) this.#window?.status(text);
  }

  #clear(): void {
    this.abilities = ALL;
    this.stopped = null;
    this.frame = 0;
    this.registersBefore = null;
    this.#bounds = new Map();
    this.#before = new Map();
    this.#now = new Map();
  }

  #hear(n: Notice): void {
    if (n.event === "breakpoints") this.#accept(n.all);
    else if (n.event === "running") {
      if (this.state === "starting") return;
      this.state = "running";
      this.#window?.status(t.debugRunning);
    } else if (n.event === "ended") {
      void this.end(false, n.text);
    } else {
      const then = this.#then;
      this.#then = null;
      if (then && n.reason === "step") void this.#try(then());
      else void this.#stop(n);
    }
  }

  async #stop(s: Stopped): Promise<void> {
    this.registersBefore = this.stopped?.registers ?? null;
    this.#before = this.#now;
    this.#now = new Map();
    this.stopped = s;
    this.frame = s.frame;
    this.state = "stopped";
    this.round++;
    const names = s.breakpoints.map((id) => this.breakpoints.find((b) => b.id === id)).filter((b) => !!b);
    const what = s.reason === "breakpoint" ? t.stoppedAt(names.map((b) => this.describe(b)).join(", ")) : t.stoppedBy[s.reason];
    this.#window?.status(s.text ? `${what}. ${s.text}` : what);
    await this.showFrame(this.frame);
  }

  /** The editor goes to a line of the program, as it was built. */
  async showLine(file: string, line: number): Promise<void> {
    const there = this.toEditor(file, line);
    if (there) await this.#window?.show(file, there);
  }

  /** The editor goes to a function of the call stack, and the windows show its variables. */
  async showFrame(i: number): Promise<void> {
    const f = this.stopped?.frames[i];
    if (!f || !this.#window) return;
    if (this.frame !== i) {
      this.frame = i;
      this.round++;
    }
    // Somebody who reads the machine code wants to go on there.
    if (this.#window.codeInFront()) return;
    const line = f.file ? this.toEditor(f.file, f.line) : 0;
    if (!f.file || !(await this.#window.show(f.file, line))) this.#window.showCode();
  }

  /** The lines to mark in a file: the next one to run, and the call in a caller. */
  marked(file: string): { line: number; caller: boolean } | null {
    const f = this.isStopped ? this.stopped?.frames[this.frame] : null;
    if (!f || f.file !== file) return null;
    const line = this.toEditor(file, f.line);
    return line ? { line, caller: f.address !== this.stopped!.registers.pc } : null;
  }

  async #try<T>(what: Promise<T>): Promise<T | undefined> {
    try {
      return await what;
    } catch (e) {
      await dialogs.tell(t.debugger, e);
      return undefined;
    }
  }

  resume = () => this.#try(api.debug.resume());
  pause = () => this.#try(api.debug.pause());
  step = (how: Step) => this.#try(api.debug.step(how, !!this.#window?.codeInFront()));

  runTo(to: BreakKind): Promise<unknown> {
    return this.#try(this.#runTo(to));
  }

  async #runTo(to: BreakKind): Promise<void> {
    const line = to.kind === "line" ? this.#toBuilt(to.file, to.line) : 0;
    if (to.kind === "line" && !line) throw t.newLine;
    await api.debug.runTo(to.kind === "line" ? { ...to, line } : to);
  }

  change(options: Partial<Debug["options"]>): void {
    this.options = { ...this.options, ...options };
    localStorage.setItem("debug", JSON.stringify(this.options));
    if (this.on) void this.#try(api.debug.options([this.options.onlyOurs, this.options.interrupts]));
  }

  // --- values

  #rows(all: Shown[]): Row[] {
    const where = this.stopped?.frames[this.frame]?.name ?? "";
    return all.map((v) => {
      const key = `${where} ${v.path}`;
      const before = this.#before.get(key);
      this.#now.set(key, v.value);
      return { ...v, changed: before !== undefined && before !== v.value };
    });
  }

  async variables(): Promise<{ locals: Row[]; problem: string | null; statics: Row[] }> {
    const [locals, problem, statics] = await api.debug.variables(this.frame);
    return { locals: this.#rows(locals), problem, statics: this.#rows(statics) };
  }

  children = async (path: string): Promise<Row[]> => this.#rows(await api.debug.children(path, this.frame));

  async evaluate(text: string): Promise<Row> {
    return this.#rows([await api.debug.evaluate(text, this.frame)])[0]!;
  }

  /** After this, everything may have another value. false: it can't be. */
  async #write1(what: Promise<unknown>): Promise<boolean> {
    try {
      await what;
      this.round++;
      return true;
    } catch (e) {
      await dialogs.tell(t.debugger, e);
      return false;
    }
  }

  assign = (path: string, value: string) => this.#write1(api.debug.assign(path, value, this.frame));
  write = (bank: Bank, first: number, data: number[]) => this.#write1(api.debug.write(bank, first, data));

  async setRegister(register: RegisterName, value: string): Promise<void> {
    const key = register === "flags" ? "FLAGS" : register.toUpperCase();
    if (!(await this.#write1(api.debug.register(register, value)))) return;
    const n = Number((await api.debug.evaluate(key, 0)).value.split(" ")[0]);
    this.stopped = { ...this.stopped!, registers: { ...this.stopped!.registers, [register]: n } };
  }

  code = (around: number, before: number, count: number): Promise<CodeLine[]> => api.debug.code(around, before, count);

  setWatches(all: string[]): void {
    this.watches = all;
    this.#save();
  }

  // --- in words

  describe(b: BreakKind): string {
    if (b.kind === "line") return t.breakLine(this.#window?.inProject(b.file) ?? b.file, "id" in b ? this.lineOf(b as LineBreak) : b.line);
    if (b.kind === "address") return `$${b.address.toString(16).toUpperCase().padStart(4, "0")}`;
    return b.kind === "raster" ? t.breakRaster(b.line) : t.breakMemory(b.what, b.access);
  }
}

export const debug = new Debug();

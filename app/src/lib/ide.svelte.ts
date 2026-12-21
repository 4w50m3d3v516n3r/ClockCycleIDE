// What is open and what happens: the window's parts show this and call it.
import type { editor, IRange } from "monaco-editor";
import { tick } from "svelte";
import { SvelteSet } from "svelte/reactivity";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open as choose } from "@tauri-apps/plugin-dialog";
import { api, type BreakKind, type Built, type BuildEvent, type Config, type Entry, type Environment, type Opened, type Plan, type Target } from "./api";
import { fromLspRange, type LspTextEdit } from "./convert";
import { bookmarks } from "./bookmarks.svelte";
import { debug } from "./debug.svelte";
import { dialogs } from "./dialog.svelte";
import { startEngine } from "./engine";
import { baseName, decimal, folderOf, hostPath, isAbsolute, join, thousands } from "./format";
import { language, pathOf } from "./language.svelte";
import { learn } from "./learn.svelte";
import { MARKDOWN, MarkdownPage } from "./markdown.svelte";
import { monaco } from "./monaco";
import { trail, type Spot } from "./navigation.svelte";
import { fromBuild, fromPlan, merge, treeChanges, type Problem } from "./problems";
import { SpriteDesigner } from "./sprites.svelte";
import { TileDesigner } from "./tiles.svelte";
import { PictureDesigner } from "./picture.svelte";
import { MusicDesigner, sound } from "./music.svelte";
import { t } from "./strings";

export const SPRITES = ".sprites.ron";
export const TILES = ".tiles.ron";
export const PICTURE = ".picture.ron";
export const SONG = ".song.ron";

/** A file in the editor. */
export class Doc {
  /** In the project, with `/`. null: a file of the SDK or of Rust, to look at only. */
  readonly path: string | null;
  readonly model: editor.ITextModel;
  /** The fingerprint of what is on disk. */
  base: string;
  /** The model's version that is on disk. */
  saved: number;
  dirty = $state(false);
  view: editor.ICodeEditorViewState | null = null;
  timer: ReturnType<typeof setTimeout> | undefined;
  /** Some files are drawn, not typed. */
  readonly designer: SpriteDesigner | TileDesigner | PictureDesigner | MusicDesigner | null;
  /** Markdown is shown as a page. */
  readonly page: MarkdownPage | null;
  /** The person wants to see the text behind it. */
  asCode = $state(false);

  constructor(path: string | null, model: editor.ITextModel, base: string) {
    this.path = path;
    this.model = model;
    this.base = base;
    this.saved = model.getAlternativeVersionId();
    this.designer = path?.endsWith(SPRITES)
      ? new SpriteDesigner(model)
      : path?.endsWith(TILES)
        ? new TileDesigner(model)
        : path?.endsWith(PICTURE)
          ? new PictureDesigner(model)
          : path?.endsWith(SONG)
            ? new MusicDesigner(model)
            : null;
    this.page = MARKDOWN.test(path ?? model.uri.path) ? new MarkdownPage(model) : null;
  }

  get designing(): boolean {
    return !!this.designer && !this.asCode;
  }

  /** Its page is shown, not its text. */
  get reading(): boolean {
    return !!this.page && !this.asCode;
  }

  get name(): string {
    return baseName(this.path ?? hostPath(this.model.uri));
  }
}

/** The lower windows on the right. */
type Panel = "problems" | "output" | "find" | "bookmarks" | "size" | "map" | "stack" | "breakpoints" | "graphics" | "modules";
/** Beside them, while a program is being debugged. */
type DataPanel = "locals" | "watch" | "registers" | "memory" | "chips" | "history";
/** What becomes of a program after it was built. */
type Then = "nothing" | "run" | "debug" | "step" | "check" | BreakKind;
/** Which parts of the window are there. */
interface View {
  toolbar: boolean;
  files: boolean;
  panels: boolean;
  /** The cycles of each line of a `.s` file, in the margin. */
  cycles: boolean;
  /** The lessons, on the right. */
  lessons: boolean;
}
type Busy = null | "building" | "cleaning" | "starting" | "installing" | "installingVice" | "installingTools" | "documenting" | "checking";
const LINES = 5000;
/** What the Rust side answers when a job was stopped. */
const STOPPED = "cancelled";
/** How long after the last key unsaved work is put in safety. */
const KEEP_AFTER = 700;

class Ide {
  environment = $state.raw<Environment | null>(null);
  config = $state.raw<Config | null>(null);
  project = $state.raw<Opened | null>(null);
  tree = $state.raw<Entry[]>([]);
  tabs = $state<Doc[]>([]);
  active = $state<Doc | null>(null);
  page = $state<"main" | "setup" | "new">("main");
  panel = $state<Panel>("problems");
  data = $state<DataPanel>("locals");
  /** The disassembly is a tab beside the files. */
  code = $state<"closed" | "behind" | "front">("closed");
  /** The instruction that is chosen there. */
  address = $state<number | null>(null);
  /** A SID file in the player's tab, by its path on Windows, and whether that tab is in front. */
  player = $state<{ file: string; front: boolean } | null>(null);
  view = $state.raw<View>({ toolbar: true, files: true, panels: true, cycles: true, lessons: false, ...JSON.parse(localStorage.getItem("view") ?? "{}") });
  /** What is chosen in the project explorer, and which folders are open there. */
  selected = $state<string | null>(null);
  readonly folders = new SvelteSet(["src"]);
  busy = $state<Busy>(null);
  #status = $state("");
  #statusChanges = 0;
  get status(): string {
    return this.#status;
  }
  set status(text: string) {
    this.#status = text;
    this.#statusChanges++;
  }
  output = $state.raw<string[]>([]);
  built = $state.raw<Built | null>(null);
  /** Where everything is in the memory of what was built. */
  plan = $state.raw<Plan | null>(null);
  #fromBuild = $state.raw<Problem[]>([]);
  problems = $derived(merge(this.#fromBuild, Object.values(language.problems).flat()));
  /** The editor, once it exists. */
  editor: editor.IStandaloneCodeEditor | null = null;
  /** Tools > Options is open. */
  options = $state(false);
  /** What else forgets the project when it is closed. */
  readonly onClose = new Set<() => void>();

  #docs = new Map<string, Doc>();

  get ready(): boolean {
    const e = this.environment;
    return !!e && e.compiler && e.buildTools && e.viceOk && !!e.sdk && !e.sdkProblem && !e.problem;
  }

  async begin(): Promise<void> {
    await startEngine();
    this.config = await api.config();
    await this.check();
    if (!this.ready) this.page = "setup";
    // Tools > Options > Environment: where the person stopped last time.
    else if (this.config.openLast && this.config.recent[0]) await this.openProject(this.config.recent[0]);
  }

  async check(): Promise<void> {
    this.environment = null;
    this.environment = await api.environment();
  }

  async configure(change: Partial<Config>): Promise<void> {
    this.config = await api.setConfig({ ...this.config!, ...change });
    await this.check();
  }

  /** Tools > Options: nothing that Setup checks. */
  async setOptions(change: Partial<Config>): Promise<void> {
    this.config = await api.setConfig({ ...this.config!, ...change });
  }

  async install(): Promise<void> {
    await this.#install("installing", t.compiler, api.installCompiler);
  }

  /** VICE from its makers' page; then it is Setup's VICE. */
  async installVice(): Promise<void> {
    await this.#install("installingVice", t.vice, api.installVice);
    this.config = await api.config();
  }

  /** Microsoft's C++ build tools, through winget. */
  async installBuildTools(): Promise<void> {
    await this.#install("installingTools", t.buildTools, api.installBuildTools);
  }

  async #install(busy: Busy, what: string, run: (on: (e: BuildEvent) => void) => Promise<unknown>): Promise<void> {
    this.busy = busy;
    this.output = [];
    this.#progress = false;
    try {
      await run((e) => this.#hear(e));
    } catch (e) {
      if (e !== STOPPED) await dialogs.tell(what, e);
    }
    this.busy = null;
    await this.check();
  }

  // --- the window

  changeView(change: Partial<View>): void {
    this.view = { ...this.view, ...change };
    localStorage.setItem("view", JSON.stringify(this.view));
  }

  showPanel(panel: Panel): void {
    this.panel = panel;
    this.changeView({ panels: true });
  }

  showData(panel: DataPanel): void {
    this.data = panel;
    this.changeView({ panels: true });
  }

  showCode(): void {
    this.code = "front";
    if (this.player) this.player.front = false;
  }

  /** A SID file in the player's tab: its own or another one. */
  openSid(file: string): void {
    this.player = { file, front: true };
    if (this.code === "front") this.code = "behind";
  }

  async chooseSid(): Promise<void> {
    const file = await choose({ title: t.openSid, filters: [{ name: t.sidFiles, extensions: ["sid", "sf2", "ct"] }] });
    if (typeof file === "string") this.openSid(file);
  }

  closeSid(): void {
    if (typeof this.player?.file === "string" && sound.owner === this.player.file) void sound.stop();
    this.player = null;
  }

  closeCode(): void {
    this.code = "closed";
    this.address = null;
  }

  showFiles(): void {
    this.changeView({ files: true });
    setTimeout(() => document.querySelector<HTMLElement>('[role="tree"] [tabindex="0"]')?.focus());
  }

  async exit(): Promise<void> {
    if (!dialogs.waiting.length && (await this.closeProject())) await getCurrentWindow().destroy();
  }

  async goToLine(): Promise<void> {
    const last = this.active!.model.getLineCount();
    const answer = await dialogs.prompt(t.goToLine(last), String(this.editor?.getPosition()?.lineNumber ?? 1));
    const line = Number(answer);
    if (!answer || !Number.isInteger(line)) return;
    const at = { lineNumber: Math.max(1, Math.min(last, line)), column: 1 };
    // The dialog must be gone, but no key may come in between.
    await tick();
    this.editor?.setPosition(at);
    this.editor?.revealPositionInCenterIfOutsideViewport(at);
    this.editor?.focus();
  }

  // --- projects

  async chooseProject(): Promise<void> {
    const dir = await choose({ directory: true, title: t.openFolder, ...(this.config?.projects && { defaultPath: this.config.projects }) });
    if (dir) await this.openProject(dir);
  }

  async openProject(dir: string): Promise<void> {
    if (!(await this.closeProject())) return;
    let p: Opened;
    try {
      p = await api.openProject(dir);
    } catch (e) {
      await dialogs.tell(t.openProject, e);
      return;
    }
    this.project = p;
    this.tree = p.tree;
    this.page = "main";
    this.config = await api.config();
    // Before rust-analyzer starts: it reads Cargo.toml.
    if (p.sdk) await this.#askSdk(p.sdk);
    await debug.open({
      show: (file, line) => this.showLine(file, line),
      showCode: () => this.showCode(),
      codeInFront: () => this.code === "front",
      status: (text) => (this.status = text),
      statusChanges: () => this.#statusChanges,
      inProject: (file) => this.inProject(file),
      onHost: (path) => (isAbsolute(path) ? path : `${p.hostDir}/${path}`),
    });
    void getCurrentWindow().setTitle(`${p.name} – ${t.app}`);
    void language.start(p.hostDir, {
      ensureModels: async (uris) => void (await Promise.all(uris.map((u) => this.#load(u).catch(() => null)))),
      applyEdit: (files) => this.#applyEdit(files),
    });
    await bookmarks.open({ inProject: (file) => this.inProject(file), onHost: (path) => (isAbsolute(path) ? path : `${p.hostDir}/${path}`) });
    if (p.lost.length) await this.#recover(p);
    const main = ["src/main.rs", "Cargo.toml"].find((f) => flat(p.tree).includes(f));
    if (!this.active && main) await this.open(main);
    await learn.projectOpened();
  }

  async #askSdk(d: { project: string; setup: string }): Promise<void> {
    if ((await dialogs.ask(t.sdkDiffersTitle, t.sdkDiffers(d.project, d.setup), [{ id: "use", label: t.useSetupSdk }])) === "use") await this.useSdk();
  }

  /** Project > Use Setup's SDK: the path of `c64` in Cargo.toml. */
  async useSdk(): Promise<void> {
    try {
      await api.useSdk();
    } catch (e) {
      await dialogs.tell(t.useSetupSdk, e);
      return;
    }
    if (this.project) this.project = { ...this.project, sdk: null };
    // Reloads Cargo.toml in its editor, and tells rust-analyzer.
    await this.look();
  }

  async #recover(p: Opened): Promise<void> {
    const names = p.lost.map((l) => l.path).join(", ");
    const answer = await dialogs.ask(t.lostTitle, t.lost(names), [
      { id: "restore", label: t.restore },
      { id: "forget", label: t.forget, danger: true },
    ]);
    for (const l of p.lost) {
      if (answer === "forget") await api.forgetUnsaved(l.path);
      if (answer !== "restore") continue;
      const uri = this.#uri(l.path);
      // A file that is gone since comes back, too.
      const doc = (await this.#load(uri).catch(() => null)) ?? this.#add(uri, l.path, "", "");
      this.#replace(doc, l.text);
      // Was it changed by another program after the crash? Then saving asks.
      doc.base = l.base;
      this.#show(doc);
    }
  }

  /** false: the person wants to stay. */
  async closeProject(): Promise<boolean> {
    if (!this.project) return true;
    if (debug.on && (await dialogs.ask(t.debugger, t.stopDebuggingAsk, [{ id: "yes", label: t.yes }])) !== "yes") return false;
    if (!(await this.#settle(this.tabs))) return false;
    if (this.busy) await api.cancel();
    await debug.close();
    await bookmarks.close();
    trail.clear();
    for (const f of this.onClose) f();
    await language.stop();
    this.closeCode();
    this.tabs = [];
    this.active = null;
    for (const d of [...this.#docs.values()]) this.#forget(d);
    this.project = null;
    learn.projectClosed();
    this.tree = [];
    this.selected = null;
    this.folders.clear();
    this.folders.add("src");
    this.output = [];
    this.built = null;
    this.plan = null;
    this.status = "";
    this.#fromBuild = [];
    await api.closeProject();
    void getCurrentWindow().setTitle(t.app);
    return true;
  }

  // --- files

  #uri = (path: string): string => monaco.Uri.file(`${this.project!.hostDir}/${path}`).toString();

  /** The tool host's path -> the one in the project, or null. */
  inProject(file: string): string | null {
    const dir = `${this.project?.hostDir}/`;
    return file.startsWith(dir) ? file.slice(dir.length) : null;
  }

  #add(uri: string, path: string | null, text: string, base: string): Doc {
    const model = monaco.editor.createModel(text, undefined, monaco.Uri.parse(uri));
    const doc = new Doc(path, model, base);
    this.#docs.set(hostPath(model.uri), doc);
    model.onDidChangeContent((e) => {
      debug.typed(hostPath(model.uri), e.changes);
      bookmarks.typed(hostPath(model.uri), e.changes);
      this.#changed(doc);
    });
    debug.opened(model);
    language.open(model);
    return doc;
  }

  /** The editor's text of a file that is open; `file` is a host path. */
  openText(file: string): string | undefined {
    return this.#docs.get(file)?.model.getValue();
  }

  /** A file's text as the editor has it, else as it is on disk, without opening it; null if it can't be read. */
  async textOf(file: string): Promise<string | null> {
    const open = this.openText(file);
    if (open !== undefined) return open;
    const path = this.inProject(file);
    try {
      return (path === null ? await api.readOutside(file) : await api.read(path)).text;
    } catch {
      return null;
    }
  }

  async #load(uri: string): Promise<Doc> {
    const file = pathOf(uri);
    const known = this.#docs.get(file);
    if (known) return known;
    const path = this.inProject(file);
    const { text, base } = path === null ? await api.readOutside(file) : await api.read(path);
    // Another call may have been faster.
    return this.#docs.get(file) ?? this.#add(uri, path, text, base);
  }

  #changed(doc: Doc): void {
    doc.dirty = doc.model.getAlternativeVersionId() !== doc.saved;
    this.#fromBuild = this.#fromBuild.filter((p) => p.file !== hostPath(doc.model.uri));
    const path = doc.path;
    if (path === null) return;
    // Changed by a rename in another file: it must be seen that there is something to save.
    if (doc.dirty && !this.tabs.includes(doc)) this.tabs.push(doc);
    clearTimeout(doc.timer);
    doc.timer = setTimeout(() => {
      if (doc.dirty) void api.keepUnsaved({ path, text: doc.model.getValue(), base: doc.base });
      else void api.forgetUnsaved(path);
    }, KEEP_AFTER);
  }

  /** New contents that can be undone. */
  #replace(doc: Doc, text: string): void {
    doc.model.pushEditOperations([], [{ range: doc.model.getFullModelRange(), text }], () => null);
  }

  #forget(doc: Doc): void {
    clearTimeout(doc.timer);
    if (doc.dirty) debug.forgotten(hostPath(doc.model.uri));
    language.close(doc.model);
    this.#docs.delete(hostPath(doc.model.uri));
    // The editor lets go of it a moment later.
    setTimeout(() => doc.model.dispose());
  }

  #show(doc: Doc, at?: IRange): void {
    if (!this.tabs.includes(doc)) this.tabs.push(doc);
    this.active = doc;
    if (this.code === "front") this.code = "behind";
    if (this.player) this.player.front = false;
    // A place in the text: the text must be seen.
    if (at) doc.asCode = true;
    // The editor follows `active` a moment later.
    if (at) {
      setTimeout(() => {
        this.editor?.setSelection(at);
        this.editor?.revealRangeInCenterIfOutsideViewport(at);
        this.editor?.focus();
      });
    }
  }

  async open(path: string, at?: IRange): Promise<void> {
    // Not text: the player shows them.
    if (/\.(sid|sf2|ct)$/i.test(path) && this.project) return this.openSid(join(this.project.dir, path));
    await this.openUri(this.#uri(path), at);
  }

  async openUri(uri: string, at?: IRange): Promise<void> {
    try {
      this.#show(await this.#load(uri), at);
    } catch (e) {
      await dialogs.tell(baseName(pathOf(uri)), e);
    }
  }

  /** Navigate Backward and Forward: a place again. false: its file is gone. */
  async goTo(s: Spot): Promise<boolean> {
    let doc: Doc;
    try {
      doc = await this.#load(s.uri);
    } catch {
      return false;
    }
    // Line 0: the drawing or the page, not the text.
    if (s.line === 0) doc.asCode = false;
    this.#show(doc, s.line ? { startLineNumber: s.line, startColumn: s.column, endLineNumber: s.line, endColumn: s.column } : undefined);
    return true;
  }

  /** Replace in Files: changes in a file by the tool host's path, as one step for Undo. `keepOpen`: else it is saved,
   * and closed if it wasn't open. false: it can't be changed. */
  async editFile(file: string, edits: { range: IRange; text: string }[], keepOpen: boolean): Promise<boolean> {
    let doc: Doc;
    try {
      doc = await this.#load(monaco.Uri.file(file).toString());
    } catch {
      return false;
    }
    if (doc.path === null) return false;
    const open = this.tabs.includes(doc);
    doc.model.pushEditOperations([], edits, () => null);
    if (keepOpen) return true;
    if (!(await this.save(doc))) return false;
    if (!open && !doc.dirty && this.active !== doc) {
      this.tabs = this.tabs.filter((d) => d !== doc);
      this.#forget(doc);
    }
    return true;
  }

  /** The cursor goes to a line of a file, by the tool host's path. false: the file can't be shown. */
  async showLine(file: string, line: number): Promise<boolean> {
    try {
      const doc = await this.#load(monaco.Uri.file(file).toString());
      const at = { startLineNumber: line, startColumn: 1, endLineNumber: line, endColumn: 1 };
      this.#show(doc, line > 0 && line <= doc.model.getLineCount() ? at : undefined);
      return true;
    } catch {
      return false;
    }
  }

  /** A line of the program that was built, if its file is open. */
  sourceLine(file: string, built: number): string {
    const model = this.#docs.get(file)?.model;
    const line = debug.toEditor(file, built);
    return model && line > 0 && line <= model.getLineCount() ? model.getLineContent(line).trim() : "";
  }

  /** Where the cursor is: for breakpoints and for running until there. */
  here(): BreakKind | null {
    if (this.code === "front") return this.address === null ? null : { kind: "address", address: this.address };
    const line = this.editor?.getPosition()?.lineNumber;
    return this.active && line ? { kind: "line", file: hostPath(this.active.model.uri), line } : null;
  }

  newBreakpoint(): void {
    debug.editing = { id: 0, enabled: true, condition: "", hits: { rule: "always" }, kind: "memory", what: "", access: "write" };
  }

  async openProblem(p: Problem): Promise<void> {
    if (!p.file) {
      this.showPanel("output");
      return;
    }
    const at = { startLineNumber: p.line, startColumn: p.column, endLineNumber: p.endLine, endColumn: p.endColumn };
    await this.openUri(monaco.Uri.file(p.file).toString(), at);
  }

  async closeTab(doc: Doc): Promise<void> {
    if (!(await this.#settle([doc]))) return;
    const i = this.tabs.indexOf(doc);
    if (i < 0) return;
    this.tabs.splice(i, 1);
    if (this.active === doc) this.active = this.tabs[i] ?? this.tabs[i - 1] ?? null;
    this.#forget(doc);
  }

  /** A tab's Close All But This. */
  async closeOthers(doc: Doc): Promise<void> {
    const others = this.tabs.filter((d) => d !== doc);
    if (!(await this.#settle(others))) return;
    this.tabs = [doc];
    this.active = doc;
    for (const d of others) this.#forget(d);
  }

  /** Where the file is on the disk, as Windows writes it. */
  fullPath(doc: Doc): string {
    return doc.path === null || !this.project ? doc.model.uri.fsPath : this.fullPathOf(doc.path);
  }
  /** The same for a path of the project; "" is its folder. */
  fullPathOf(path: string): string {
    const dir = this.project?.dir ?? "";
    const slash = dir.includes("\\") ? "\\" : "/";
    return path ? `${dir.replace(/[\\/]$/, "")}${slash}${path.replaceAll("/", slash)}` : dir;
  }
  /** On the clipboard. */
  async copyPath(path: string): Promise<void> {
    await navigator.clipboard.writeText(path).catch((e) => dialogs.tell(t.files, e));
  }

  /** The file chosen in Windows Explorer, or the folder opened. */
  async reveal(path: string): Promise<void> {
    await api.reveal(path).catch((e) => dialogs.tell(t.files, e));
  }

  /** A program or disk of the project in VICE, as Project Explorer starts it. */
  async runProgram(path: string): Promise<void> {
    if (this.busy) return;
    this.busy = "starting";
    this.status = t.starting;
    try {
      await api.programRun(path);
      this.status = t.runningFile(path.split("/").pop() ?? path);
    } catch (e) {
      this.status = "";
      await dialogs.tell(t.vice, e);
    } finally {
      this.busy = null;
    }
  }

  async closeAll(): Promise<void> {
    if (!(await this.#settle(this.tabs))) return;
    const all = this.tabs;
    this.tabs = [];
    this.active = null;
    for (const d of all) this.#forget(d);
  }

  nextTab(step: number): void {
    const all = [...this.tabs, ...(this.code === "closed" ? [] : [null])];
    const now = this.code === "front" ? all.length - 1 : all.indexOf(this.active);
    const next = all[(now + step + all.length) % all.length];
    if (next === null) this.showCode();
    else if (next) this.#show(next);
  }

  choose(doc: Doc): void {
    this.#show(doc);
  }

  /** Asks what to do with changes. false: the person wants to stay. */
  async #settle(docs: Doc[]): Promise<boolean> {
    const dirty = docs.filter((d) => d.dirty);
    if (!dirty.length) return true;
    const answer = await dialogs.ask(t.unsavedTitle, t.unsaved(dirty.map((d) => d.name).join(", ")), [
      { id: "save", label: dirty.length > 1 ? t.saveAll : t.save },
      { id: "discard", label: t.discard, danger: true },
    ]);
    if (answer === "save") {
      for (const d of dirty) if (!(await this.save(d))) return false;
      return true;
    }
    if (answer !== "discard") return false;
    for (const d of dirty) {
      clearTimeout(d.timer);
      await api.forgetUnsaved(d.path!);
    }
    return true;
  }

  /** false: it isn't saved. */
  async save(doc: Doc | null = this.active): Promise<boolean> {
    if (!doc || doc.path === null || !doc.dirty) return true;
    clearTimeout(doc.timer);
    const text = doc.model.getValue();
    const version = doc.model.getAlternativeVersionId();
    try {
      let base = await api.write(doc.path, text, doc.base);
      if (base === null) {
        const answer = await this.#conflict(doc);
        if (answer === null) return false;
        if (answer === "theirs") return true;
        base = (await api.write(doc.path, text, null))!;
      }
      doc.base = base;
      doc.saved = version;
      // Somebody may have typed on.
      doc.dirty = doc.model.getAlternativeVersionId() !== version;
      language.saved(doc.model);
      if (doc.designer) {
        await this.#generate();
        // While it builds, it is in the new program anyway.
        const n = this.busy ? 0 : await api.live().catch(() => 0);
        if (n) this.status = t.live(n);
      }
      language.filesChanged([{ path: doc.path, kind: "changed" }]);
      return true;
    } catch (e) {
      await dialogs.tell(doc.name, e);
      return false;
    }
  }

  async saveAll(): Promise<boolean> {
    for (const d of this.tabs) if (!(await this.save(d))) return false;
    return true;
  }

  async #conflict(doc: Doc): Promise<"mine" | "theirs" | null> {
    const a = await dialogs.ask(t.conflictTitle, t.conflict(doc.name), [
      { id: "mine", label: t.keepMine },
      { id: "theirs", label: t.takeTheirs },
    ]);
    if (a === "theirs") await this.#reload(doc);
    return a as "mine" | "theirs" | null;
  }

  async #reload(doc: Doc): Promise<void> {
    const { text, base } = await api.read(doc.path!);
    this.#replace(doc, text);
    doc.base = base;
    doc.saved = doc.model.getAlternativeVersionId();
    doc.dirty = false;
    clearTimeout(doc.timer);
    await api.forgetUnsaved(doc.path!);
  }

  async refreshTree(): Promise<void> {
    if (!this.project) return;
    const before = this.tree;
    this.tree = await api.tree();
    language.filesChanged(treeChanges(before, this.tree));
  }

  #looking = false;
  /** The window is in front again: what did other programs do meanwhile? */
  async look(): Promise<void> {
    if (!this.project || this.#looking || dialogs.waiting.length) return;
    this.#looking = true;
    try {
      await this.refreshTree();
      const docs = [...this.#docs.values()].filter((d) => d.path !== null);
      const changed = new Set(await api.changed(docs.map((d) => [d.path!, d.base])));
      const there = new Set(flat(this.tree));
      for (const d of docs) {
        // A deleted file stays in the editor, and saving brings it back.
        if (!changed.has(d.path!) || !there.has(d.path!)) continue;
        if (!d.dirty) await this.#reload(d);
        else if ((await this.#conflict(d)) === "mine") d.base = (await api.read(d.path!)).base;
      }
    } catch (e) {
      this.status = String(e);
    } finally {
      this.#looking = false;
    }
  }

  async #entry(what: Promise<void>): Promise<boolean> {
    try {
      await what;
      return true;
    } catch (e) {
      await dialogs.tell(t.files, e);
      return false;
    } finally {
      await this.refreshTree();
    }
  }

  /** A new file for sprites, or for characters, tiles and maps, in the folder `assets`. */
  async addAssets(kind: "sprites" | "tiles" | "picture" | "song"): Promise<void> {
    const ask: [string, string, string] = {
      sprites: [t.nameOfSprites, "sprites", SPRITES],
      tiles: [t.nameOfWorld, "world", TILES],
      picture: [t.nameOfPicture, "title", PICTURE],
      song: [t.nameOfSong, "music", SONG],
    }[kind] as [string, string, string];
    const answer = await dialogs.prompt(ask[0], ask[1]);
    const name = answer?.replace(/\.(sprites|tiles|picture|song)\.ron$|\.ron$/, "").trim();
    if (!name) return;
    const path = `assets/${name}${ask[2]}`;
    this.folders.add("assets");
    if (!(await this.#entry(api.newSprites(path)))) return;
    await this.#generate();
    await this.#useAssets();
    await this.open(path);
  }

  /** rust-analyzer learns of new sprites at once, not only with the next build. */
  async #generate(): Promise<void> {
    if (!(await api.generate())) return;
    await this.refreshTree();
    language.filesChanged([{ path: "src/assets.rs", kind: "changed" }]);
  }

  /** The program must know the file that the IDE writes. */
  async #useAssets(): Promise<void> {
    const main = await this.#load(this.#uri("src/main.rs")).catch(() => null);
    if (!main || /^\s*(pub(\(.*\))? )?mod assets\b/m.test(main.model.getValue())) return;
    // Behind the comments and the `#![…]` at the beginning.
    const line = main.model.getLinesContent().findIndex((l) => !/^\s*(\/\/(?!\/).*|#!\[.*)?$/.test(l)) + 1;
    const wasSaved = !main.dirty;
    const at = { startLineNumber: line || 1, startColumn: 1, endLineNumber: line || 1, endColumn: 1 };
    main.model.pushEditOperations([], [{ range: at, text: "mod assets;\n\n" }], () => null);
    if (wasSaved) await this.save(main);
  }

  /** Into the chosen folder, or beside the chosen file. */
  async add(isFolder: boolean): Promise<void> {
    const e = this.selected === null ? undefined : entries(this.tree).find((x) => x.path === this.selected);
    const folder = !e ? "" : e.children ? e.path : folderOf(e.path);
    if (folder) this.folders.add(folder);
    const name = await dialogs.prompt(isFolder ? t.nameOfFolder : t.nameOfFile);
    if (!name) return;
    const path = join(folder, name);
    if ((await this.#entry(api.create(path, isFolder))) && !isFolder) await this.open(path);
  }

  async rename(path: string): Promise<void> {
    const name = await dialogs.prompt(t.renameTo(baseName(path)), baseName(path));
    if (!name || name === baseName(path)) return;
    const to = join(folderOf(path), name);
    const open = this.tabs.filter((d) => isIn(d, path));
    if (!(await this.#settle(open))) return;
    const again = open.map((d) => to + d.path!.slice(path.length));
    const active = this.active && isIn(this.active, path) ? to + this.active.path!.slice(path.length) : null;
    if (!(await this.#entry(api.rename(path, to)))) return;
    this.#drop(path);
    for (const p of again) if (p !== active) await this.open(p);
    if (active) await this.open(active);
  }

  async remove(path: string): Promise<void> {
    const answer = await dialogs.ask(t.remove, t.deleteAsk(path), [{ id: "yes", label: t.remove, danger: true }]);
    if (answer === "yes" && (await this.#entry(api.remove(path)))) this.#drop(path);
  }

  /** Forgets files that are no longer there. */
  #drop(path: string): void {
    const gone = [...this.#docs.values()].filter((d) => isIn(d, path));
    this.tabs = this.tabs.filter((d) => !gone.includes(d));
    if (this.active && gone.includes(this.active)) this.active = this.tabs[0] ?? null;
    for (const d of gone) {
      void api.forgetUnsaved(d.path!);
      this.#forget(d);
    }
  }

  async #applyEdit(files: { uri: string; edits: LspTextEdit[] }[]): Promise<boolean> {
    try {
      for (const f of files) {
        const doc = await this.#load(f.uri);
        if (doc.path === null) return false;
        const edits = f.edits.map((e) => ({ range: fromLspRange(e.range), text: e.newText }));
        doc.model.pushEditOperations([], edits, () => null);
      }
      return true;
    } catch {
      return false;
    }
  }

  // --- building

  /** The last line is progress: the next one takes its place. */
  #progress = false;
  #hear(e: BuildEvent): void {
    if (e.event === "diagnostic") this.#fromBuild = [...this.#fromBuild, fromBuild(e)];
    const text = e.event === "log" ? e.text : e.rendered.trimEnd();
    const before = this.#progress ? this.output.slice(0, -1) : this.output;
    this.#progress = text.startsWith("\r");
    this.output = [...before, ...text.replace(/^\r\s*/, "").split("\n")].slice(-LINES);
  }

  async build(then: Then): Promise<void> {
    if (!this.project || this.busy || (debug.on && then === "nothing")) return;
    this.busy = "building";
    this.status = t.building;
    this.#stop = false;
    try {
      if (!(await this.saveAll())) {
        this.status = "";
        return;
      }
      if (this.#stop) throw STOPPED;
      if (debug.on) await debug.end(false);
      this.status = t.building;
      // From here on the lines in the editor and those of the program can differ.
      debug.building([...this.#docs.values()].map((d) => d.model));
      this.output = [];
      this.#progress = false;
      this.#fromBuild = [];
      const b = await api.build((e) => this.#hear(e));
      if (this.#stop) throw STOPPED;
      this.built = b;
      this.plan = await api.plan(b).catch((e) => {
        this.output = [...this.output, String(e)];
        return null;
      });
      this.#fromBuild = [...this.#fromBuild, ...(this.plan?.problems ?? []).map(fromPlan)];
      const built = t.built(decimal(b.milliseconds / 1000), thousands(b.memory.limit - b.memory.end));
      this.status = built;
      if (then === "nothing") return;
      if (then === "check") {
        this.busy = "checking";
        this.status = t.checkingExercise;
        const c = await api.learn.check(b);
        const wrong = c.outcomes.filter((o) => !o.ok).length;
        this.output = [...this.output, "", ...c.outcomes.map((o) => `${o.ok ? "✓" : "✗"} ${o.message}`)];
        this.status = c.passed ? t.passed : t.failedSome(wrong, c.outcomes.length);
        await learn.showCheck(c);
        return;
      }
      this.busy = "starting";
      this.status = t.starting;
      if (then === "run") {
        await api.run(b);
        this.status = `${t.running}. ${built}`;
        return;
      }
      this.panel = "stack";
      await debug.start(b, then === "step" ? "step" : "run", typeof then === "string" ? undefined : then);
      if (debug.state === "running") this.status = `${t.debugRunning}. ${built}`;
      await this.#gaps();
    } catch (e) {
      if (e === STOPPED) {
        this.status = t.stopped;
        return;
      }
      const building = this.busy === "building";
      this.status = building ? t.failed : "";
      this.output = [...this.output, "", String(e)];
      // An error with a place is in the list; everything else must be read in full.
      this.showPanel(building && this.#fromBuild.some((p) => p.level === "error") ? "problems" : "output");
      if (!building) await dialogs.tell(t.vice, e);
    } finally {
      this.busy = null;
      // The program in the folder `build`, for Project Explorer.
      await this.refreshTree().catch(() => {});
    }
  }

  /** Build > Clean: what builds made for the project goes; the SDK stays compiled. false: it didn't work. */
  async clean(): Promise<boolean> {
    if (!this.project || this.busy || debug.on) return false;
    this.busy = "cleaning";
    this.status = t.cleaning;
    this.#stop = false;
    this.output = [];
    this.#progress = false;
    this.#fromBuild = [];
    try {
      await api.clean((e) => this.#hear(e));
      this.built = null;
      this.plan = null;
      this.status = t.cleaned;
      return true;
    } catch (e) {
      const stopped = e === STOPPED || this.#stop;
      this.status = stopped ? t.stopped : t.notCleaned;
      if (!stopped) {
        this.output = [...this.output, "", String(e)];
        this.showPanel("output");
      }
      return false;
    } finally {
      this.busy = null;
      await this.refreshTree().catch(() => {});
    }
  }

  /** Build > Rebuild: Clean, then Build. */
  async rebuild(): Promise<void> {
    if (await this.clean()) await this.build("nothing");
  }

  /** Help > SDK Reference: the tool host builds rustdoc's pages of the SDK, the browser shows them. */
  async reference(): Promise<void> {
    if (this.busy) return;
    this.busy = "documenting";
    this.status = t.documenting;
    this.#stop = false;
    this.output = [];
    this.#progress = false;
    try {
      await api.sdkReference((e) => this.#hear(e));
      this.status = t.documented;
    } catch (e) {
      if (e === STOPPED || this.#stop) {
        this.status = t.stopped;
        return;
      }
      this.status = "";
      this.output = [...this.output, "", String(e)];
      this.showPanel("output");
      await dialogs.tell(t.menu.sdkReference.replace("&", ""), e);
    } finally {
      this.busy = null;
    }
  }

  /** The dialog that chooses a C64 to debug on is open. */
  attaching = $state(false);

  /** Asks on which C64 the program runs that should be debugged. */
  attach(): void {
    if (this.built && !debug.on && !this.busy) this.attaching = true;
  }

  /** Debugs the program that runs there already, or starts it on an Ultimate first. */
  async attachTo(target: Target): Promise<void> {
    if (!this.built || debug.on || this.busy) return;
    this.busy = "starting";
    try {
      await debug.start(this.built, "attach", undefined, target);
      this.status = t.debugRunning;
      this.panel = "stack";
      await this.#gaps();
    } catch (e) {
      await dialogs.tell(t.debugger, e);
    } finally {
      this.busy = null;
    }
  }

  /** What the debug information lacks, as requests to those who could add it (spec §4). */
  async #gaps(): Promise<void> {
    const m = await api.debug.modules().catch(() => null);
    if (!m?.missing.length) return;
    this.output = [...this.output, "", t.gapsHead, ...m.missing.map((x) => t.gap(x.what, x.request))].slice(-LINES);
  }

  #stop = false;
  /** Also in the first moment, when the files are still being saved and nothing runs yet. */
  async cancel(): Promise<void> {
    this.#stop = true;
    while (this.busy === "building" || this.busy === "cleaning" || this.busy === "installing" || this.busy === "installingVice" || this.busy === "documenting") {
      await api.cancel();
      await new Promise((r) => setTimeout(r, 100));
    }
  }
}

/** The file itself, or one in that folder. */
const isIn = (d: Doc, path: string): boolean => d.path === path || !!d.path?.startsWith(`${path}/`);

const entries = (tree: Entry[]): Entry[] => tree.flatMap((e) => [e, ...entries(e.children ?? [])]);

const flat = (tree: Entry[]): string[] => tree.flatMap((e) => (e.children ? flat(e.children) : [e.path]));

export const ide = new Ide();

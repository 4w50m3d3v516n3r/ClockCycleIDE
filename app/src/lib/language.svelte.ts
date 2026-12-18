// The client for rust-analyzer: completion, explanations, jumps, renaming and checks for Rust.
import type { editor, languages, IRange, CancellationToken } from "monaco-editor";
import { api } from "./api";
import * as c from "./convert";
import { hostPath } from "./format";
import { monaco } from "./monaco";
import { fromServer, type Change, type Problem } from "./problems";
import { t } from "./strings";

/** What the client needs from the rest of the IDE. */
export interface Workbench {
  /** Loads files that Monaco wants to show or change. */
  ensureModels(uris: string[]): Promise<void>;
  applyEdit(edits: { uri: string; edits: c.LspTextEdit[] }[]): Promise<boolean>;
}

type State = "off" | "starting" | "busy" | "ready" | "problem";
interface Pending { resolve: (v: any) => void; reject: (e: Error) => void }

/** The same file can be written in several ways (%3A or :). */
export const pathOf = (uri: string): string => hostPath(monaco.Uri.parse(uri));

const LABEL: Record<State, string> = { off: t.rustOff, starting: t.rustStarting, busy: t.rustBusy, ready: t.rustReady, problem: t.rustProblem };
const RUST = "rust";
const OWNER = "rust-analyzer";

class Language {
  state = $state<State>("off");
  message = $state("");
  /** By the tool host's path. */
  problems = $state.raw<Record<string, Problem[]>>({});
  label = $derived(LABEL[this.state]);

  #root = "";
  #bench: Workbench | null = null;
  #config: unknown = {};
  #run = 0;
  #id = 0;
  #pending = new Map<number, Pending>();
  #queue: Promise<unknown> = Promise.resolve();
  #open = new Map<editor.ITextModel, { dispose(): void }>();
  #waiting = new Set<editor.ITextModel>();
  #registered: { dispose(): void }[] = [];

  async start(root: string, bench: Workbench): Promise<void> {
    await this.stop();
    const run = ++this.#run;
    this.#root = root;
    this.#bench = bench;
    this.state = "starting";
    this.message = "";
    try {
      const { cargoConfig } = await api.startLanguage((m) => run === this.#run && this.#receive(m));
      if (run !== this.#run) return;
      // As the compiler gets it: the SDK's own settings, and a release build, because without
      // optimisation this compiler fails.
      this.#config = {
        cargo: { target: "mos-unknown-none", extraArgs: ["--config", cargoConfig, "--release"] },
        check: { allTargets: false },
        // rust-mos-sync has no proc-macro server, and the SDK no proc macros: built-in derives need none.
        procMacro: { enable: false },
        checkOnSave: true,
        files: { watcher: "client" },
      };
      const reply = await this.#ask("initialize", this.#hello(root));
      if (run !== this.#run) return;
      this.#tell("initialized", {});
      this.state = "busy";
      this.#register(reply.capabilities);
      for (const m of this.#waiting) this.#didOpen(m);
      this.#waiting.clear();
    } catch (e) {
      if (run === this.#run) this.#fail(String(e));
    }
  }

  async stop(): Promise<void> {
    if (this.state === "off") return;
    this.#run++;
    this.state = "off";
    this.#end();
    await api.stopLanguage().catch(() => {});
  }

  async restart(): Promise<void> {
    if (this.#bench && this.#root) await this.start(this.#root, this.#bench);
  }

  /** From now on rust-analyzer knows what is in the editor, saved or not. */
  open(m: editor.ITextModel): void {
    if (m.getLanguageId() !== RUST) return;
    if (this.state === "busy" || this.state === "ready") this.#didOpen(m);
    else this.#waiting.add(m);
  }

  close(m: editor.ITextModel): void {
    this.#waiting.delete(m);
    const o = this.#open.get(m);
    if (!o) return;
    o.dispose();
    this.#open.delete(m);
    this.#tell("textDocument/didClose", this.#document(m));
  }

  saved(m: editor.ITextModel): void {
    if (this.#open.has(m)) this.#tell("textDocument/didSave", this.#document(m));
  }

  /** rust-analyzer can't see changes on a Windows drive by itself. */
  filesChanged(changes: Change[]): void {
    if (this.state === "off" || this.state === "starting" || !changes.length) return;
    const type = { created: 1, changed: 2, deleted: 3 };
    this.#tell("workspace/didChangeWatchedFiles", {
      changes: changes.map((x) => ({ uri: monaco.Uri.file(`${this.#root}/${x.path}`).toString(), type: type[x.kind] })),
    });
  }

  // --- messages

  #hello = (root: string): object => ({
    processId: null,
    clientInfo: { name: "ClockCycleIDE" },
    rootUri: monaco.Uri.file(root).toString(),
    workspaceFolders: [{ uri: monaco.Uri.file(root).toString(), name: root }],
    initializationOptions: this.#config,
    capabilities: {
      general: { positionEncodings: ["utf-16"] },
      workspace: {
        configuration: true,
        workspaceFolders: true,
        applyEdit: true,
        didChangeWatchedFiles: { dynamicRegistration: true },
        workspaceEdit: { documentChanges: true },
      },
      textDocument: {
        synchronization: { didSave: true },
        publishDiagnostics: { relatedInformation: true, tagSupport: { valueSet: [1, 2] } },
        completion: {
          completionItem: {
            snippetSupport: true,
            documentationFormat: ["markdown"],
            labelDetailsSupport: true,
            resolveSupport: { properties: ["documentation", "detail", "additionalTextEdits"] },
          },
        },
        hover: { contentFormat: ["markdown"] },
        signatureHelp: {
          signatureInformation: { documentationFormat: ["markdown"], parameterInformation: { labelOffsetSupport: true }, activeParameterSupport: true },
        },
        definition: { linkSupport: true },
        typeDefinition: { linkSupport: true },
        references: {},
        rename: { prepareSupport: true },
        formatting: {},
        documentSymbol: { hierarchicalDocumentSymbolSupport: true },
        codeAction: {
          codeActionLiteralSupport: {
            codeActionKind: { valueSet: ["", "quickfix", "refactor", "refactor.extract", "refactor.inline", "refactor.rewrite", "source"] },
          },
          resolveSupport: { properties: ["edit"] },
          dataSupport: true,
        },
      },
      experimental: { serverStatusNotification: true },
    },
  });

  /** One after the other, so that the order stays. */
  #send(message: object): void {
    const text = JSON.stringify({ jsonrpc: "2.0", ...message });
    const run = this.#run;
    this.#queue = this.#queue.then(() => (run === this.#run ? api.sendLanguage(text) : undefined)).catch(() => {});
  }

  #tell(method: string, params: unknown): void {
    this.#send({ method, params });
  }

  #ask(method: string, params: unknown, cancel?: CancellationToken): Promise<any> {
    const id = ++this.#id;
    return new Promise((resolve, reject) => {
      this.#pending.set(id, { resolve, reject });
      this.#send({ id, method, params });
      cancel?.onCancellationRequested(() => {
        if (this.#pending.delete(id)) {
          this.#tell("$/cancelRequest", { id });
          resolve(null);
        }
      });
    });
  }

  /** For the editor: no answer is better than an error message while typing. */
  #try(method: string, params: unknown, cancel?: CancellationToken): Promise<any> {
    return this.#ask(method, params, cancel).catch(() => null);
  }

  #receive(text: string | null): void {
    if (text === null) return this.#fail("");
    const m = JSON.parse(text);
    if (m.id !== undefined && m.method) void this.#answer(m);
    else if (m.id !== undefined) {
      const p = this.#pending.get(m.id);
      this.#pending.delete(m.id);
      if (m.error) p?.reject(new Error(m.error.message));
      else p?.resolve(m.result);
    } else if (m.method === "textDocument/publishDiagnostics") this.#diagnostics(m.params.uri, m.params.diagnostics);
    else if (m.method === "experimental/serverStatus") {
      this.message = m.params.message ?? "";
      this.state = m.params.health === "error" ? "problem" : m.params.quiescent ? "ready" : "busy";
    }
  }

  async #answer(m: { id: number | string; method: string; params: any }): Promise<void> {
    let result: unknown = null;
    if (m.method === "workspace/configuration") {
      result = m.params.items.map((i: { section?: string }) => (i.section === "rust-analyzer" ? this.#config : null));
    } else if (m.method === "workspace/applyEdit") {
      result = { applied: (await this.#bench?.applyEdit(c.editsOf(m.params.edit))) ?? false };
    }
    this.#send({ id: m.id, result });
  }

  #fail(why: string): void {
    this.#run++;
    this.#end();
    this.state = "problem";
    this.message = why;
  }

  #end(): void {
    for (const p of this.#pending.values()) p.reject(new Error("rust-analyzer ended"));
    this.#pending.clear();
    for (const r of this.#registered) r.dispose();
    this.#registered = [];
    // For the next start.
    for (const [m, o] of this.#open) {
      o.dispose();
      this.#waiting.add(m);
    }
    this.#open.clear();
    for (const m of monaco.editor.getModels()) monaco.editor.setModelMarkers(m, OWNER, []);
    this.problems = {};
  }

  // --- documents

  #document = (m: editor.ITextModel) => ({ textDocument: { uri: m.uri.toString() } });

  #at = (m: editor.ITextModel, p: { lineNumber: number; column: number }) => ({ ...this.#document(m), position: c.toLspPosition(p) });

  #didOpen(m: editor.ITextModel): void {
    if (this.#open.has(m) || m.isDisposed()) return;
    this.#tell("textDocument/didOpen", { textDocument: { uri: m.uri.toString(), languageId: RUST, version: m.getVersionId(), text: m.getValue() } });
    const on = m.onDidChangeContent((e) => {
      this.#tell("textDocument/didChange", {
        textDocument: { uri: m.uri.toString(), version: e.versionId },
        contentChanges: e.isFlush ? [{ text: m.getValue() }] : c.toLspChanges(e.changes),
      });
    });
    this.#open.set(m, on);
  }

  #diagnostics(uri: string, all: c.LspDiagnostic[]): void {
    const path = pathOf(uri);
    const model = monaco.editor.getModels().find((m) => hostPath(m.uri) === path);
    const S = monaco.MarkerSeverity;
    const severity = [S.Error, S.Error, S.Warning, S.Info, S.Hint];
    if (model) {
      monaco.editor.setModelMarkers(
        model,
        OWNER,
        all.map((d) => ({
          ...c.fromLspRange(d.range),
          message: d.message,
          severity: severity[d.severity ?? 1] ?? S.Error,
          ...(d.code !== undefined && { code: String(d.code) }),
          ...(d.source && { source: d.source }),
          ...(d.tags && { tags: d.tags }),
        })),
      );
    }
    // Problems of the SDK are for the people who make it.
    if (!path.startsWith(`${this.#root}/`)) return;
    const { [path]: _, ...rest } = this.problems;
    const now = fromServer(path, all);
    this.problems = now.length ? { ...rest, [path]: now } : rest;
  }

  // --- what Monaco asks for

  #places = (method: string, more: object = {}) =>
    async (m: editor.ITextModel, p: { lineNumber: number; column: number }, k: CancellationToken): Promise<languages.LocationLink[]> => {
      const found = c.toLocations(await this.#try(method, { ...this.#at(m, p), ...more }, k));
      await this.#bench?.ensureModels(found.map((f) => f.uri));
      return found.map((f) => ({
        uri: monaco.Uri.parse(f.uri),
        range: f.full,
        targetSelectionRange: f.range,
        ...(f.origin && { originSelectionRange: f.origin }),
      }));
    };

  async #edit(e: c.LspWorkspaceEdit): Promise<languages.WorkspaceEdit> {
    const files = c.editsOf(e);
    await this.#bench?.ensureModels(files.map((f) => f.uri));
    return {
      edits: files.flatMap((f) =>
        f.edits.map((x) => ({ resource: monaco.Uri.parse(f.uri), versionId: undefined, textEdit: { range: c.fromLspRange(x.range), text: x.newText } })),
      ),
    };
  }

  #register(can: any): void {
    const L = monaco.languages;
    const text = (d: any) => ({ value: c.toMarkdown(d).join("\n\n") });
    const items = new WeakMap<object, any>();
    const details = (i: any) => ({
      ...(i.documentation && { documentation: text(i.documentation) }),
      ...(i.detail && { detail: i.detail }),
      ...(i.additionalTextEdits && {
        additionalTextEdits: i.additionalTextEdits.map((x: c.LspTextEdit) => ({ range: c.fromLspRange(x.range), text: x.newText })),
      }),
    });
    const symbols = (all: any[]): languages.DocumentSymbol[] =>
      all.map((s) => ({
        name: s.name,
        detail: s.detail ?? "",
        kind: s.kind - 1,
        tags: [],
        range: c.fromLspRange(s.range),
        selectionRange: c.fromLspRange(s.selectionRange),
        children: symbols(s.children ?? []),
      }));
    const help = can.signatureHelpProvider ?? {};

    this.#registered.push(
      L.registerCompletionItemProvider(RUST, {
        triggerCharacters: can.completionProvider?.triggerCharacters ?? [],
        provideCompletionItems: async (m, p, context, k) => {
          const asked = { triggerKind: context.triggerKind + 1, triggerCharacter: context.triggerCharacter };
          const r = await this.#try("textDocument/completion", { ...this.#at(m, p), context: asked }, k);
          const word = m.getWordUntilPosition(p);
          const usual: IRange = { startLineNumber: p.lineNumber, endLineNumber: p.lineNumber, startColumn: word.startColumn, endColumn: word.endColumn };
          const all: any[] = Array.isArray(r) ? r : (r?.items ?? []);
          return {
            incomplete: r?.isIncomplete ?? false,
            suggestions: all.map((i) => {
              const s: languages.CompletionItem = {
                label: i.labelDetails ? { label: i.label, detail: i.labelDetails.detail, description: i.labelDetails.description } : i.label,
                kind: L.CompletionItemKind[c.completionKind(i.kind)],
                insertText: i.textEdit?.newText ?? i.insertText ?? i.label,
                range: i.textEdit ? c.fromLspRange(i.textEdit.range) : usual,
                sortText: i.sortText,
                filterText: i.filterText,
                preselect: i.preselect,
                ...(i.insertTextFormat === 2 && { insertTextRules: L.CompletionItemInsertTextRule.InsertAsSnippet }),
                ...details(i),
              };
              items.set(s, i);
              return s;
            }),
          };
        },
        resolveCompletionItem: async (s, k) => {
          const i = items.get(s);
          const r = i && (await this.#try("completionItem/resolve", i, k));
          return r ? Object.assign(s, details(r)) : s;
        },
      }),
      L.registerHoverProvider(RUST, {
        provideHover: async (m, p, k) => {
          const r = await this.#try("textDocument/hover", this.#at(m, p), k);
          return r && { contents: c.toMarkdown(r.contents).map((value) => ({ value })), ...(r.range && { range: c.fromLspRange(r.range) }) };
        },
      }),
      L.registerSignatureHelpProvider(RUST, {
        signatureHelpTriggerCharacters: help.triggerCharacters ?? [],
        signatureHelpRetriggerCharacters: help.retriggerCharacters ?? [],
        provideSignatureHelp: async (m, p, k) => {
          const r = await this.#try("textDocument/signatureHelp", this.#at(m, p), k);
          if (!r?.signatures?.length) return null;
          const value: languages.SignatureHelp = {
            activeSignature: r.activeSignature ?? 0,
            activeParameter: r.activeParameter ?? 0,
            signatures: r.signatures.map((s: any) => ({
              label: s.label,
              parameters: s.parameters ?? [],
              ...(s.activeParameter !== undefined && { activeParameter: s.activeParameter }),
              ...(s.documentation && { documentation: text(s.documentation) }),
            })),
          };
          return { value, dispose() {} };
        },
      }),
      L.registerDefinitionProvider(RUST, { provideDefinition: this.#places("textDocument/definition") }),
      L.registerTypeDefinitionProvider(RUST, { provideTypeDefinition: this.#places("textDocument/typeDefinition") }),
      L.registerReferenceProvider(RUST, {
        provideReferences: async (m, p, context, k) =>
          (await this.#places("textDocument/references", { context })(m, p, k)).map((l) => ({ uri: l.uri, range: l.targetSelectionRange ?? l.range })),
      }),
      L.registerRenameProvider(RUST, {
        resolveRenameLocation: async (m, p, k) => {
          const r = await this.#ask("textDocument/prepareRename", this.#at(m, p), k);
          const range = c.fromLspRange(r.range ?? r);
          return { range, text: r.placeholder ?? m.getValueInRange(range) };
        },
        provideRenameEdits: async (m, p, newName, k) => {
          try {
            return await this.#edit((await this.#ask("textDocument/rename", { ...this.#at(m, p), newName }, k)) ?? {});
          } catch (e) {
            return { edits: [], rejectReason: (e as Error).message };
          }
        },
      }),
      L.registerDocumentFormattingEditProvider(RUST, {
        provideDocumentFormattingEdits: async (m, o, k) => {
          const options = { tabSize: o.tabSize, insertSpaces: o.insertSpaces };
          const r: c.LspTextEdit[] | null = await this.#try("textDocument/formatting", { ...this.#document(m), options }, k);
          return (r ?? []).map((x) => ({ range: c.fromLspRange(x.range), text: x.newText }));
        },
      }),
      L.registerDocumentSymbolProvider(RUST, {
        provideDocumentSymbols: async (m, k) => symbols((await this.#try("textDocument/documentSymbol", this.#document(m), k)) ?? []),
      }),
      L.registerCodeActionProvider(RUST, {
        provideCodeActions: async (m, range, context, k) => {
          const diagnostics = context.markers.map((x) => ({ range: c.toLspRange(x), message: x.message, code: x.code, source: x.source }));
          const asked = { ...this.#document(m), range: c.toLspRange(range), context: { diagnostics } };
          const r: any[] = (await this.#try("textDocument/codeAction", asked, k)) ?? [];
          const actions = r
            .filter((a) => a.edit || a.data)
            .map((a) => {
              const x: languages.CodeAction = { title: a.title, kind: a.kind, isPreferred: a.isPreferred };
              items.set(x, a);
              return x;
            });
          return { actions, dispose() {} };
        },
        resolveCodeAction: async (x, k) => {
          let a = items.get(x);
          if (a && !a.edit) a = await this.#try("codeAction/resolve", a, k);
          return a?.edit ? Object.assign(x, { edit: await this.#edit(a.edit) }) : x;
        },
      }),
    );
  }
}

export const language = new Language();

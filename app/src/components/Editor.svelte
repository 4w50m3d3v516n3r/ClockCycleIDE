<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { EditorSettings } from "../lib/api";
  import { bookmarks } from "../lib/bookmarks.svelte";
  import { editorMenu, marginMenu } from "../lib/commands";
  import { beside, countCycles, includedNames, selected, styleFor, sum, type LineCycles } from "../lib/cycles.svelte";
  import { debug } from "../lib/debug.svelte";
  import { hostPath } from "../lib/format";
  import { ide, type Doc } from "../lib/ide.svelte";
  import type { Command } from "../lib/menu";
  import { monaco } from "../lib/monaco";
  import { trail } from "../lib/navigation.svelte";
  import { t } from "../lib/strings";
  import ContextMenu from "./ContextMenu.svelte";

  let box: HTMLDivElement;
  let shown: Doc | null = null;
  let menu = $state.raw<{ x: number; y: number; first: boolean; margin: boolean } | null>(null);
  let marks: ReturnType<NonNullable<typeof ide.editor>["createDecorationsCollection"]> | undefined;
  /** The cycles of a `.s` file's lines, in the margin. */
  let cycleMarks: typeof marks;
  let bookmarkMarks: typeof marks;
  let counted: LineCycles[] = [];
  let countLater = 0;

  const FONTS = '"Cascadia Code", "Cascadia Mono", Consolas, "DejaVu Sans Mono", monospace';
  /** Tools > Options > Text Editor, as Monaco names it. */
  function settings(e: EditorSettings | undefined) {
    if (!e) return {};
    return {
      fontFamily: e.font ? `"${e.font.replaceAll('"', "")}", ${FONTS}` : FONTS,
      fontSize: e.fontSize,
      wordWrap: e.wordWrap ? ("on" as const) : ("off" as const),
      lineNumbers: e.lineNumbers ? ("on" as const) : ("off" as const),
      renderWhitespace: e.whitespace ? ("all" as const) : ("selection" as const),
      minimap: { enabled: e.map },
      rulers: e.guide ? [e.guide] : [],
      tabSize: e.tabSize,
      insertSpaces: e.insertSpaces,
      detectIndentation: e.adaptive,
    };
  }

  /** After another file comes, the editor moves the cursor a few times before it stays. */
  let settling = false;
  let settleTimer = 0;

  onMount(() => {
    const editor = monaco.editor.create(box, {
      model: null,
      theme: "clockcycle",
      automaticLayout: true,
      fontFamily: FONTS,
      fontSize: 14,
      minimap: { enabled: false },
      rulers: [100],
      scrollBeyondLastLine: false,
      fixedOverflowWidgets: true,
      contextmenu: false,
      glyphMargin: true,
      ...settings(ide.config?.editor),
    });
    marks = editor.createDecorationsCollection();
    cycleMarks = editor.createDecorationsCollection();
    bookmarkMarks = editor.createDecorationsCollection();
    // Navigate Backward and Forward: where the cursor is, once it stays.
    const moved = editor.onDidChangeCursorPosition((e) => {
      if (!settling) record(e.position);
    });
    // Counted again a moment after typing stops, and at once for another file.
    const typed = editor.onDidChangeModelContent(() => {
      clearTimeout(countLater);
      countLater = window.setTimeout(count, 150);
    });
    const other = editor.onDidChangeModel(() => {
      included.clear();
      count();
    });
    const selection = editor.onDidChangeCursorSelection(() => showSum());
    const click = editor.onMouseDown((e) => {
      const line = e.target.position?.lineNumber;
      if (e.target.type !== monaco.editor.MouseTargetType.GUTTER_GLYPH_MARGIN || !line || !e.event.leftButton || !shown) return;
      void debug.toggle({ kind: "line", file: hostPath(shown.model.uri), line });
    });
    ide.editor = editor;
    // Jumps to other files, also from lists of references.
    const opener = monaco.editor.registerEditorOpener({
      openCodeEditor: async (_, uri, at) => {
        const range = at && ("startLineNumber" in at ? at : { startLineNumber: at.lineNumber, startColumn: at.column, endLineNumber: at.lineNumber, endColumn: at.column });
        await ide.openUri(uri.toString(), range);
        return true;
      },
    });
    show(ide.active);
    return () => {
      remember();
      ide.editor = null;
      opener.dispose();
      click.dispose();
      moved.dispose();
      clearTimeout(settleTimer);
      typed.dispose();
      other.dispose();
      selection.dispose();
      clearTimeout(countLater);
      selected.sum = null;
      editor.dispose();
    };
  });

  function remember() {
    if (shown && !shown.model.isDisposed()) shown.view = ide.editor?.saveViewState() ?? null;
  }

  /** For Navigate Backward and Forward. */
  function record(at: { lineNumber: number; column: number }) {
    const doc = ide.active;
    if (doc && doc === shown && !doc.designing && !doc.reading && ide.code !== "front" && !ide.player?.front)
      trail.moved({ uri: doc.model.uri.toString(), line: at.lineNumber, column: at.column });
  }

  /** Another file, or the same one as text again: its place counts once the cursor stays. */
  function settle() {
    settling = true;
    clearTimeout(settleTimer);
    settleTimer = window.setTimeout(() => {
      settling = false;
      const at = ide.editor?.getPosition();
      if (at) record(at);
    }, 60);
  }

  // A drawing or a page is a place of its own; a text's place is where its cursor is.
  $effect(() => {
    const doc = ide.active;
    if (!doc || ide.code === "front" || ide.player?.front) return;
    if (doc.designing || doc.reading) untrack(() => trail.moved({ uri: doc.model.uri.toString(), line: 0, column: 0 }));
    else untrack(settle);
  });

  // Tools > Options.
  $effect(() => {
    const e = ide.config?.editor;
    if (!e) return;
    untrack(() => {
      ide.editor?.updateOptions(settings(e));
      for (const model of monaco.editor.getModels()) {
        if (e.adaptive) model.detectIndentation(e.insertSpaces, e.tabSize);
        else model.updateOptions({ tabSize: e.tabSize, indentSize: e.tabSize, insertSpaces: e.insertSpaces });
      }
    });
  });


  function show(doc: Doc | null) {
    const editor = ide.editor;
    if (!editor || doc === shown) return;
    remember();
    shown = doc;
    editor.setModel(doc?.model ?? null);
    if (!doc) return;
    editor.updateOptions({ readOnly: doc.path === null });
    if (doc.view) editor.restoreViewState(doc.view);
    if (!doc.designing && !doc.reading) editor.focus();
  }

  /** The commands are for what was clicked, or for the selection if the click was in it. */
  function context(e: MouseEvent) {
    e.preventDefault();
    const editor = ide.editor;
    const target = editor?.getTargetAtClientPoint(e.clientX, e.clientY);
    const at = target?.position;
    if (!editor || !at) return;
    const margin = target.type === monaco.editor.MouseTargetType.GUTTER_GLYPH_MARGIN;
    if (margin || !editor.getSelections()?.some((s) => s.containsPosition(at))) editor.setPosition(at);
    menu = { x: e.clientX, y: e.clientY, first: false, margin };
  }

  function key(e: KeyboardEvent) {
    if (e.key !== "ContextMenu" && !(e.key === "F10" && e.shiftKey)) return;
    e.preventDefault();
    e.stopPropagation();
    const cursor = ide.editor?.getPosition();
    const at = cursor && ide.editor?.getScrolledVisiblePosition(cursor);
    const r = box.getBoundingClientRect();
    if (at) menu = { x: r.left + at.left, y: r.top + at.top + at.height, first: true, margin: false };
  }

  function close(chosen: Command | null) {
    menu = null;
    ide.editor?.focus();
    void chosen?.run();
  }

  $effect(() => {
    const doc = ide.active;
    untrack(() => show(doc));
  });
  // From the drawing to its text.
  $effect(() => {
    if (ide.active?.asCode) ide.editor?.focus();
  });

  // Breakpoints, and the line that comes next.
  $effect(() => {
    const doc = ide.active;
    if (!doc) return;
    const file = hostPath(doc.model.uri);
    const line = (n: number) => ({ startLineNumber: n, startColumn: 1, endLineNumber: n, endColumn: 1 });
    const now = debug.marked(file);
    const arrow = now && (now.caller ? "debug-caller" : "debug-line");
    const all: Parameters<NonNullable<typeof marks>["set"]>[0][number][] = debug.inFile(file).map((b) => {
      const problem = debug.bound(b)?.problem;
      const classes = ["breakpoint", !b.enabled && "off", problem && "problem", (b.condition || b.hits.rule !== "always") && "conditional"];
      // One picture for both.
      if (now?.line === debug.lineOf(b)) classes.push(`${arrow}-arrow`);
      return {
        range: line(debug.lineOf(b)),
        options: {
          glyphMarginClassName: classes.filter(Boolean).join(" "),
          glyphMarginHoverMessage: { value: problem ? `⚠ ${problem}` : b.condition ? `${t.when} ${b.condition}` : t.breakpoint },
          stickiness: monaco.editor.TrackedRangeStickiness.NeverGrowsWhenTypingAtEdges,
        },
      };
    });
    if (now && arrow) {
      const glyph = debug.inFile(file).some((b) => debug.lineOf(b) === now.line) ? {} : { glyphMarginClassName: `${arrow}-arrow` };
      all.push({ range: line(now.line), options: { isWholeLine: true, className: arrow, marginClassName: arrow, ...glyph, zIndex: 10 } });
    }
    untrack(() => marks?.set(all));
  });

  // Bookmarks, beside the breakpoints: after the file is in the editor, as they are.
  $effect(() => {
    const doc = ide.active;
    if (!doc) return;
    const all = bookmarks.inFile(hostPath(doc.model.uri)).map((b) => ({
      range: { startLineNumber: b.line, startColumn: 1, endLineNumber: b.line, endColumn: 1 },
      options: {
        glyphMarginClassName: "bookmark",
        glyphMargin: { position: monaco.editor.GlyphMarginLane.Right },
        glyphMarginHoverMessage: { value: b.name },
        stickiness: monaco.editor.TrackedRangeStickiness.NeverGrowsWhenTypingAtEdges,
      },
    }));
    untrack(() => bookmarkMarks?.set(all));
  });

  /** The texts of the files that the shown `.s` file includes, by host path: read once for each file shown. Null
   *  while it is read, or when it isn't there (the build makes some). */
  const included = new Map<string, string | null>();

  /** What the file includes, as far as it has been read: beside it, and what those include. */
  function includes(model: NonNullable<ReturnType<NonNullable<typeof ide.editor>["getModel"]>>): Record<string, string> {
    const dir = hostPath(model.uri).replace(/\/[^/]*$/, "");
    const texts: Record<string, string> = {};
    const names = includedNames(model.getValue());
    let seen = 0;
    // The array grows while it is gone through: what the included files include.
    for (const name of names) {
      if (++seen > 32) break;
      if (name in texts) continue;
      const file = beside(dir, name);
      const text = ide.openText(file) ?? included.get(file);
      if (text === undefined) {
        included.set(file, null);
        void ide.textOf(file).then((t) => {
          included.set(file, t);
          if (t !== null) count();
        });
      } else if (text !== null) {
        texts[name] = text;
        names.push(...includedNames(text));
      }
    }
    return texts;
  }

  function count() {
    const editor = ide.editor;
    const model = editor?.getModel();
    const on = !!model && model.getLanguageId() === "mos-asm" && ide.view.cycles;
    try {
      counted = on ? countCycles(model.getValue(), includes(model)) : [];
    } catch {
      counted = [];
    }
    editor?.updateOptions({ lineDecorationsWidth: on ? 32 : 10 });
    cycleMarks?.set(
      counted.flatMap((c, i) =>
        c ? [{ range: { startLineNumber: i + 1, startColumn: 1, endLineNumber: i + 1, endColumn: 1 }, options: { linesDecorationsClassName: `cycles ${styleFor(c[2])}` } }] : [],
      ),
    );
    showSum();
  }

  /** The selected lines' cycles, for the status bar. A selection that ends at a line's start leaves that line out. */
  function showSum() {
    const all = ide.editor?.getSelections() ?? [];
    const total = { least: 0, most: 0, lines: 0 };
    for (const s of all) {
      if (!counted.length || s.isEmpty()) continue;
      const last = s.endColumn === 1 && s.endLineNumber > s.startLineNumber ? s.endLineNumber - 1 : s.endLineNumber;
      const x = sum(counted, s.startLineNumber, last);
      total.least += x.least;
      total.most += x.most;
      total.lines += x.lines;
    }
    selected.sum = total.lines ? total : null;
  }

  // View > Cycle Counts.
  $effect(() => {
    void ide.view.cycles;
    untrack(count);
  });

  // The value of what is under the mouse.
  onMount(() => {
    const hover = monaco.languages.registerHoverProvider(["rust", "mos-asm"], {
      provideHover: async (model, at) => {
        const word = model.getWordAtPosition(at);
        if (!debug.isStopped || !word) return null;
        // `player.x` as a whole, if the mouse is on `x`.
        const before = /(?:[A-Za-z_]\w*\.)*$/.exec(model.getLineContent(at.lineNumber).slice(0, word.startColumn - 1))![0];
        const v = await debug.evaluate(before + word.word).catch(() => null);
        if (!v) return null;
        const range = { startLineNumber: at.lineNumber, endLineNumber: at.lineNumber, startColumn: word.startColumn - before.length, endColumn: word.endColumn };
        return { range, contents: [{ value: "```rust\n" + `${v.name} = ${v.value}` + "\n```" }] };
      },
    });
    return () => hover.dispose();
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div bind:this={box} class="editor" style:visibility={ide.active && !ide.active.designing && !ide.active.reading && ide.code !== "front" && !ide.player?.front ? "visible" : "hidden"} oncontextmenu={context} onkeydowncapture={key}></div>
{#if menu}<ContextMenu items={menu.margin ? marginMenu : editorMenu} label={t.editor} at={menu} first={menu.first} onclose={close} />{/if}

<style>
  .editor { flex: 1; min-height: 0; }
  .editor :global(.breakpoint) { cursor: pointer; display: grid; place-items: center; }
  .editor :global(.breakpoint::before) { content: ""; width: 12px; height: 12px; border-radius: 50%; background: #e0485a; box-sizing: border-box; }
  .editor :global(.breakpoint.conditional::after) { content: "+"; position: absolute; color: #fff; font: 700 11px/12px "Segoe UI", sans-serif; }
  .editor :global(.breakpoint.off::before), .editor :global(.breakpoint.problem::before) { background: none; border: 2px solid #e0485a; }
  .editor :global(.breakpoint.problem::after) { content: "!"; position: absolute; color: var(--warning); font: 700 10px/12px "Segoe UI", sans-serif; }
  .editor :global(.bookmark) { display: grid; place-items: center; }
  .editor :global(.bookmark::before) { content: ""; width: 8px; height: 12px; background: #4f8fd8; clip-path: polygon(0 0, 100% 0, 100% 100%, 50% 72%, 0 100%); }
  .editor :global(.cycles) { color: var(--quiet); font: 11px "Cascadia Mono", Consolas, monospace; text-align: right; padding-right: 6px; box-sizing: border-box; display: flex; align-items: center; justify-content: flex-end; }
  .editor :global(.debug-line) { background: #6b591d80; }
  .editor :global(.debug-caller) { background: #2c5a3280; }
  .editor :global(.debug-line-arrow), .editor :global(.debug-caller-arrow) { display: grid; place-items: center; }
  .editor :global(.debug-line-arrow::after) { content: ""; position: absolute; border: 5px solid transparent; border-left: 8px solid #f5cf45; translate: 3px 0; }
  .editor :global(.debug-caller-arrow::after) { content: ""; position: absolute; border: 5px solid transparent; border-left: 8px solid #6fcf7c; translate: 3px 0; }
</style>

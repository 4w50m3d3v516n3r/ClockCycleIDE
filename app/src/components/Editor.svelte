<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { editorMenu } from "../lib/commands";
  import { ide, type Doc } from "../lib/ide.svelte";
  import type { Command } from "../lib/menu";
  import { monaco } from "../lib/monaco";
  import { t } from "../lib/strings";
  import ContextMenu from "./ContextMenu.svelte";

  let box: HTMLDivElement;
  let shown: Doc | null = null;
  let menu = $state.raw<{ x: number; y: number; first: boolean } | null>(null);

  onMount(() => {
    const editor = monaco.editor.create(box, {
      model: null,
      theme: "clockcycle",
      automaticLayout: true,
      fontFamily: '"Cascadia Code", "Cascadia Mono", Consolas, "DejaVu Sans Mono", monospace',
      fontSize: ide.config?.fontSize ?? 14,
      minimap: { enabled: false },
      rulers: [100],
      scrollBeyondLastLine: false,
      fixedOverflowWidgets: true,
      contextmenu: false,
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
      editor.dispose();
    };
  });

  function remember() {
    if (shown && !shown.model.isDisposed()) shown.view = ide.editor?.saveViewState() ?? null;
  }

  function show(doc: Doc | null) {
    const editor = ide.editor;
    if (!editor || doc === shown) return;
    remember();
    shown = doc;
    editor.setModel(doc?.model ?? null);
    if (!doc) return;
    editor.updateOptions({ readOnly: doc.path === null });
    if (doc.view) editor.restoreViewState(doc.view);
    editor.focus();
  }

  /** The commands are for what was clicked, or for the selection if the click was in it. */
  function context(e: MouseEvent) {
    e.preventDefault();
    const editor = ide.editor;
    const at = editor?.getTargetAtClientPoint(e.clientX, e.clientY)?.position;
    if (!editor || !at) return;
    if (!editor.getSelections()?.some((s) => s.containsPosition(at))) editor.setPosition(at);
    menu = { x: e.clientX, y: e.clientY, first: false };
  }

  function key(e: KeyboardEvent) {
    if (e.key !== "ContextMenu" && !(e.key === "F10" && e.shiftKey)) return;
    e.preventDefault();
    e.stopPropagation();
    const cursor = ide.editor?.getPosition();
    const at = cursor && ide.editor?.getScrolledVisiblePosition(cursor);
    const r = box.getBoundingClientRect();
    if (at) menu = { x: r.left + at.left, y: r.top + at.top + at.height, first: true };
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
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div bind:this={box} class="editor" style:visibility={ide.active ? "visible" : "hidden"} oncontextmenu={context} onkeydowncapture={key}></div>
{#if menu}<ContextMenu items={editorMenu} label={t.editor} at={menu} first={menu.first} onclose={close} />{/if}

<style>
  .editor { flex: 1; min-height: 0; }
</style>

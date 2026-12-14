<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { ide, type Doc } from "../lib/ide.svelte";
  import { monaco } from "../lib/monaco";

  let box: HTMLDivElement;
  let shown: Doc | null = null;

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

  $effect(() => {
    const doc = ide.active;
    untrack(() => show(doc));
  });
</script>

<div bind:this={box} style:visibility={ide.active ? "visible" : "hidden"}></div>

<style>
  div { flex: 1; min-height: 0; }
</style>

<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import AttachDialog from "./components/AttachDialog.svelte";
  import BreakpointDialog from "./components/BreakpointDialog.svelte";
  import Dialog from "./components/Dialog.svelte";
  import MenuBar from "./components/MenuBar.svelte";
  import NewProject from "./components/NewProject.svelte";
  import Setup from "./components/Setup.svelte";
  import Toolbar from "./components/Toolbar.svelte";
  import Welcome from "./components/Welcome.svelte";
  import Workbench from "./components/Workbench.svelte";
  import { everything } from "./lib/commands";
  import { debug } from "./lib/debug.svelte";
  import { dialogs } from "./lib/dialog.svelte";
  import { ide } from "./lib/ide.svelte";
  import { Shortcuts, strokeOf } from "./lib/menu";

  onMount(() => {
    void ide.begin();
    const window = getCurrentWindow();
    void window.onCloseRequested((e) => {
      e.preventDefault();
      void ide.exit();
    });
    void window.onFocusChanged((e) => e.payload && void ide.look());
  });

  const shortcuts = new Shortcuts(everything);
  // The browser inside would load the page anew, print it, or search in it. The editor may still have them.
  const BROWSER = ["ctrl+shift+r", "ctrl+p", "ctrl+j", "ctrl+u", "f1", "f3", "f7"];

  function key(e: KeyboardEvent) {
    // AltGr writes letters, though it looks like Ctrl and Alt.
    if (e.getModifierState("AltGraph")) return;
    const stroke = strokeOf(e);
    const found = shortcuts.press(stroke);
    if (found || BROWSER.includes(stroke)) e.preventDefault();
    if (!found) return;
    e.stopPropagation();
    if (found !== "waiting" && !dialogs.waiting.length && !debug.editing && !ide.attaching && (found.enabled?.() ?? true)) void found.run();
  }
</script>

<!-- The browser's own menu offers to load the page anew. Text fields keep it. -->
<svelte:window onkeydowncapture={key} oncontextmenu={(e) => !(e.target as HTMLElement).closest("input") && e.preventDefault()} />

<div class="frame">
  <MenuBar />
  {#if ide.view.toolbar}<Toolbar />{/if}
  <div class="page">
    {#if ide.page === "setup"}
      <Setup />
    {:else if ide.page === "new"}
      <NewProject />
    {:else if ide.project}
      <Workbench />
    {:else}
      <Welcome />
    {/if}
  </div>
</div>
{#each debug.editing ? [debug.editing] : [] as breakpoint (breakpoint)}
  <BreakpointDialog {breakpoint} />
{/each}
{#if ide.attaching}<AttachDialog />{/if}
{#each dialogs.waiting.slice(0, 1) as question (question)}
  <Dialog {question} />
{/each}

<style>
  .frame { height: 100%; display: flex; flex-direction: column; }
  .page { flex: 1; min-height: 0; }
</style>

<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import Dialog from "./components/Dialog.svelte";
  import NewProject from "./components/NewProject.svelte";
  import Setup from "./components/Setup.svelte";
  import Welcome from "./components/Welcome.svelte";
  import Workbench from "./components/Workbench.svelte";
  import { dialogs } from "./lib/dialog.svelte";
  import { ide } from "./lib/ide.svelte";

  onMount(() => {
    void ide.begin();
    const window = getCurrentWindow();
    void window.onCloseRequested(async (e) => {
      e.preventDefault();
      if (dialogs.waiting.length) return;
      if (await ide.closeProject()) await window.destroy();
    });
    void window.onFocusChanged((e) => e.payload && void ide.look());
  });

  const KEYS: Record<string, (() => unknown) | undefined> = {
    f5: () => ide.build(true),
    "shift+f5": () => ide.cancel(),
    "ctrl+shift+b": () => ide.build(false),
    "ctrl+s": () => ide.save(),
    "ctrl+shift+s": () => ide.saveAll(),
    "ctrl+w": () => ide.active && ide.closeTab(ide.active),
    "ctrl+tab": () => ide.nextTab(1),
    "ctrl+shift+tab": () => ide.nextTab(-1),
    // The browser inside would load the page anew or print it.
    "ctrl+r": () => {},
    "ctrl+shift+r": () => {},
    "ctrl+f5": () => {},
    "ctrl+p": () => {},
  };

  function key(e: KeyboardEvent) {
    const f = KEYS[`${e.ctrlKey || e.metaKey ? "ctrl+" : ""}${e.shiftKey ? "shift+" : ""}${e.key.toLowerCase()}`];
    if (!f || e.altKey) return;
    e.preventDefault();
    e.stopPropagation();
    if (!dialogs.waiting.length && ide.page === "main") void f();
  }
</script>

<svelte:window onkeydowncapture={key} />

{#if ide.page === "setup"}
  <Setup />
{:else if ide.page === "new"}
  <NewProject />
{:else if ide.project}
  <Workbench />
{:else}
  <Welcome />
{/if}
{#each dialogs.waiting.slice(0, 1) as question (question)}
  <Dialog {question} />
{/each}

<script lang="ts">
  import { tick } from "svelte";
  import { menus } from "../lib/commands";
  import { dialogs } from "../lib/dialog.svelte";
  import { ide } from "../lib/ide.svelte";
  import { parts, type Command } from "../lib/menu";
  import { t } from "../lib/strings";
  import Menu from "./Menu.svelte";

  let bar: HTMLElement;
  let open = $state<{ index: number; first: boolean } | null>(null);
  /** Who had the focus before: gets it back. */
  let before: HTMLElement | null = null;
  /** Alt was pressed, and nothing else since. */
  let alone = false;

  const button = (i: number) => bar.querySelectorAll<HTMLElement>(":scope > div > button")[i];

  function enter() {
    if (!bar.contains(document.activeElement)) before = document.activeElement as HTMLElement | null;
  }

  function show(index: number, first: boolean) {
    enter();
    open = { index: (index + menus.length) % menus.length, first };
  }

  async function leave(chosen: Command | null) {
    open = null;
    // The menu must be gone before the command looks for the focus.
    await tick();
    before?.focus();
    before = null;
    void chosen?.run();
  }

  /** In the bar itself, and what an open menu leaves over. */
  function key(e: KeyboardEvent) {
    const at = open?.index ?? menus.findIndex((_, i) => button(i) === document.activeElement);
    const go = (n: number) => (open ? show(n, true) : button((n + menus.length) % menus.length)?.focus());
    if (e.key === "ArrowRight") go(at + 1);
    else if (e.key === "ArrowLeft") go(at - 1);
    else if (e.key === "ArrowDown" || e.key === "Enter" || e.key === " ") show(at, true);
    else if (e.key === "Escape") void leave(null);
    else if (!letter(e.key)) return;
    e.preventDefault();
    e.stopPropagation();
  }

  function letter(k: string): boolean {
    const i = menus.findIndex((x) => parts(x.label)[1].toLowerCase() === k.toLowerCase());
    if (i >= 0) show(i, true);
    return i >= 0;
  }

  /** Alt+F opens a menu; Alt alone and F10 go to the bar, and back again. */
  function down(e: KeyboardEvent) {
    alone = e.key === "Alt" && !e.ctrlKey && !e.shiftKey && !e.repeat;
    if (dialogs.waiting.length) return;
    if (e.altKey && !e.ctrlKey && !e.shiftKey && e.key.length === 1 && letter(e.key)) {
      e.preventDefault();
      e.stopPropagation();
    } else if (e.key === "F10" && !e.shiftKey && !e.ctrlKey) {
      e.preventDefault();
      e.stopPropagation();
      toggle();
    }
  }

  function up(e: KeyboardEvent) {
    if (e.key !== "Alt" || !alone || dialogs.waiting.length) return;
    alone = false;
    e.preventDefault();
    toggle();
  }

  function toggle() {
    if (bar.contains(document.activeElement)) return void leave(null);
    enter();
    button(0)?.focus();
  }

  function outside(e: PointerEvent) {
    alone = false;
    if (open && !bar.contains(e.target as Node)) open = null;
  }
</script>

<svelte:window onkeydowncapture={down} onkeyupcapture={up} onpointerdowncapture={outside} onblur={() => ((alone = false), (open = null))} />

<nav>
  <div bind:this={bar} class="bar" role="menubar" aria-label={t.menuBar} tabindex="-1" onkeydown={key}>
    {#each menus as menu, i (menu.label)}
      {@const [a, letter, b] = parts(menu.label)}
      <div class="top" role="none">
        <button
          class={["plain", open?.index === i && "open"]}
          role="menuitem"
          aria-haspopup="menu"
          aria-expanded={open?.index === i}
          tabindex="-1"
          onpointerdown={(e) => (enter(), e.preventDefault())}
          onclick={() => (open?.index === i ? void leave(null) : show(i, false))}
          onmouseenter={() => open && open.index !== i && show(i, false)}
        >{a}<u>{letter}</u>{b}</button>
        {#if open?.index === i}
          <div class="below"><Menu items={menu.items()} label={menu.label.replace("&", "")} first={open.first} onclose={leave} /></div>
        {/if}
      </div>
    {/each}
  </div>
  {#if ide.project}<strong>{ide.project.name}</strong>{/if}
</nav>

<style>
  nav { display: flex; align-items: center; padding: 2px 6px; background: var(--raised); }
  .bar { display: flex; }
  .top { position: relative; }
  .top > button { padding: 2px 9px; border-radius: 3px; }
  .top > button.open, .top > button:focus-visible { background: var(--hover); outline: none; }
  .below { position: absolute; left: 0; top: 100%; z-index: 100; }
  strong { margin-left: 18px; padding: 1px 10px; font-weight: 600; background: var(--hover); border-radius: 3px; }
  u { text-underline-offset: 2px; }
</style>

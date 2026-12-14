<script lang="ts">
  // A menu that is open: from the menu bar, from a click with the right button, or a submenu.
  import { onMount } from "svelte";
  import { isSubmenu, keyText, parts, type Command, type Item } from "../lib/menu";
  import Icon from "./Icon.svelte";
  import Self from "./Menu.svelte";

  interface Props {
    items: Item[];
    label: string;
    /** With the keyboard: the first entry is chosen at once. */
    first?: boolean;
    /** Where in the window; otherwise its parent says it. */
    at?: { x: number; y: number };
    /** null: closed without a choice. */
    onclose: (chosen: Command | null) => void;
    /** Closes only this menu: for submenus. */
    onback?: () => void;
  }
  let { items, label, first = false, at, onclose, onback }: Props = $props();
  let box: HTMLElement;
  let sub = $state<{ index: number; first: boolean } | null>(null);

  const entries = () => [...box.querySelectorAll<HTMLButtonElement>(":scope > .entry > button:not(:disabled)")];

  onMount(() => {
    (first ? entries()[0] : box)?.focus();
    // Never outside of the window.
    const r = box.getBoundingClientRect();
    if (r.right > innerWidth) box.style.translate = `${innerWidth - r.right - 4}px 0`;
    if (r.bottom > innerHeight) box.style.translate = `${r.right > innerWidth ? innerWidth - r.right - 4 : 0}px ${Math.max(-r.top, innerHeight - r.bottom - 4)}px`;
  });

  function choose(i: number, first: boolean) {
    const item = items[i]!;
    if (item === "-") return;
    if (isSubmenu(item)) sub = { index: i, first };
    else if (item.enabled?.() ?? true) onclose(item);
  }

  function key(e: KeyboardEvent) {
    const all = entries();
    const now = all.indexOf(document.activeElement as HTMLButtonElement);
    const index = () => Number(all[now]?.dataset.index ?? -1);
    const go = (n: number) => all[(n + all.length) % all.length]?.focus();
    let done = true;
    if (e.key === "ArrowDown") go(now + 1);
    else if (e.key === "ArrowUp") go(now < 0 ? -1 : now - 1);
    else if (e.key === "Home") go(0);
    else if (e.key === "End") go(-1);
    else if (e.key === "Escape") onback ? onback() : onclose(null);
    // Opened with the mouse, it doesn't have the focus.
    else if (e.key === "ArrowLeft" && sub) back(sub.index);
    else if (e.key === "ArrowLeft" && onback) onback();
    else if (e.key === "ArrowRight" && now >= 0 && isSubmenu(items[index()]!)) choose(index(), true);
    else if ((e.key === "Enter" || e.key === " ") && now >= 0) choose(index(), true);
    else if (e.key.length === 1 && !e.ctrlKey) {
      const i = items.findIndex((x) => x !== "-" && parts(x.label)[1].toLowerCase() === e.key.toLowerCase());
      if (i >= 0) choose(i, true);
    } else done = false;
    if (!done) return;
    e.preventDefault();
    e.stopPropagation();
  }

  function over(e: MouseEvent, i: number) {
    (e.currentTarget as HTMLElement).querySelector("button")?.focus({ preventScroll: true });
    const item = items[i]!;
    if (sub?.index !== i) sub = item !== "-" && isSubmenu(item) ? { index: i, first: false } : null;
  }

  function back(i: number) {
    sub = null;
    box.querySelector<HTMLElement>(`:scope > .entry > [data-index="${i}"]`)?.focus();
  }
</script>

<div bind:this={box} class="menu" role="menu" aria-label={label} tabindex="-1" style={at && `position: fixed; left: ${at.x}px; top: ${at.y}px`} onkeydown={key}>
  {#each items as item, i (i)}
    {#if item === "-"}
      <hr />
    {:else}
      {@const [a, letter, b] = parts(item.label)}
      {@const command = isSubmenu(item) ? null : item}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="entry" onmouseenter={(e) => over(e, i)}>
        <button
          class="plain"
          role={command?.checked ? "menuitemcheckbox" : "menuitem"}
          aria-checked={command?.checked?.()}
          aria-haspopup={command ? undefined : "menu"}
          aria-expanded={command ? undefined : sub?.index === i}
          data-index={i}
          tabindex="-1"
          disabled={command?.enabled ? !command.enabled() : false}
          onclick={() => choose(i, false)}
        >
          <span class="mark">{#if command?.checked?.()}✓{:else if command?.icon}<Icon name={command.icon} />{/if}</span>
          <span class="label">{a}{#if letter}<u>{letter}</u>{/if}{b}</span>
          <span class="keys">{command ? (command.keys?.[0] ? keyText(command.keys[0]) : "") : "▸"}</span>
        </button>
        {#if sub?.index === i && isSubmenu(item)}
          {#key sub}<div class="sub"><Self items={item.items()} label={item.label.replace("&", "")} first={sub.first} {onclose} onback={() => back(i)} /></div>{/key}
        {/if}
      </div>
    {/if}
  {/each}
</div>

<style>
  .menu { z-index: 100; width: max-content; background: var(--raised); border: 1px solid var(--line); border-radius: 4px; padding: 3px; box-shadow: 0 6px 20px #0008; outline: none; }
  .entry { position: relative; }
  button { display: flex; align-items: center; gap: 8px; width: 100%; padding: 3px 10px 3px 4px; border-radius: 3px; text-align: left; white-space: nowrap; }
  button:focus { background: var(--hover); outline: none; }
  .mark { width: 22px; display: grid; place-items: center; flex: none; }
  .keys { margin-left: auto; padding-left: 28px; color: var(--quiet); }
  .sub { position: absolute; left: 100%; top: -4px; z-index: 101; }
  hr { border: 0; border-top: 1px solid var(--line); margin: 3px 4px 3px 34px; }
  u { text-underline-offset: 2px; }
</style>

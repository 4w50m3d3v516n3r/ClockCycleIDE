// What menus and shortcuts are made of. The commands themselves are in commands.ts.

import { t } from "./strings";

export interface Command {
  /** `&` stands before the letter that is underlined. `…`: it asks something first. */
  label: string;
  /** The first is shown. Two strokes: "ctrl+k ctrl+d". */
  keys?: string[];
  /** The part of the window with the focus handles these keys itself. */
  ownKeys?: boolean;
  icon?: string;
  run: () => unknown;
  enabled?: () => boolean;
  /** With a mark in the menu. */
  checked?: () => boolean;
}

export interface Submenu {
  label: string;
  items: () => Item[];
}

export type Item = Command | Submenu | "-";

export const isSubmenu = (i: Item): i is Submenu => i !== "-" && "items" in i;

/** "Save &All" -> the text before, the letter, and the text after it. */
export function parts(label: string): [string, string, string] {
  const i = label.indexOf("&");
  return i < 0 ? [label, "", ""] : [label.slice(0, i), label.charAt(i + 1), label.slice(i + 2)];
}

/** The label without the mark, and without the dots: for buttons. */
export const plain = (label: string): string => label.replace("&", "").replace(/…$/, "");

/** "ctrl+k ctrl+d" -> "Ctrl+K, Ctrl+D", in German "Strg+K, Strg+D". The key itself can be "+" or " ". */
export const keyText = (keys: string): string =>
  keys
    .split(/ (?=\S)/)
    .map((stroke) => {
      const [, mods, key] = /^((?:ctrl\+|alt\+|shift\+)*)(.+)$/.exec(stroke) ?? ["", "", stroke];
      const names: Record<string, string> = t.keyNames;
      return [...mods!.split("+").filter(Boolean), key!].map((k) => names[k] ?? k.charAt(0).toUpperCase() + k.slice(1)).join("+");
    })
    .join(", ");

type Stroke = Pick<KeyboardEvent, "key" | "ctrlKey" | "altKey" | "shiftKey"> & { code?: string };

/** The keys as they are written in a command. "": only Ctrl, Shift or Alt so far. */
export function strokeOf(e: Stroke): string {
  if (["Control", "Shift", "Alt", "AltGraph", "Meta"].includes(e.key)) return "";
  // With Ctrl and Alt some keyboards write a third letter: the key itself counts.
  const letter = e.ctrlKey && e.altKey && !/^[a-z]$/i.test(e.key) ? /^Key([A-Z])$/.exec(e.code ?? "")?.[1] : undefined;
  // Shift and - write _ on English and German keyboards; Visual Studio's Ctrl+Shift+- means that key.
  const key = e.shiftKey && e.key === "_" ? "-" : e.key;
  return `${e.ctrlKey ? "ctrl+" : ""}${e.altKey ? "alt+" : ""}${e.shiftKey ? "shift+" : ""}${(letter ?? key).toLowerCase()}`;
}

/** Finds the command for keys, also for two strokes one after the other. */
export class Shortcuts {
  #first = "";
  #all: () => Command[];

  constructor(all: () => Command[]) {
    this.#all = all;
  }

  /** "waiting": the first of two strokes, or a second one that means nothing. null: not for us. */
  press(stroke: string): Command | "waiting" | null {
    if (!stroke) return null;
    const keys = this.#first ? `${this.#first} ${stroke}` : stroke;
    const second = !!this.#first;
    this.#first = "";
    const mine = this.#all().filter((c) => !c.ownKeys);
    // One key can mean two things, for example start and continue. Only one of them is possible at a time.
    const found = mine.filter((c) => c.keys?.includes(keys));
    if (found.length) return found.find((c) => c.enabled?.() ?? true) ?? found[0]!;
    if (second) return "waiting";
    if (!mine.some((c) => c.keys?.some((k) => k.startsWith(`${keys} `)))) return null;
    this.#first = keys;
    return "waiting";
  }
}

// What menus and shortcuts are made of. The commands themselves are in commands.ts.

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

/** "ctrl+k ctrl+d" -> "Ctrl+K, Ctrl+D" */
export const keyText = (keys: string): string =>
  keys
    .split(" ")
    .map((stroke) =>
      stroke
        .split("+")
        .map((k) => (k === "cancel" ? "Break" : k.charAt(0).toUpperCase() + k.slice(1)))
        .join("+"),
    )
    .join(", ");

type Stroke = Pick<KeyboardEvent, "key" | "ctrlKey" | "altKey" | "shiftKey">;

/** The keys as they are written in a command. "": only Ctrl, Shift or Alt so far. */
export function strokeOf(e: Stroke): string {
  if (["Control", "Shift", "Alt", "AltGraph", "Meta"].includes(e.key)) return "";
  return `${e.ctrlKey ? "ctrl+" : ""}${e.altKey ? "alt+" : ""}${e.shiftKey ? "shift+" : ""}${e.key.toLowerCase()}`;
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
    const found = mine.find((c) => c.keys?.includes(keys));
    if (found) return found;
    if (second) return "waiting";
    if (!mine.some((c) => c.keys?.some((k) => k.startsWith(`${keys} `)))) return null;
    this.#first = keys;
    return "waiting";
  }
}

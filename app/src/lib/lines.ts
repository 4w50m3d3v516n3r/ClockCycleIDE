// Where lines go while somebody types. The program that runs was built from an older text.

/** A change of a text as Monaco tells it. */
export interface Change {
  range: { startLineNumber: number; startColumn: number; endLineNumber: number; endColumn: number };
  text: string;
}

interface Shift {
  /** The lines behind this one move or go away. 0: from the first line on. */
  after: number;
  removed: number;
  added: number;
}

function shiftOf({ range: r, text }: Change): Shift {
  const added = text.split("\n").length - 1;
  const removed = r.endLineNumber - r.startLineNumber;
  // Whole lines before this one: it moves down itself.
  const whole = r.startColumn === 1 && r.endColumn === 1 && (added > 0 || removed > 0) && (added === 0 || text.endsWith("\n"));
  return { after: whole ? r.startLineNumber - 1 : r.startLineNumber, removed, added };
}

/** The line's new number. One that was removed is where the change is now. */
export function moved(line: number, change: Change): number {
  const { after, removed, added } = shiftOf(change);
  if (line <= after) return line;
  return line > after + removed ? line + added - removed : Math.max(1, after);
}

/** Between the lines in the editor and those of the program that was built. */
export class LineMap {
  /** For each line of the editor, the first at 0, its number in the program. 0: it is new. */
  #built: number[] = [];

  constructor(lines: number) {
    this.reset(lines);
  }

  /** The text is what will be built. */
  reset(lines: number): void {
    this.#built = Array.from({ length: lines }, (_, i) => i + 1);
  }

  change(c: Change): void {
    const { after, removed, added } = shiftOf(c);
    this.#built.splice(after, removed, ...Array<number>(added).fill(0));
  }

  /** 0: not in the program. */
  toBuilt(line: number): number {
    return this.#built[line - 1] ?? 0;
  }

  /** 0: somebody has removed it. */
  toEditor(line: number): number {
    return line ? this.#built.indexOf(line) + 1 : 0;
  }
}

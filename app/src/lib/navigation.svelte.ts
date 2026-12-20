// View > Navigate Backward and Forward: the places where the cursor was, as Visual Studio remembers them.

/** A place in a file. Line 0: the file itself, as its designer or page shows it. */
export interface Spot {
  uri: string;
  line: number;
  column: number;
}

/** Closer than this, in the same file, is the same place: it moved there while somebody typed or read. */
const NEAR = 10;
const MOST = 100;
/** After a jump the editor moves the cursor a few times before it stays. */
const SETTLE = 150;

export class Trail {
  spots = $state.raw<Spot[]>([]);
  /** The place where the cursor is now. */
  at = $state(-1);
  /** Going back or forward: where it lands is the place itself, even if a line is gone since. */
  #going = 0;

  /** The cursor is here now. A place far from the last one is new; else the last one moves with it. */
  moved(s: Spot): void {
    const now = this.spots[this.at];
    if (now && (this.#going || (now.uri === s.uri && (now.line === 0) === (s.line === 0) && Math.abs(now.line - s.line) < NEAR))) {
      if (now.uri === s.uri && (now.line !== s.line || now.column !== s.column)) this.spots = this.spots.with(this.at, s);
      return;
    }
    const all = [...this.spots.slice(0, this.at + 1), s].slice(-MOST);
    this.spots = all;
    this.at = all.length - 1;
  }

  get canBack(): boolean {
    return this.at > 0;
  }

  get canForward(): boolean {
    return this.at < this.spots.length - 1;
  }

  /** `go` shows a place; false: it is gone, and so is its place here. */
  async back(go: (s: Spot) => Promise<boolean>): Promise<void> {
    await this.#step(-1, go);
  }

  async forward(go: (s: Spot) => Promise<boolean>): Promise<void> {
    await this.#step(1, go);
  }

  async #step(by: number, go: (s: Spot) => Promise<boolean>): Promise<void> {
    let from = this.at;
    for (let i = from + by; i >= 0 && i < this.spots.length; ) {
      const s = this.spots[i]!;
      this.at = i;
      this.#going++;
      let shown = false;
      try {
        shown = await go(s);
      } finally {
        setTimeout(() => this.#going--, SETTLE);
      }
      if (shown) return;
      // A file that is gone: its places go, too, and the next one is tried.
      const before = (n: number) => this.spots.slice(0, n).filter((x) => x.uri === s.uri).length;
      const gone = before(i);
      from -= before(from);
      this.spots = this.spots.filter((x) => x.uri !== s.uri);
      this.at = Math.max(0, Math.min(from, this.spots.length - 1));
      i = by < 0 ? i - gone - 1 : i - gone;
    }
  }

  clear(): void {
    this.spots = [];
    this.at = -1;
  }
}

export const trail = new Trail();

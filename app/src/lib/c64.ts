// What the window must know of the C64 to show its graphics.

/** The same as in crates/cc-vic/src/lib.rs; a test compares them. */
const list = (t: string): string[] => t.split(" ").map((c) => `#${c}`);
export const PALETTES = {
  colodore: list("000000 ffffff 96282e 5bd6ce 9f2dad 41b936 2724c4 eff347 9f4815 5e3500 da5f66 474747 787878 91ff84 6864ff aeaeae"),
  pepto: list("000000 ffffff 68372b 70a4b2 6f3d86 588d43 352879 b8c76f 6f4f25 433900 9a6759 444444 6c6c6c 9ad284 6c5eb5 959595"),
};

/** A PAL C64 shows so many pictures in a second. */
export const PICTURES = 50;

export type Play = "Loop" | "PingPong" | "Once";

/** The frame after `steps` steps. The same as `Figure::animate` in the generated code. */
export function playOrder(frames: number, play: Play, steps: number): number {
  if (frames < 2) return 0;
  if (play === "Once") return Math.min(steps, frames - 1);
  if (play === "Loop") return steps % frames;
  const at = steps % (2 * frames - 2);
  return at < frames ? at : 2 * frames - 2 - at;
}

/** The frame that is shown `pictures` pictures after the beginning, when each frame stays as long as `holds` says. */
export function frameAtTime(frames: number, play: Play, holds: number[], pictures: number): number {
  if (frames < 2) return 0;
  const long = (f: number) => Math.max(1, holds[f] ?? 1);
  // One round: the steps until the order begins again; Once has none.
  const round = play === "Loop" ? frames : play === "PingPong" ? 2 * frames - 2 : frames;
  let all = 0;
  for (let s = 0; s < round; s++) all += long(playOrder(frames, play, s));
  let left = play === "Once" ? pictures : pictures % all;
  for (let s = 0; ; s++) {
    const f = playOrder(frames, play, s);
    if (left < long(f) || (play === "Once" && f === frames - 1)) return f;
    left -= long(f);
  }
}

/** Draws dots into a canvas. `wide`: how many times a dot is as wide as high. Empty ones are left out. */
export function paint(g: CanvasRenderingContext2D, dots: string, width: number, size: number, wide: number, tall: number, color: (ink: number) => string): void {
  for (let i = 0; i < dots.length; i++) {
    const ink = dots.charCodeAt(i) - 48;
    if (!ink) continue;
    g.fillStyle = color(ink);
    g.fillRect((i % width) * size * wide, Math.floor(i / width) * size * tall, size * wide, size * tall);
  }
}

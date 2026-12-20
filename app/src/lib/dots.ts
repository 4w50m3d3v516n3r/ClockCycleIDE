// Sprites' dots as the editor has them: a digit for each dot, row by row. Hires: 0 or 1; multicolour: 0 to 3, with
// dots twice as wide. These functions change them without the engine; each gives new dots.

export type Box = [number, number, number, number];
/** A part of a frame: its width, and its dots. */
export interface Part {
  width: number;
  dots: string;
}

const at = (dots: string, width: number, x: number, y: number) => dots.charCodeAt(y * width + x) - 48;

/** 0 and 1, or 0 and 3, 1 and 2 change places: the bits of each byte turn over, as with EOR #$FF. */
export function invert(dots: string, multi: boolean): string {
  const most = multi ? 3 : 1;
  return Array.from(dots, (d) => String(most - Number(d))).join("");
}

/** The dots of ink `a` get ink `b`, and those of `b` get `a`. */
export function swap(dots: string, a: number, b: number): string {
  return Array.from(dots, (d) => (Number(d) === a ? String(b) : Number(d) === b ? String(a) : d)).join("");
}

/** Turned by `degrees` clockwise around the middle; what comes from outside is empty. `wide`: how many times a dot is
 * as wide as high, so that a circle stays one. Each dot takes the one it comes from, so nothing gets blurred. */
export function rotate(dots: string, width: number, degrees: number, wide: number): string {
  const height = dots.length / width;
  const [cx, cy] = [(width * wide) / 2, height / 2];
  const a = (-degrees * Math.PI) / 180;
  const [c, s] = [Math.cos(a), Math.sin(a)];
  let out = "";
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      // From the middle of this dot back to where it comes from, in square dots.
      const [px, py] = [(x + 0.5) * wide - cx, y + 0.5 - cy];
      const [sx, sy] = [Math.floor((px * c - py * s + cx) / wide), Math.floor(px * s + py * c + cy)];
      out += sx >= 0 && sx < width && sy >= 0 && sy < height ? String(at(dots, width, sx, sy)) : "0";
    }
  }
  return out;
}

/** The corners in order, inside the frame. */
export function inside([x0, y0, x1, y1]: Box, width: number, height: number): Box {
  const c = (v: number, most: number) => Math.max(0, Math.min(most - 1, v));
  return [c(Math.min(x0, x1), width), c(Math.min(y0, y1), height), c(Math.max(x0, x1), width), c(Math.max(y0, y1), height)];
}

/** The dots inside a box. */
export function cut(dots: string, width: number, box: Box): Part {
  const [x0, y0, x1, y1] = inside(box, width, dots.length / width);
  let out = "";
  for (let y = y0; y <= y1; y++) out += dots.slice(y * width + x0, y * width + x1 + 1);
  return { width: x1 - x0 + 1, dots: out };
}

/** The box becomes empty. */
export function clearBox(dots: string, width: number, box: Box): string {
  const [x0, y0, x1, y1] = inside(box, width, dots.length / width);
  const all = Array.from(dots);
  for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) all[y * width + x] = "0";
  return all.join("");
}

/** A part with its top left corner at `x`, `y`. What falls outside is lost; `see`: its empty dots let those below
 * show, as a brush's do. */
export function put(dots: string, width: number, part: Part, x: number, y: number, see = false): string {
  const height = dots.length / width;
  const all = Array.from(dots);
  const ph = part.dots.length / part.width;
  for (let j = 0; j < ph; j++) {
    for (let i = 0; i < part.width; i++) {
      const [tx, ty] = [x + i, y + j];
      const d = part.dots[j * part.width + i]!;
      if (tx < 0 || ty < 0 || tx >= width || ty >= height || (see && d === "0")) continue;
      all[ty * width + tx] = d;
    }
  }
  return all.join("");
}

/** Several sprites' frames as one picture: `columns` side by side, row after row. Missing ones are empty. */
export function join(frames: (string | null)[], width: number, columns: number, rows: number): string {
  let out = "";
  for (let r = 0; r < rows; r++) {
    for (let y = 0; y < 21; y++) {
      for (let c = 0; c < columns; c++) {
        const f = frames[r * columns + c];
        out += f ? f.slice(y * width, (y + 1) * width) : "0".repeat(width);
      }
    }
  }
  return out;
}

/** And back: each sprite's frame. */
export function split(dots: string, width: number, columns: number, rows: number): string[] {
  const all = columns * width;
  return Array.from({ length: columns * rows }, (_, k) => {
    const [c, r] = [k % columns, Math.floor(k / columns)];
    let f = "";
    for (let y = 0; y < 21; y++) f += dots.slice((r * 21 + y) * all + c * width, (r * 21 + y) * all + (c + 1) * width);
    return f;
  });
}

/** The 63 bytes that the C64 has of a frame: three in a row, the left dot in the highest bits. */
export function bytes(dots: string, multi: boolean): number[] {
  const [bits, width] = multi ? [2, 12] : [1, 24];
  const out: number[] = [];
  for (let y = 0; y < 21; y++) {
    for (let b = 0; b < 3; b++) {
      let v = 0;
      for (let k = 0; k < 8 / bits; k++) v = (v << bits) | at(dots, width, b * (8 / bits) + k, y);
      out.push(v);
    }
  }
  return out;
}

/** Which of the 63 bytes a dot is in. */
export const byteOf = (x: number, y: number, multi: boolean) => y * 3 + Math.floor((x * (multi ? 2 : 1)) / 8);

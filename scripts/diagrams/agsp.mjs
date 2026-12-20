// The drawings of examples/effects/agsp, after the SDK's docs/effects/agsp.md: the black band of gap, crunch and
// VSP for three starts, the screen's 1,024 bytes, and the program's world with its camera.
import { box, C64, card, line, note, rich, text, UI } from "../diagram-kit.mjs";

/** The band's lines for `start` (fine 0): gap from 48, crunch, the VSP line at 74, the first row at 75. */
function band(start) {
  const crunch = Math.floor(start / 40), vsp = start % 40, F = 75, G = F - 1 - crunch;
  return (l) => (l < 48 ? "" : l < G ? "gap" : l < F - 1 ? "crunch" : l === F - 1 ? (vsp ? "vsp" : "none") : "row");
}

function lines(t) {
  let b = "";
  const y0 = 120, lh = 9, from = 46, to = 79, x0 = 90, cw = 120;
  const colour = { gap: UI.hover, crunch: UI.accent, vsp: UI.warning, none: "#5a5672", row: UI.good, "": "#0c0b11" };
  b += text(40, y0 - 30, t("The black band above the first row", "Das schwarze Band über der ersten Zeile"), { size: 12.5, weight: 600 });
  for (let l = from; l < to; l += 4) b += text(x0 - 8, y0 + (l - from) * lh + 8, l, { size: 10, anchor: "end", mono: true, fill: UI.quiet });
  [0, 517, 1000].forEach((start, i) => {
    const kind = band(start), x = x0 + i * (cw + 14);
    b += text(x + cw / 2, y0 - 8, `start ${start}`, { size: 11.5, anchor: "middle", mono: true, fill: UI.text });
    for (let l = from; l < to; l++) b += box(x, y0 + (l - from) * lh, cw, lh - 1, { fill: colour[kind(l)] });
    const crunch = Math.floor(start / 40), vsp = start % 40;
    b += text(x + cw / 2, y0 + (to - from) * lh + 16, t(`${crunch} crunched`, `${crunch} gestaucht`), { size: 11, anchor: "middle", fill: UI.accent });
    b += text(x + cw / 2, y0 + (to - from) * lh + 32, vsp ? `VSP ${vsp}` : t("no VSP", "kein VSP"), { size: 11, anchor: "middle", fill: vsp ? UI.warning : UI.quiet });
  });
  const ly = y0 + (to - from) * lh + 56;
  [["gap", t("gap: no row begins", "Lücke: keine Zeile beginnt")], ["crunch", t("crunch: a row further each line", "Stauchen: eine Zeile weiter pro Rasterzeile")], ["vsp", t("VSP: start % 40 characters further", "VSP: start % 40 Zeichen weiter")], ["row", t("the first row, line 75 + fine", "die erste Zeile, Zeile 75 + fine")]].forEach(([k, label], i) => {
    b += box(40, ly + i * 20, 14, 14, { fill: colour[k], rx: 2 }) + text(62, ly + i * 20 + 11, label, { size: 11.5, fill: UI.text });
  });
  // The 1,024 bytes for start 517.
  const mx = 540, my = y0, cs = 10, ch = 9, start = 517;
  b += text(mx, y0 - 30, t("Start 517: the bytes the 22 rows show", "Start 517: die Bytes, die die 22 Zeilen zeigen"), { size: 12.5, weight: 600 });
  for (let j = 0; j < 1024; j++) {
    const k = (j - start + 1024) % 1024, shown = k < 880, r = Math.floor(k / 40);
    b += box(mx + (j % 40) * cs, my + Math.floor(j / 40) * ch, cs - 1, ch - 1, { fill: shown ? (r % 2 ? UI.accent : UI.note) : UI.raised, opacity: shown ? 0.7 : 1 });
  }
  b += box(mx + (start % 40) * cs - 1, my + Math.floor(start / 40) * ch - 1, cs + 1, ch + 1, { fill: "none", stroke: "#fff", width: 2 });
  b += text(mx, my + 26 * ch + 18, t("40 to a line, as in memory; white: character 517, the first row's first", "40 pro Zeile, wie im Speicher; weiß: Zeichen 517, das erste der ersten Zeile"), { size: 11, fill: UI.quiet });
  b += text(mx, my + 26 * ch + 34, t("after 1,023 comes 0: the last rows wrap to the top; dark: the 144 out of sight", "nach 1.023 kommt 0: Die letzten Zeilen gehen oben weiter; dunkel: die 144 außer Sicht"), { size: 11, fill: UI.quiet });
  b += note(40, ly + 92, 920, t(
    "fx::agsp(start, fine) lets the screen begin at any of its 1,024 characters. Each crunched line moves the beginning by a row, 40 characters; the VSP line by\nthe rest. The gap is as long as the crunch is short, so the first row always begins at line 75 + fine. The colour RAM is read with the same counter: the\ncolours move with the characters. A step to the side is start ± 1, a step of a row start ± 40, and only the characters coming in must be written.",
    "fx::agsp(start, fine) lässt den Bildschirm bei jedem seiner 1.024 Zeichen beginnen. Jede gestauchte Rasterzeile rückt den Anfang um eine Zeile, 40 Zeichen;\ndie VSP-Zeile um den Rest. Die Lücke ist so lang, wie das Stauchen kurz ist, also beginnt die erste Zeile immer bei Zeile 75 + fine. Das Farb-RAM wird mit\ndemselben Zähler gelesen: Die Farben wandern mit den Zeichen. Ein Schritt zur Seite ist start ± 1, ein Schritt um eine Zeile start ± 40, und nur die\nhereinkommenden Zeichen müssen geschrieben werden.",
  ), { color: UI.note, size: 12 });
  return card(1000, ly + 196, t("Any given screen position", "Jede beliebige Bildschirmposition"), t("Lines 46 to 78 for three starts, with fine 0; after the SDK's asm/agsp.s and its measurements in VICE.", "Zeilen 46 bis 78 für drei Starts, mit fine 0; nach asm/agsp.s des SDK und seinen Messungen in VICE."), b);
}

const SIZE = 64;
const ROOMS = ["red", "cyan", "purple", "green", "blue", "yellow", "orange", "lightBlue"].map((c) => C64[c]);
const HILL = Array.from({ length: 512 }, (_, x) => Math.floor((x * (512 - x) * 15) / 4096) & 255);
const wave = (a) => (a & 512 ? -HILL[a & 511] : HILL[a & 511]);
const camera = (t) => [(256 + wave(t)) & 511, (256 + wave((2 * t + 256) & 0xffff)) & 511];

/** The world, the camera's way through it, and what is written where. */
function world(t) {
  let b = "", css = "";
  const s = 7, x0 = 40, y0 = 104, W = SIZE * s;
  b += text(x0, y0 - 12, t("The world: 64 × 64 characters, four screens", "Die Welt: 64 × 64 Zeichen, vier Bildschirme"), { size: 12.5, weight: 600 });
  b += box(x0, y0, W, W, { fill: C64.black });
  for (let y = 0; y < SIZE; y++)
    for (let x = 0; x < SIZE; x++) {
      const room = ROOMS[(Math.floor(x / 16) + Math.floor(y / 8) * 3) % 8], px = x0 + x * s, py = y0 + y * s;
      if (x % 16 === 0 || y % 8 === 0) b += box(px, py, s + 0.3, s + 0.3, { fill: room });
      else if (x % 4 === 2 && y % 4 === 2) b += `<circle cx="${px + s / 2}" cy="${py + s / 2}" r="${s / 2 - 0.5}" fill="#fff"/>`;
      else if ((x + y) % 4 === 0) b += box(px + s / 2 - 1, py + s / 2 - 1, 2, 2, { fill: room });
    }
  // The camera's way: its top left corner, in pixels of the 512 × 512 world.
  let d = "";
  for (let k = 0; k <= 256; k++) {
    const [cx, cy] = camera(4 * k);
    d += `${k ? "L" : "M"}${(x0 + (cx / 8) * s).toFixed(1)},${(y0 + (cy / 8) * s).toFixed(1)}`;
  }
  b += `<path d="${d}" fill="none" stroke="${UI.warning}" stroke-width="1.5" stroke-dasharray="3 3"/>\n`;
  // The screen: 38 columns of 40, 22 rows; four copies, for where it wraps round the world.
  const [c0x, c0y] = camera(0);
  b += `<clipPath id="worldclip"><rect x="${x0}" y="${y0}" width="${W}" height="${W}"/></clipPath><g clip-path="url(#worldclip)"><g class="camera">`;
  for (const [ox, oy] of [[0, 0], [-W, 0], [0, -W], [-W, -W]])
    b += box(x0 + (c0x / 8) * s + ox, y0 + (c0y / 8) * s + oy, 40 * s, 22 * s, { fill: "#ffffff14", stroke: "#fff", width: 2 });
  b += `</g></g>\n`;
  const stops = [];
  for (let k = 0; k <= 128; k++) {
    const [cx, cy] = camera(8 * k);
    stops.push(`${(k * 100) / 128}%{transform:translate(${(((cx - c0x) / 8) * s).toFixed(1)}px,${(((cy - c0y) / 8) * s).toFixed(1)}px)}`);
  }
  css += `.camera{animation:camera 20.48s linear infinite}@keyframes camera{${stops.join("")}}`;
  b += rich(x0, y0 + W + 20, [[t("Picture t: the corner at ", "Bild t: die Ecke bei "), UI.quiet], ["(256 + wave(t), 256 + wave(2t + 256))", UI.note]], { size: 12 });
  b += text(x0, y0 + W + 38, t("there and back along a bow: 1,024 pictures, at most 4 pixels a picture", "auf einem Bogen hin und zurück: 1.024 Bilder, höchstens 4 Pixel pro Bild"), { size: 11.5, fill: UI.quiet });
  // What is written where.
  const tx = x0 + W + 36, ty = y0;
  b += text(tx, ty - 12, t("A step, and the characters that come in", "Ein Schritt, und die Zeichen, die hereinkommen"), { size: 12.5, weight: 600 });
  const rows = [
    [t("up", "hoch"), "start − 40", t("row 0", "Zeile 0"), t("below the 22 rows, out of sight", "unter den 22 Zeilen, außer Sicht"), t("before", "vorher")],
    [t("down", "runter"), "start + 40", t("row 21", "Zeile 21"), t("below the 22 rows, out of sight", "unter den 22 Zeilen, außer Sicht"), t("before", "vorher")],
    [t("left", "links"), "start − 1", t("column 0", "Spalte 0"), t("column 39: 38 columns hide it", "Spalte 39: 38 Spalten verdecken sie"), t("before", "vorher")],
    [t("right", "rechts"), "start + 1", t("column 39", "Spalte 39"), t("column 0: 1 to 8 pixels still show", "Spalte 0: 1 bis 8 Pixel noch sichtbar"), t("after", "nachher")],
  ];
  const heads = [t("the screen moves", "der Bildschirm rückt"), t("new", "neu"), t("now it is", "jetzt ist es"), t("written", "geschrieben")];
  const cols = [0, 150, 236, 444];
  heads.forEach((h, i) => (b += text(tx + cols[i], ty + 8, h, { size: 11, fill: UI.quiet })));
  rows.forEach(([dir, start, what, where, when], i) => {
    const y = ty + 22 + i * 42;
    b += box(tx, y, 500, 36, { fill: UI.raised, rx: 4 });
    b += text(tx + 10, y + 15, dir, { size: 12, weight: 600 }) + text(tx + 10, y + 30, start, { size: 11, mono: true, fill: UI.note });
    b += text(tx + cols[1], y + 22, what, { size: 12 });
    b += text(tx + cols[2], y + 22, where, { size: 11.5, fill: UI.quiet });
    b += text(tx + cols[3], y + 22, when, { size: 12, weight: 600, fill: i === 3 ? UI.warning : UI.good });
  });
  b += note(tx, ty + 200, 500, t(
    "The screen holds 1,024 characters; 22 rows show 880 of them. So\nthe program writes each new character where this picture doesn't\nshow it, while the picture runs. At line 250 the start, the fine\nscrolling down and the one sideways change together; only a new\nright column waits until after the change. 22 characters for a\nstep to the side, 40 for a row, and their colours: a scroller\nthat copies writes 1,000 and 1,000.",
    "Der Bildschirm hat 1.024 Zeichen; 22 Zeilen zeigen 880 davon.\nAlso schreibt das Programm jedes neue Zeichen dorthin, wo dieses\nBild es nicht zeigt, während das Bild läuft. Bei Zeile 250 ändern\nsich der Start, das feine Scrollen nach unten und das zur Seite\nzusammen; nur eine neue rechte Spalte wartet bis nach dem\nWechsel. 22 Zeichen für einen Schritt zur Seite, 40 für eine\nZeile, und ihre Farben: Ein Scroller, der kopiert, schreibt\n1.000 und 1.000.",
  ), { color: UI.note, size: 12 });
  return card(1060, y0 + W + 60, t("A world four screens large", "Eine Welt, vier Bildschirme groß"), t("The program's world (balls and dots drawn, not the C64's characters), the screen moving over it, and the edges.", "Die Welt des Programms (Bälle und Punkte gezeichnet, nicht die Zeichen des C64), der Bildschirm, der darüber wandert, und die Ränder."), b, css);
}

export default { lines, world };

// The drawings of examples/effects/dycp. The letters are drawn in a font of the PC: the C64's own
// characters, which the program copies from the ROM, are not ours to show.
import { arrow, box, C64, card, hex, line, note, rich, sine, text, UI } from "../diagram-kit.mjs";

const RAINBOW = ["red", "orange", "yellow", "lightGreen", "cyan", "lightBlue", "purple", "lightRed"].map((c) => C64[c]);
const MESSAGE = "    HELLO FROM RUST! THIS IS A DYCP, A DIFFERENT Y CHARACTER POSITION SCROLLER: EVERY LETTER HAS ITS OWN HEIGHT, AND NOT A BYTE OF THE SCREEN MOVES...        ";
const WAVE = sine(20, 20);
// A letter of our own, 8 x 8 dots, for the drawing of a strip: an R.
const R = [".#####..", ".##..##.", ".##..##.", ".#####..", ".##.##..", ".##..##.", ".##..##.", "........"];

/** One column of the band: its 6 codes on the screen, its strip of 48 bytes, and a letter at height 13. */
function strips(t) {
  let b = "";
  const y0 = 104, h = 13;
  // The screen: rows 8 to 13, columns 0 to 4, with their codes.
  const sx = 40, cw = 46, ch = 26;
  b += text(sx, y0 - 14, t("the screen, rows 8 to 13: the codes", "der Bildschirm, Zeilen 8 bis 13: die Codes"), { size: 12, fill: UI.quiet });
  for (let c = 0; c < 5; c++)
    for (let r = 0; r < 6; r++) {
      const hot = c === 2;
      b += box(sx + c * cw, y0 + r * ch, cw - 2, ch - 2, { fill: hot ? UI.hover : UI.raised, stroke: hot ? UI.warning : UI.line, rx: 2 });
      b += text(sx + c * cw + cw / 2 - 1, y0 + r * ch + 17, 6 * c + r, { size: 12, anchor: "middle", mono: true, fill: hot ? UI.warning : UI.text });
    }
  for (let c = 0; c < 5; c++) b += text(sx + c * cw + cw / 2, y0 + 6 * ch + 16, c, { size: 10.5, anchor: "middle", mono: true, fill: UI.quiet });
  b += text(sx + 5 * cw / 2, y0 + 6 * ch + 34, t("column", "Spalte"), { size: 11, anchor: "middle", fill: UI.quiet });
  b += text(sx, y0 + 6 * ch + 60, t("column c: codes 6c to 6c + 5", "Spalte c: Codes 6c bis 6c + 5"), { size: 12, fill: UI.note });
  // The strip in the character set: 48 bytes of column 2, the letter at bytes 13 to 20.
  const mx = 340, bw = 11, bh = 7.2, set = 0xa000 + 8 * 12;
  b += text(mx, y0 - 14, t("the character set: column 2's strip", "der Zeichensatz: der Streifen von Spalte 2"), { size: 12, fill: UI.quiet });
  for (let i = 0; i < 48; i++) {
    const y = y0 + i * bh, k = i - h;
    for (let d = 0; d < 8; d++) b += box(mx + d * bw, y, bw - 1, bh - 1, { fill: k >= 0 && k < 8 && R[k][d] === "#" ? C64.white : UI.raised });
    if (i % 8 === 0) {
      b += line(mx - 4, y, mx + 8 * bw + 4, y, { stroke: UI.line });
      b += text(mx - 10, y + 11, `${t("code", "Code")} ${12 + i / 8}`, { size: 11, anchor: "end", mono: true, fill: UI.quiet });
      b += text(mx + 8 * bw + 10, y + 11, hex(set + i), { size: 11, mono: true, fill: UI.quiet });
    }
  }
  b += line(mx + 8 * bw + 2, y0 + h * bh, mx + 8 * bw + 70, y0 + h * bh, { stroke: UI.warning });
  b += text(mx + 8 * bw + 76, y0 + h * bh + 4, t(`byte ${h}: the letter's 8 bytes from here`, `Byte ${h}: die 8 Bytes des Buchstabens ab hier`), { size: 11.5, fill: UI.warning });
  b += text(mx, y0 + 48 * bh + 18, t("48 bytes, one after the other: code 12 to 17", "48 Bytes hintereinander: Code 12 bis 17"), { size: 11.5, fill: UI.quiet });
  // What the VIC shows: column 2, 6 characters one below the other.
  const vx = 790, s = 4;
  b += text(vx, y0 - 14, t("what the VIC shows", "was der VIC zeigt"), { size: 12, fill: UI.quiet });
  b += box(vx, y0, 8 * s, 48 * s, { fill: C64.black, stroke: UI.line });
  for (let k = 0; k < 8; k++) for (let d = 0; d < 8; d++) if (R[k][d] === "#") b += box(vx + d * s, y0 + (h + k) * s, s, s, { fill: RAINBOW[0] });
  for (let r = 1; r < 6; r++) b += line(vx - 3, y0 + r * 8 * s, vx + 8 * s + 3, y0 + r * 8 * s, { stroke: UI.line, dash: "2 2" });
  b += arrow(vx + 8 * s + 40, y0 + h * s, vx + 8 * s + 6, y0 + h * s, { stroke: UI.warning });
  b += text(vx + 8 * s + 46, y0 + h * s + 4, t(`${h} lines down`, `${h} Zeilen tiefer`), { size: 11.5, fill: UI.warning });
  b += text(vx + 8 * s + 46, y0 + h * s + 22, t("across codes 13 and 14", "über Code 13 und 14"), { size: 11.5, fill: UI.quiet });
  const ny = y0 + 48 * bh + 40;
  b += note(40, ny, 900, t(
    "In the band every place has a character of its own, and a column's 6 characters follow each other in the character set: one strip of 48 bytes. A letter copied\nto byte y of the strip stands y lines down, 0 to 40, across two characters if it must. fx::Dycp::draw does that for 40 columns: it clears what the letter's\nold place leaves, and copies its 8 bytes from the font. The rest of the screen shows code 255, an empty character the band never uses (it has 0 to 239).",
    "Im Band hat jeder Platz ein eigenes Zeichen, und die 6 Zeichen einer Spalte folgen im Zeichensatz aufeinander: ein Streifen von 48 Bytes. Ein Buchstabe, der\nnach Byte y des Streifens kopiert wird, steht y Zeilen tiefer, 0 bis 40, über zwei Zeichen, wenn es sein muss. fx::Dycp::draw tut das für 40 Spalten: Es löscht,\nwas der alte Platz des Buchstabens übrig lässt, und kopiert seine 8 Bytes aus dem Font. Der Rest des Bildschirms zeigt Code 255, ein leeres Zeichen, das das Band\nnie benutzt (es hat 0 bis 239).",
  ), { color: UI.note, size: 12 });
  return card(1000, ny + 100, t("A letter at any height", "Ein Buchstabe in jeder Höhe"), t("Column 2 of the band: its codes on the screen, its bytes in the character set at $A000, and what the VIC makes of them.", "Spalte 2 des Bands: ihre Codes auf dem Bildschirm, ihre Bytes im Zeichensatz bei $A000, und was der VIC daraus macht."), b);
}

/** One picture of the band, and the program's schedule over two pictures. */
function wave(t) {
  let b = "";
  const fine = 3, phase = 60, first = 4;
  const heights = Array.from({ length: 40 }, (_, k) => WAVE[(phase - fine + k * 8) & 255]);
  // The band: 38 columns are seen, rows 8 to 13, moved by 7 - fine dots.
  const x0 = 60, y0 = 110, s = 2.1, scroll = 7 - fine;
  b += box(x0, y0, 304 * s, 48 * s, { fill: C64.black });
  b += `<svg x="${x0}" y="${y0}" width="${304 * s}" height="${48 * s}" viewBox="${4} 0 304 48">`;
  for (let k = 0; k < 40; k++) {
    const ch = MESSAGE[first + k];
    b += text(k * 8 + scroll + 4, heights[k] + 7, ch, { size: 9.5, anchor: "middle", mono: true, weight: 700, fill: RAINBOW[Math.floor(k / 5)] });
  }
  b += "</svg>";
  b += box(x0, y0, 304 * s, 48 * s, { fill: "none", stroke: UI.line });
  for (const r of [0, 8, 16, 24, 32, 40]) b += text(x0 - 8, y0 + r * s + 4, r, { size: 10.5, anchor: "end", mono: true, fill: UI.quiet });
  b += text(x0 - 30, y0 + 24 * s, t("line in the band", "Zeile im Band"), { size: 11, anchor: "middle", fill: UI.quiet, rotate: -90 });
  b += rich(x0, y0 + 48 * s + 22, [["heights[k] = WAVE[phase - fine + 8k]", UI.note], [t(": one step of the wave per dot, 8 per column, a whole wave over 32 columns.", ": ein Schritt der Welle pro Punkt, 8 pro Spalte, eine ganze Welle über 32 Spalten."), UI.text]], { size: 12 });
  b += rich(x0, y0 + 48 * s + 42, [[t("The colours belong to the screen: 5 columns each, from the colour RAM. The letters run through them.", "Die Farben gehören zum Bildschirm: je 5 Spalten, aus dem Farb-RAM. Die Buchstaben laufen hindurch."), UI.quiet]], { size: 12 });
  // Two pictures of the beam.
  const ty = y0 + 48 * s + 100, w = 880, lx = (l) => 40 + (l / 624) * w;
  b += text(40, ty - 16, t("Two pictures, line by line", "Zwei Bilder, Zeile für Zeile"), { size: 13, weight: 600 });
  const seg = (from, to, y, color, label, ink = "#000") => box(lx(from), y, lx(to) - lx(from), 24, { fill: color, rx: 2 }) + (label ? text((lx(from) + lx(to)) / 2, y + 16, label, { size: 11, anchor: "middle", fill: ink, weight: 600 }) : "");
  b += box(lx(0), ty, w, 24, { fill: UI.raised, rx: 2 });
  b += seg(115, 163, ty, C64.lightBlue, t("band", "Band"), "#fff") + seg(115 + 312, 163 + 312, ty, C64.lightBlue, t("band", "Band"), "#fff");
  b += box(lx(0), ty + 30, w, 24, { fill: UI.raised, rx: 2 });
  b += seg(163, 312 + 54, ty + 30, UI.accent, t("draw: 9,500 to 11,500 cycles", "zeichnen: 9.500 bis 11.500 Zyklen"));
  b += seg(312 + 54, 312 + 72, ty + 30, UI.warning, "");
  b += seg(312 + 72, 312 + 163, ty + 30, UI.line, t("wait_line(163)", "wait_line(163)"), UI.quiet);
  b += seg(0, 54, ty + 30, UI.accent, "") + seg(54, 72, ty + 30, UI.warning, "") + seg(72, 163, ty + 30, UI.line, "wait_line(163)", UI.quiet);
  b += seg(312 + 163, 624, ty + 30, UI.accent, "");
  b += text(lx(312 + 63), ty + 74, t("sample: the next letters and heights", "sample: die nächsten Buchstaben und Höhen"), { size: 11.5, anchor: "middle", fill: UI.warning });
  b += line(lx(312 + 63), ty + 56, lx(312 + 63), ty + 62, { stroke: UI.warning });
  b += text(lx(0) - 6, ty + 16, t("VIC", "VIC"), { size: 11, anchor: "end", fill: UI.quiet });
  b += text(lx(0) - 6, ty + 46, "6502", { size: 11, anchor: "end", fill: UI.quiet });
  for (const [l, label] of [[0, "0"], [54, "54"], [115, "115"], [163, "163"], [312, "0"], [312 + 54, "54"], [312 + 115, "115"], [312 + 163, "163"]]) b += text(lx(l), ty + 96, label, { size: 10.5, anchor: "middle", mono: true, fill: UI.quiet });
  b += note(40, ty + 112, w, t(
    "The character set must not change while the beam shows the band: half a letter would be old, half new. So the program waits for line 163, below the band, and\ndraws: it is done by line 54 of the next picture, long before the band comes at 115. Then it sets the fine scrolling, takes the next letters and heights, and waits again.",
    "Der Zeichensatz darf sich nicht ändern, während der Strahl das Band zeigt: Ein halber Buchstabe wäre alt, ein halber neu. Also wartet das Programm auf Zeile 163,\nunter dem Band, und zeichnet: Es ist bis Zeile 54 des nächsten Bildes fertig, lange bevor das Band bei 115 kommt. Dann setzt es das feine Scrollen, nimmt die\nnächsten Buchstaben und Höhen und wartet wieder.",
  ), { color: UI.note, size: 12 });
  return card(960, ty + 196, t("The band in one picture", "Das Band in einem Bild"), t("The 38 columns that are seen, each letter at the height the wave gives its column; and when the program draws.", "Die 38 Spalten, die man sieht, jeder Buchstabe in der Höhe, die die Welle seiner Spalte gibt; und wann das Programm zeichnet."), b);
}

export default { strips, wave };

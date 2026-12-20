// The drawings of examples/effects/plasma: one picture of the plasma as the program computes it (the routine's
// carry from cell to cell too), the waves it is made of, and the routine racing the beam. Times are the SDK's
// measurements (docs/effects/plasma.md).
import { box, C64, card, code, line, note, rich, sine, text, tick, UI } from "../diagram-kit.mjs";

const WAVE = sine(64, 63);
const BEND = sine(8, 8);
const BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
const COLOURS = [C64.black, C64.red, C64.orange, C64.yellow];
const sample = (table, angle, step, n) => Array.from({ length: n }, (_, k) => table[(angle + step * k) & 255]);

/** Picture n (from 1): the tables the loop sampled after picture n - 1, and the cycle d = n. */
function tables(n) {
  const m = n - 1;
  return { xs: sample(WAVE, 2 * m, 5, 56), ys: sample(WAVE, (256 - ((3 * m) & 255)) & 255, 7, 25), shifts: sample(BEND, m, 9, 25), cycle: n & 255 };
}

/** The values of the 1,000 cells, as the routine adds them: no CLC between the cells of a row. */
function values({ xs, ys, shifts, cycle }) {
  return ys.map((y, r) => {
    const yv = (y + cycle) & 255;
    let carry = 0;
    return Array.from({ length: 40 }, (_, c) => {
      const sum = xs[c + shifts[r]] + yv + carry;
      carry = sum > 255 ? 1 : 0;
      return sum & 255;
    });
  });
}

/** The shade of character v: 0 to 48. */
const level = (v) => Math.floor(((v < 128 ? v : 255 - v) * 49) / 128);

/** The 49 shades as patterns: 4 multicolour dots of two widths by 4 lines, then again. */
function patterns(d) {
  let p = "";
  for (let l = 0; l < 49; l++) {
    const colour = l >> 4, step = l & 15;
    let rects = "";
    for (let row = 0; row < 4; row++)
      for (let x = 0; x < 4; x++) rects += `<rect x="${x * 2 * d}" y="${row * d}" width="${2 * d}" height="${d}" fill="${COLOURS[BAYER[row][x] < step ? colour + 1 : colour]}"/>`;
    p += `<pattern id="shade${l}" width="${8 * d}" height="${4 * d}" patternUnits="userSpaceOnUse">${rects}</pattern>`;
  }
  return `<defs>${p}</defs>\n`;
}

/** The screen of one picture, the waves around it, and one cell worked out. */
function sum(t) {
  const n = 41, tb = tables(n), v = values(tb);
  const d = 1.5, cw = 8 * d, x0 = 190, y0 = 170;
  let b = patterns(d);
  // xs above the screen: 56 values, 40 columns and 16 more for the shifts.
  const bar = 50 / 127;
  b += text(40, y0 - 70, t("xs: along the line", "xs: entlang der Zeile"), { size: 12.5, weight: 600 });
  b += text(40, y0 - 54, t("56 values, 5 steps apart", "56 Werte, 5 Schritte auseinander"), { size: 11, fill: UI.quiet });
  tb.xs.forEach((x, k) => (b += box(x0 + k * cw + 1, y0 - 8 - x * bar, cw - 2, x * bar, { fill: k < 40 ? UI.accent : UI.line })));
  // ys and the shifts to the left.
  b += text(40, y0 + 4, t("ys", "ys"), { size: 12.5, weight: 600 }) + text(146, y0 + 4, t("shift", "Versatz"), { size: 11, fill: UI.quiet, anchor: "middle" });
  tb.ys.forEach((y, r) => {
    b += box(130 - y * (60 / 127), y0 + 12 + r * cw + 1, y * (60 / 127), cw - 2, { fill: UI.note });
    b += text(156, y0 + 12 + r * cw + cw - 2, tb.shifts[r], { size: 9.5, mono: true, fill: UI.quiet, anchor: "middle" });
  });
  // The screen.
  const sy = y0 + 12;
  v.forEach((row, r) => row.forEach((val, c) => (b += `<rect x="${x0 + c * cw}" y="${sy + r * cw}" width="${cw}" height="${cw}" fill="url(#shade${level(val)})"/>`)));
  b += "\n";
  // One cell: row 10, column 20.
  const R = 10, C = 20, s = tb.shifts[R], xv = tb.xs[C + s], yv = (tb.ys[R] + tb.cycle) & 255;
  let carry = 0;
  for (let c = 0; c < C; c++) carry = tb.xs[c + s] + yv + carry > 255 ? 1 : 0;
  const val = v[R][C], up = val < 128 ? val : 255 - val, lv = level(val);
  b += box(x0 + C * cw - 1, sy + R * cw - 1, cw + 2, cw + 2, { fill: "none", stroke: "#fff", width: 2 });
  b += box(x0 + (C + s) * cw, y0 - 8 - xv * bar, cw, xv * bar, { fill: "none", stroke: "#fff", width: 1.5 });
  b += box(130 - tb.ys[R] * (60 / 127) - 1, sy + R * cw, tb.ys[R] * (60 / 127) + 1, cw, { fill: "none", stroke: "#fff", width: 1.5 });
  const ex = x0 + 40 * cw + 34, ey = sy + 10;
  b += text(ex, ey, t(`Row ${R}, column ${C}, picture ${n}`, `Zeile ${R}, Spalte ${C}, Bild ${n}`), { size: 12.5, weight: 600 });
  const rows = [
    [`shifts[${R}]`, `${s}`],
    [`xs[${C} + ${s}]`, `${xv}`],
    [`ys[${R}]`, `${tb.ys[R]}`],
    ["cycle", `${tb.cycle}`],
    [t("carry from the left", "Übertrag von links"), `${carry}`],
    [t("sum, mod 256", "Summe, mod 256"), `${val}`],
    [t("shade", "Schattierung"), `${up} × 49 / 128 = ${lv}`],
  ];
  rows.forEach(([k, w], i) => {
    b += text(ex, ey + 26 + i * 21, k, { size: 12, mono: true, fill: UI.quiet });
    b += text(ex + 250, ey + 26 + i * 21, w, { size: 12, mono: true, anchor: "end", fill: i === 5 ? UI.warning : UI.text });
  });
  // The shades, 0 to 48.
  const ly = ey + 190;
  b += text(ex, ly, t("The 49 shades", "Die 49 Schattierungen"), { size: 12.5, weight: 600 });
  for (let l = 0; l < 49; l++) b += `<rect x="${ex + (l % 13) * 19}" y="${ly + 10 + Math.floor(l / 13) * 19}" width="17" height="17" fill="url(#shade${l})"${l === lv ? ' stroke="#fff" stroke-width="2"' : ""}/>`;
  b += rich(ex, ly + 100, [[t("black, ", "Schwarz, "), UI.quiet], ["$D022", UI.text], [", ", UI.quiet], ["$D023", UI.text], [t(", colour RAM", ", Farb-RAM"), UI.quiet]], { size: 11.5 });
  b += rich(ex, ly + 117, [[t("black, red, orange, yellow", "Schwarz, Rot, Orange, Gelb"), UI.quiet]], { size: 11.5 });
  const ny = sy + 25 * cw + 20;
  b += rich(40, ny, [[t("Each cell: ", "Jede Zelle: "), UI.quiet], ["v = xs[column + shifts[row]] + ys[row] + cycle", UI.note], [t("; v is the cell's character", "; v ist das Zeichen der Zelle"), UI.quiet]], { size: 12.5 });
  b += note(40, ny + 16, 940, t(
    "The character set holds a shade for each v: up to 127 lighter, then darker again, so the waves can wrap at 256 without a seam. 49 shades of black, red,\norange and yellow, the four colours of multicolour mode; between two colours a 4 × 4 dither shows some dots of the next. The shifts let the rows read xs\nfrom other places: the clouds bend. Each picture samples the waves a little further on, and the clouds flow.",
    "Der Zeichensatz hat eine Schattierung für jedes v: bis 127 heller, dann wieder dunkler, so können die Wellen bei 256 ohne Naht herumgehen. 49 Schattierungen\naus Schwarz, Rot, Orange und Gelb, den vier Farben des Multicolor-Modus; zwischen zwei Farben zeigt ein 4 × 4-Dither einige Punkte der nächsten. Die Versätze\nlassen die Zeilen xs von anderen Stellen lesen: Die Wolken biegen sich. Jedes Bild tastet die Wellen ein Stück weiter ab, und die Wolken fließen.",
  ), { color: UI.note, size: 12 });
  return card(1000, ny + 92, t("A sum of waves", "Eine Summe von Wellen"), t(`Picture ${n} of the program: its 1,000 cells, the waves they are made of, and one cell worked out.`, `Bild ${n} des Programms: seine 1.000 Zellen, die Wellen, aus denen sie bestehen, und eine Zelle ausgerechnet.`), b);
}

/** The routine without loops, and how it stays ahead of the beam. */
function race(t) {
  let b = "";
  const y0 = 92;
  b += text(40, y0, t("The code Plasma::new writes", "Der Code, den Plasma::new schreibt"), { size: 13, weight: 600 });
  b += code(40, y0 + 12, [
    t("; each row: 18 cycles", "; jede Zeile: 18 Zyklen"),
    t("ldy S+r       ; 4  the row's shift", "ldy S+r       ; 4  der Versatz der Zeile"),
    "lda Y+r       ; 4",
    "clc           ; 2",
    "adc cycle     ; 3",
    "sta yv        ; 3",
    "clc           ; 2",
    t("; each cell: 11 cycles, 8 bytes", "; jede Zelle: 11 Zyklen, 8 Bytes"),
    t("lda X+c,y     ; 4  xs[c + shift]", "lda X+c,y     ; 4  xs[c + Versatz]"),
    "adc yv        ; 3",
    t("sta screen+c  ; 4  the cell", "sta screen+c  ; 4  die Zelle"),
  ].join("\n"), { size: 12, asm: true });
  b += note(40, y0 + 236, 400, t(
    "A loop would spend 7 cycles of each cell on counting.\nHere every address is in the instructions: 40 cells\nof code for each of the 25 rows, with the tables 8,877\nbytes, under the BASIC ROM. No CLC in a cell: a carry goes\ninto the next cell, one more, and nobody sees it.",
    "Eine Schleife bräuchte 7 Zyklen jeder Zelle zum Zählen.\nHier steht jede Adresse in den Befehlen: 40 Zellen\nCode für jede der 25 Zeilen, mit den Tabellen 8.877\nBytes, unter dem BASIC-ROM. Kein CLC in einer Zelle: Ein\nÜbertrag geht in die nächste Zelle, eins mehr, und\nniemand sieht es.",
  ), { color: UI.note, size: 12 });
  // The race: rows over the time from line 251.
  const gx = 520, gy = y0 + 24, gw = 440, gh = 300, P = 19656;
  const px = (cycles) => gx + (cycles / P) * gw;
  const py = (row) => gy + (row / 25) * gh;
  b += text(gx, y0, t("Who comes first?", "Wer kommt zuerst?"), { size: 13, weight: 600 });
  b += box(gx, gy, gw, gh, { fill: UI.raised, rx: 3 });
  for (let r = 0; r <= 25; r += 5) b += tick(gx, py(r), r) + line(gx, py(r), gx + gw, py(r), { stroke: "#ffffff10" });
  b += text(gx - 34, gy - 8, t("row", "Zeile"), { size: 11, fill: UI.quiet });
  for (const [l, label] of [[251, "251"], [312, "0"], [51, "51"], [151, "151"], [251 + 312, "251"]]) {
    const c = ((l >= 251 ? l : l + 312) - 251) * 63;
    b += line(px(c), gy + gh, px(c), gy + gh + 5, { stroke: UI.quiet }) + text(px(c), gy + gh + 18, label, { size: 10.5, anchor: "middle", mono: true, fill: UI.quiet });
  }
  b += text(gx + gw / 2, gy + gh + 36, t("the beam's line, from line 251 to the next 251", "die Zeile des Strahls, von Zeile 251 bis zur nächsten 251"), { size: 11, anchor: "middle", fill: UI.quiet });
  // The VIC shows row r in lines 51 + 8r to 58 + 8r of the next picture.
  b += `<polygon points="${px((51 + 312 - 251) * 63)},${py(0)} ${px((59 + 312 - 251) * 63)},${py(0)} ${px((251 + 312 - 251) * 63)},${py(25)} ${px((243 + 312 - 251) * 63)},${py(25)}" fill="${UI.good}" opacity="0.35"/>`;
  b += text(px((51 + 312 - 251) * 63) + 70, py(5), t("the VIC shows the row", "der VIC zeigt die Zeile"), { size: 11.5, fill: UI.good, rotate: 0 });
  // The routine: 11,915 cycles for 25 rows; then the waves, to 15,195 at most.
  const draw = 11915, all = 15195;
  b += line(px(0), py(0), px(draw), py(25), { stroke: UI.warning, width: 2.5 });
  b += text(px(draw / 2) + 8, py(12.5) - 4, t("the routine writes it", "die Routine schreibt sie"), { size: 11.5, fill: UI.warning });
  b += box(px(draw), py(25) - 10, px(all) - px(draw), 8, { fill: UI.accent, rx: 2 });
  b += text(px(draw), py(25) - 16, t("waves: fx::sample", "Wellen: fx::sample"), { size: 11, fill: UI.accent });
  b += note(gx, gy + gh + 52, gw, t(
    "The routine starts at line 251, below the screen. A row takes\nabout 476 cycles; the VIC shows the next picture's row 0 only\n7,000 cycles later. So each row is written after the VIC has shown\nit and before it shows it again: no picture shows half of two.",
    "Die Routine beginnt bei Zeile 251, unter dem Bildschirm. Eine Zeile\nbraucht etwa 476 Zyklen; der VIC zeigt Zeile 0 des nächsten Bildes\nerst 7.000 Zyklen später. Also wird jede Zeile geschrieben, nachdem\nder VIC sie gezeigt hat und bevor er sie wieder zeigt: Kein Bild zeigt\ndie Hälfte von zweien.",
  ), { color: UI.note, size: 12 });
  return card(1000, gy + gh + 160, t("No loop, and no tearing", "Keine Schleife und kein Reißen"), t("The routine the SDK writes for the 1,000 cells; one PAL picture from line 251 on, with the SDK's measured times.", "Die Routine, die das SDK für die 1.000 Zellen schreibt; ein PAL-Bild ab Zeile 251, mit den gemessenen Zeiten des SDK."), b);
}

export default { sum, race };

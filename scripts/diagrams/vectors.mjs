// The drawings of examples/effects/vectors: the canvas of characters and a line's dots in it, as the SDK's
// fx::Lines draws them (docs/effects/lines.md); the cube from its turn to the edges that show. The turn here is
// exact arithmetic; the SDK's tables put a corner within 2 dots of it.
import { box, C64, card, code, line, note, rich, text, UI } from "../diagram-kit.mjs";

const SIZE = 14;
const CUBE = [[-26, -26, -26], [26, -26, -26], [-26, 26, -26], [26, 26, -26], [-26, -26, 26], [26, -26, 26], [-26, 26, 26], [26, 26, 26]];
const EDGES = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
const FACES = [[0, 2, 6], [1, 5, 7], [0, 4, 5], [2, 3, 7], [0, 1, 3], [4, 6, 7]];
const SIDES = [[2, 4], [3, 4], [2, 5], [3, 5], [0, 4], [1, 4], [0, 5], [1, 5], [0, 2], [1, 2], [0, 3], [1, 3]];
const SHINE = ["blue", "blue", "lightBlue", "lightBlue", "cyan", "cyan", "white", "white", "cyan", "cyan", "lightBlue", "lightBlue", "blue", "blue"].map((c) => C64[c]);

/** Bresenham as fx::Lines does it: left to right (flat) or top to bottom (steep), the error from half. */
function dots([x1, y1], [x2, y2]) {
  if (Math.abs(x2 - x1) >= Math.abs(y2 - y1)) {
    if (x2 < x1) [x1, y1, x2, y2] = [x2, y2, x1, y1];
    const dx = x2 - x1, dy = Math.abs(y2 - y1), sy = y2 >= y1 ? 1 : -1;
    let e = dx >> 1, y = y1;
    const out = [];
    for (let x = x1; x <= x2; x++) {
      out.push([x, y]);
      e -= dy;
      if (e < 0) { e += dx; y += sy; }
    }
    return out;
  }
  if (y2 < y1) [x1, y1, x2, y2] = [x2, y2, x1, y1];
  const dy = y2 - y1, dx = Math.abs(x2 - x1), sx = x2 >= x1 ? 1 : -1;
  let e = dy >> 1, x = x1;
  const out = [];
  for (let y = y1; y <= y2; y++) {
    out.push([x, y]);
    e -= dx;
    if (e < 0) { e += dy; x += sx; }
  }
  return out;
}

/** The codes down the columns, one column's bytes, and a line's dots with the runs each byte gets. */
function canvas(t) {
  let b = "";
  const gx = 40, gy = 112, cs = 21;
  b += text(gx, gy - 14, t("The canvas: 14 × 14 characters", "Die Leinwand: 14 × 14 Zeichen"), { size: 12.5, weight: 600 });
  for (let c = 0; c < SIZE; c++)
    for (let r = 0; r < SIZE; r++) {
      const hot = c === 2;
      b += box(gx + c * cs, gy + r * cs, cs - 1, cs - 1, { fill: hot ? UI.accent : UI.raised, opacity: hot ? 0.85 : 1 });
      b += text(gx + c * cs + (cs - 1) / 2, gy + r * cs + 14, c * SIZE + r, { size: 8.5, anchor: "middle", mono: true, fill: hot ? "#000" : UI.quiet });
    }
  b += text(gx, gy + SIZE * cs + 18, t("code = column × 14 + row: down the columns", "Code = Spalte × 14 + Zeile: die Spalten hinunter"), { size: 11.5, fill: UI.quiet });
  b += rich(gx, gy + SIZE * cs + 40, [[t("Column 2: codes 28 to 41, bytes ", "Spalte 2: Codes 28 bis 41, Bytes "), UI.text], ["$88E0", UI.accent], [t(" to ", " bis "), UI.text], ["$894F", UI.accent]], { size: 12 });
  b += text(gx, gy + SIZE * cs + 58, t("112 bytes one after the other: a dot lower is the next byte", "112 Bytes hintereinander: ein Punkt tiefer ist das nächste Byte"), { size: 11.5, fill: UI.quiet });
  // A line's dots: (2, 3) to (25, 12), four columns of characters.
  const zx = 390, zy = gy, d = 14, from = [2, 3], to = [25, 12];
  b += text(zx, zy - 14, t("A line from (2, 3) to (25, 12), dot by dot", "Eine Linie von (2, 3) nach (25, 12), Punkt für Punkt"), { size: 12.5, weight: 600 });
  b += box(zx, zy, 32 * d, 16 * d, { fill: C64.black });
  for (let x = 0; x <= 32; x++) b += line(zx + x * d, zy, zx + x * d, zy + 16 * d, { stroke: x % 8 ? "#ffffff12" : "#ffffff55", width: x % 8 ? 1 : 1.5 });
  for (let y = 0; y <= 16; y++) b += line(zx, zy + y * d, zx + 32 * d, zy + y * d, { stroke: y % 8 ? "#ffffff12" : "#ffffff55", width: y % 8 ? 1 : 1.5 });
  const pts = dots(from, to);
  // Runs: the dots of one byte in one line, written with one mask.
  const runs = [];
  for (const [x, y] of pts) {
    const last = runs[runs.length - 1];
    if (last && last.y === y && last.byte === x >> 3) last.to = x;
    else runs.push({ y, byte: x >> 3, from: x, to: x });
  }
  runs.forEach((r, i) => {
    b += box(zx + r.from * d + 1, zy + r.y * d + 1, (r.to - r.from + 1) * d - 2, d - 2, { fill: i % 2 ? UI.warning : UI.good, rx: 3 });
  });
  for (let c = 0; c < 4; c++) b += text(zx + c * 8 * d + 4 * d, zy + 16 * d + 16, `${t("column", "Spalte")} ${c}`, { size: 11, anchor: "middle", fill: UI.quiet });
  b += rich(zx, zy + 16 * d + 40, [[t("Dot (x, y): ", "Punkt (x, y): "), UI.quiet], ["column_start[x / 8] + y", UI.note], [t(", bit ", ", Bit "), UI.quiet], ["7 − x % 8", UI.note]], { size: 12 });
  b += rich(zx, zy + 16 * d + 58, [[t(`${pts.length} dots, ${runs.length} runs: `, `${pts.length} Punkte, ${runs.length} Läufe: `), UI.quiet], [t("each run is one OR into its byte", "jeder Lauf ist ein OR in sein Byte"), UI.text]], { size: 12 });
  const cy = gy + SIZE * cs + 84;
  b += text(40, cy, t("In the last column of a line: 23 cycles a dot", "In der letzten Spalte einer Linie: 23 Zyklen pro Punkt"), { size: 12.5, weight: 600 });
  b += code(40, cy + 10, [
    "lda (column),y   ; 5",
    t("ora #%00100000   ; 2  this dot", "ora #%00100000   ; 2  dieser Punkt"),
    "sta (column),y   ; 6",
    "txa              ; 2",
    t("sbc dy           ; 3  error - dy", "sbc dy           ; 3  Fehler - dy"),
    t("bcs +            ; 3  still >= 0: same line", "bcs +            ; 3  noch >= 0: dieselbe Zeile"),
    "adc dx           ; 3  + dx",
    t("iny              ; 2  one line down", "iny              ; 2  eine Zeile tiefer"),
    "+ tax            ; 2",
  ].join("\n"), { size: 11.5, asm: true });
  b += note(480, cy - 4, 480, t(
    "Bresenham's way: one dot to the right each time, and an error that\nstarts at dx / 2. Each dot takes dy from it; below 0, the line steps\ndown and gets dx back. No multiplying, only bytes. In the columns\nbefore the last, the dots are only tests (5 cycles each), and each\nrun of dots goes into its byte at once: a flat line costs 10.5 cycles\na dot. A step down is iny: the next byte of the column.",
    "Bresenhams Weg: jedes Mal ein Punkt nach rechts, und ein Fehler, der\nbei dx / 2 beginnt. Jeder Punkt nimmt dy davon; unter 0 tritt die Linie\neine Zeile hinunter und bekommt dx zurück. Kein Multiplizieren, nur\nBytes. In den Spalten vor der letzten sind die Punkte nur Tests (je 5\nZyklen), und jeder Lauf von Punkten kommt auf einmal in sein Byte: Eine\nflache Linie kostet 10,5 Zyklen pro Punkt. Ein Schritt nach unten ist\niny: das nächste Byte der Spalte.",
  ), { color: UI.note, size: 12 });
  return card(1000, cy + 200, t("A canvas of characters", "Eine Leinwand aus Zeichen"), t("fx::Lines numbers its characters down the columns, so each column of dots is one run of bytes.", "fx::Lines nummeriert seine Zeichen die Spalten hinunter, so ist jede Spalte von Punkten ein Lauf von Bytes."), b);
}

/** Picture n: the corners turned and projected, the faces that show, the edges. */
function frame(n) {
  const a = (2 * n) & 255, bb = (32 + 3 * n) & 255;
  const ang = (v) => (v * 2 * Math.PI) / 256;
  const [ca, sa, cb, sb] = [Math.cos(ang(a)), Math.sin(ang(a)), Math.cos(ang(bb)), Math.sin(ang(bb))];
  const points = CUBE.map(([x, y, z]) => {
    // Round the x axis by a, then round the y axis by b.
    const [y1, z1] = [y * ca - z * sa, y * sa + z * ca];
    const [x2, z2] = [x * cb + z1 * sb, -x * sb + z1 * cb];
    const f = 200 / (200 + z2);
    return { p: [Math.round(56 + x2 * f), Math.round(56 + y1 * f)], z: z2 };
  });
  const pts = points.map((q) => q.p);
  let bits = 0;
  FACES.forEach(([i, j, k], f) => {
    const [ax, ay] = pts[i], [bx, by] = pts[j], [cx, cy] = pts[k];
    if ((bx - ax) * (cy - ay) - (by - ay) * (cx - ax) > 0) bits |= 1 << f;
  });
  const shown = EDGES.map((e, i) => ((bits >> SIDES[i][0]) & 1) || ((bits >> SIDES[i][1]) & 1));
  return { a, b: bb, pts, bits, shown };
}

/** A canvas of 112 × 112 dots with a picture's edges, `d` units a dot; hidden edges dashed if asked. */
function drawCanvas(x0, y0, d, f, hidden) {
  let b = box(x0, y0, 112 * d, 112 * d, { fill: C64.black, stroke: UI.line });
  if (hidden) EDGES.forEach(([i, j], e) => { if (!f.shown[e]) b += line(x0 + (f.pts[i][0] + 0.5) * d, y0 + (f.pts[i][1] + 0.5) * d, x0 + (f.pts[j][0] + 0.5) * d, y0 + (f.pts[j][1] + 0.5) * d, { stroke: UI.quiet, dash: "4 4" }); });
  EDGES.forEach(([i, j], e) => {
    if (f.shown[e]) for (const [x, y] of dots(f.pts[i], f.pts[j])) b += `<rect x="${(x0 + x * d).toFixed(1)}" y="${(y0 + y * d).toFixed(1)}" width="${d}" height="${d}" fill="${SHINE[y >> 3]}"/>`;
  });
  return b + "\n";
}

/** The cube of one picture, the steps that make it, four more pictures. */
function cube(t) {
  let b = "";
  const n = 22, f = frame(n), d = 3, x0 = 40, y0 = 112;
  b += text(x0, y0 - 14, t(`Picture ${n}: a = ${f.a}, b = ${f.b}`, `Bild ${n}: a = ${f.a}, b = ${f.b}`), { size: 12.5, weight: 600 });
  b += drawCanvas(x0, y0, d, f, true);
  f.pts.forEach(([x, y], i) => {
    b += `<circle cx="${x0 + (x + 0.5) * d}" cy="${y0 + (y + 0.5) * d}" r="3.5" fill="${UI.warning}"/>`;
    b += text(x0 + (x + 0.5) * d + 6, y0 + (y + 0.5) * d - 6, `${i}`, { size: 11.5, fill: UI.warning, weight: 600 });
  });
  b += text(x0, y0 + 112 * d + 18, t("dashed: the edges behind the cube, not drawn", "gestrichelt: die Kanten hinter dem Würfel, nicht gezeichnet"), { size: 11.5, fill: UI.quiet });
  b += text(x0, y0 + 112 * d + 36, t("the colours: one for each row of characters, in the colour RAM", "die Farben: eine für jede Zeile Zeichen, im Farb-RAM"), { size: 11.5, fill: UI.quiet });
  // The steps.
  const sx = 420, rows = [
    ["fx::Matrix::turn(a, b, 0)", t("the turn: 9 numbers from sines and cosines, tables of squares", "die Drehung: 9 Zahlen aus Sinus und Kosinus, Tabellen von Quadraten"), "1,155"],
    ["VIEW.project(&turn, &CUBE, &mut points)", t("8 corners turned, in perspective: 56 + x × 200 / (200 + z)", "8 Ecken gedreht, in Perspektive: 56 + x × 200 / (200 + z)"), "3,140"],
    ["fx::facing(&points, &FACES)", t(`which faces turn clockwise on the canvas: bits ${f.bits.toString(2).padStart(6, "0")}`, `welche Flächen auf der Leinwand im Uhrzeigersinn laufen: Bits ${f.bits.toString(2).padStart(6, "0")}`), "2,190"],
    ["SHOWN[bits]", t(`the edges of those faces, from a table: ${f.shown.filter(Boolean).length} of 12`, `die Kanten dieser Flächen, aus einer Tabelle: ${f.shown.filter(Boolean).length} von 12`), "–"],
    ["canvases[hidden].clear()", t("only the box drawn into last time", "nur das Rechteck, in das zuletzt gezeichnet wurde"), t("≤ 8,248", "≤ 8.248")],
    ["canvases[hidden].edges(…)", t("the edges, dot by dot", "die Kanten, Punkt für Punkt"), t("≤ 13,982", "≤ 13.982")],
  ];
  b += text(sx, y0 - 14, t("Each picture", "Jedes Bild"), { size: 12.5, weight: 600 });
  b += text(sx + 540, y0 - 14, t("cycles", "Zyklen"), { size: 11, anchor: "end", fill: UI.quiet });
  rows.forEach(([name, what, cycles], i) => {
    const y = y0 + i * 46;
    b += box(sx, y, 540, 40, { fill: UI.raised, rx: 4 });
    b += text(sx + 10, y + 17, name, { size: 11.5, mono: true, fill: UI.note });
    b += text(sx + 10, y + 33, what, { size: 11.5, fill: UI.text });
    b += text(sx + 530, y + 17, cycles.replace(/,/g, t(",", ".")), { size: 11.5, anchor: "end", mono: true, fill: UI.quiet });
  });
  b += note(sx, y0 + 6 * 46 + 4, 540, t(
    "At most 28,702 cycles on PAL: two pictures have 39,312. So the program draws\ninto one canvas while the VIC shows the other, and switches $D018 at line 251.",
    "Höchstens 28.702 Zyklen auf PAL: Zwei Bilder haben 39.312. Also zeichnet das\nProgramm in eine Leinwand, während der VIC die andere zeigt, und schaltet $D018\nbei Zeile 251 um.",
  ), { color: UI.note, size: 12 });
  // Four more pictures.
  const ky = y0 + 112 * d + 74, ks = 1.25;
  b += text(40, ky - 12, t("Pictures 0, 40, 80 and 120", "Bilder 0, 40, 80 und 120"), { size: 12.5, weight: 600 });
  [0, 40, 80, 120].forEach((m, i) => (b += drawCanvas(40 + i * (112 * ks + 20), ky, ks, frame(m), false)));
  b += note(40 + 4 * (112 * ks + 20), ky, 920 - 4 * (112 * ks + 20), t(
    "The corners are numbered by their\nbits: x in bit 0, y in bit 1, z in\nbit 2. An edge joins two corners\nthat differ in one bit: 12 edges.\nAfter 256 pictures a and b are\nwhere they began.",
    "Die Ecken sind nach ihren Bits\nnummeriert: x in Bit 0, y in Bit 1,\nz in Bit 2. Eine Kante verbindet\nzwei Ecken, die sich in einem Bit\nunterscheiden: 12 Kanten. Nach 256\nBildern sind a und b, wo sie begannen.",
  ), { color: UI.note, size: 12 });
  return card(1000, ky + 112 * ks + 40, t("A cube in perspective", "Ein Würfel in Perspektive"), t("The program's cube, its corners and the edges that show; the times are the SDK's measurements.", "Der Würfel des Programms, seine Ecken und die Kanten, die sich zeigen; die Zeiten sind die Messungen des SDK."), b);
}

export default { canvas, cube };

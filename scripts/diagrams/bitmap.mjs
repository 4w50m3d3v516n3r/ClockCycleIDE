// The drawings of examples/basics/bitmap, from its picture: assets/title.picture.ron.
import { readFileSync } from "node:fs";
import { arrow, box, C64, card, hex, line, memory, note, rich, text, UI } from "../diagram-kit.mjs";

const NAMES = ["black", "white", "red", "cyan", "purple", "green", "blue", "yellow", "orange", "brown", "lightRed", "darkGray", "gray", "lightGreen", "lightBlue", "lightGray"];
const SHOWN = [["Black", "Schwarz"], ["White", "Weiß"], ["Red", "Rot"], ["Cyan", "Cyan"], ["Purple", "Lila"], ["Green", "Grün"], ["Blue", "Blau"], ["Yellow", "Gelb"], ["Orange", "Orange"], ["Brown", "Braun"], ["LightRed", "Hellrot"], ["DarkGray", "Dunkelgrau"], ["Gray", "Grau"], ["LightGreen", "Hellgrün"], ["LightBlue", "Hellblau"], ["LightGray", "Hellgrau"]];
const source = readFileSync(new URL("../../examples/basics/bitmap/assets/title.picture.ron", import.meta.url), "utf8");
const ROWS = [...source.matchAll(/"([0-9A-F]{160})"/g)].map((m) => [...m[1]].map((c) => parseInt(c, 16)));
const BACKGROUND = NAMES.findIndex((n) => n.toLowerCase() === /background: (\w+)/.exec(source)[1].toLowerCase());
// The block at the hill's edge: sky, hill, and the colours between.
const [CX, CY] = [13, 11];

/** A block's colours as the encoder gives them bits: the background 00, the others by their numbers. */
function bitsOf(cx, cy) {
  const dots = [];
  for (let y = 0; y < 8; y++) dots.push(ROWS[cy * 8 + y].slice(cx * 4, cx * 4 + 4));
  const own = [...new Set(dots.flat())].filter((c) => c !== BACKGROUND).sort((a, b) => a - b);
  const bits = (c) => (c === BACKGROUND ? 0 : own.indexOf(c) + 1);
  return { dots, own, bits };
}

const colour = (c) => C64[NAMES[c]];
const ink = (c) => ([0, 2, 4, 6, 9, 11, 12].includes(c) ? "#fff" : "#000");
const two = (n) => n.toString(2).padStart(2, "0");

/** Part of the picture, the block, its bits, and where each colour comes from. */
function block(t) {
  let b = "";
  // Part of the picture: 8 x 5 blocks around the chosen one.
  const [fx, fy, fw, fh, d] = [CX - 4, CY - 2, 8, 5, 7];
  const x0 = 40, y0 = 96;
  b += text(x0, y0 - 10, t(`Part of the picture, ${fw} × ${fh} fields`, `Ein Teil des Bildes, ${fw} × ${fh} Felder`), { size: 12.5, weight: 600 });
  for (let y = 0; y < fh * 8; y++) {
    for (let x = 0; x < fw * 4; x++) b += `<rect x="${x0 + x * d * 2}" y="${y0 + y * d}" width="${d * 2}" height="${d}" fill="${colour(ROWS[fy * 8 + y][fx * 4 + x])}"/>`;
  }
  b += "\n";
  for (let i = 0; i <= fw; i++) b += line(x0 + i * 4 * d * 2, y0, x0 + i * 4 * d * 2, y0 + fh * 8 * d, { stroke: "#ffffff40" });
  for (let i = 0; i <= fh; i++) b += line(x0, y0 + i * 8 * d, x0 + fw * 4 * d * 2, y0 + i * 8 * d, { stroke: "#ffffff40" });
  const [sx, sy] = [x0 + (CX - fx) * 4 * d * 2, y0 + (CY - fy) * 8 * d];
  b += box(sx, sy, 4 * d * 2, 8 * d, { fill: "none", stroke: "#fff", width: 2.5 });
  b += text(x0, y0 + fh * 8 * d + 18, t("a dot is two dots of hires wide: 160 × 200 in all", "ein Punkt ist zwei Hires-Punkte breit: 160 × 200 insgesamt"), { size: 11.5, fill: UI.quiet });

  // The block, large, with each dot's two bits.
  const { dots, own, bits } = bitsOf(CX, CY);
  const bx = 560, by = y0, bw = 34, bh = 28;
  b += text(bx, by - 10, t(`Field (${CX}, ${CY}): 4 × 8 dots`, `Feld (${CX}, ${CY}): 4 × 8 Punkte`), { size: 12.5, weight: 600 });
  b += arrow(sx + 4 * d * 2 + 4, sy + 4 * d, bx - 10, by + 4 * bh, { stroke: "#ffffffaa" });
  const bytes = [];
  dots.forEach((row, y) => {
    let byte = 0;
    row.forEach((c, x) => {
      b += box(bx + x * bw, by + y * bh, bw, bh, { fill: colour(c), stroke: "#00000055" });
      b += text(bx + x * bw + bw / 2, by + y * bh + bh / 2 + 4.5, two(bits(c)), { size: 12, fill: ink(c), anchor: "middle", mono: true, weight: 600 });
      byte = (byte << 2) | bits(c);
    });
    bytes.push(byte);
    b += rich(bx + 4 * bw + 14, by + y * bh + bh / 2 + 4.5, [[row.map((c) => two(bits(c))).join(" "), UI.text], [" = ", UI.quiet], [hex(byte, 2), UI.warning]], { size: 12, mono: true });
  });
  b += text(bx + 4 * bw + 14, by + 8 * bh + 18, t("the field's 8 bytes of dots", "die 8 Bytes Punkte des Felds"), { size: 11.5, fill: UI.quiet });

  // Where each pair of bits takes its colour from.
  const ky = 432, kx = 40;
  b += text(kx, ky - 14, t("Where the colour of a pair of bits comes from", "Woher ein Bitpaar seine Farbe nimmt"), { size: 12.5, weight: 600 });
  const screenByte = ((own[0] ?? 0) << 4) | (own[1] ?? 0);
  const sources = [
    ["00", BACKGROUND, t("the background, $D021: the same in every field", "der Hintergrund, $D021: in jedem Feld derselbe")],
    ["01", own[0], t(`the screen's byte for the field, upper half: ${hex(screenByte, 2)} → ${hex(own[0] ?? 0, 1)}`, `das Byte des Bildschirms für das Feld, obere Hälfte: ${hex(screenByte, 2)} → ${hex(own[0] ?? 0, 1)}`)],
    ["10", own[1], t(`the same byte, lower half: ${hex(screenByte, 2)} → ${hex(own[1] ?? 0, 1)}`, `dasselbe Byte, untere Hälfte: ${hex(screenByte, 2)} → ${hex(own[1] ?? 0, 1)}`)],
    ["11", own[2], t(`the colour RAM for the field: ${hex(own[2] ?? 0, 1)}`, `das Farb-RAM für das Feld: ${hex(own[2] ?? 0, 1)}`)],
  ];
  sources.forEach(([pair, c, what], i) => {
    const y = ky + i * 30;
    b += box(kx, y, 44, 24, { fill: colour(c ?? 0), rx: 3 });
    b += text(kx + 22, y + 16.5, pair, { size: 12.5, fill: ink(c ?? 0), anchor: "middle", mono: true, weight: 700 });
    b += text(kx + 56, y + 16.5, t(SHOWN[c ?? 0][0], SHOWN[c ?? 0][1]), { size: 12.5, weight: 600 });
    b += text(kx + 160, y + 16.5, what, { size: 12.5, fill: UI.text });
  });
  b += note(kx, ky + 128, 780, t(
    "So a field has four colours: the background and three of its own, out of 16. The next field can have three others.\nWhere a photo has more in a field, the image editor's converter mixes the four it may use: that is the dither in the sky.",
    "Ein Feld hat also vier Farben: den Hintergrund und drei eigene, aus 16. Das nächste Feld kann drei andere haben.\nWo ein Foto mehr in einem Feld hat, mischt der Umwandler des Bildeditors die vier, die er darf: das ist das Raster im Himmel.",
  ), { color: UI.note, size: 12 });
  return card(860, ky + 196, t("Multicolor: four colours in a field", "Multicolor: vier Farben in einem Feld"), t("Two bits for each dot, and the bits say where its colour is.", "Zwei Bits für jeden Punkt, und die Bits sagen, wo seine Farbe steht."), b);
}

/** The order of the 8000 bytes: block by block, not row by row. */
function order(t) {
  let b = "";
  const x0 = 60, y0 = 110, cw = 64, rh = 14;
  b += text(x0, y0 - 24, t("The top left of the picture: 4 fields across, 2 down, each 8 rows of dots", "Die linke obere Ecke des Bildes: 4 Felder breit, 2 hoch, jedes 8 Reihen Punkte"), { size: 12.5, weight: 600 });
  for (let cy = 0; cy < 2; cy++) {
    for (let cx = 0; cx < 4; cx++) {
      for (let r = 0; r < 8; r++) {
        const n = cy * 320 + cx * 8 + r;
        const x = x0 + cx * cw, y = y0 + (cy * 8 + r) * rh;
        b += box(x, y, cw, rh, { fill: cy === 0 && cx === 0 ? "#3d5f99" : cx % 2 === cy % 2 ? UI.raised : "#2a2a36", stroke: UI.line });
        b += text(x + cw / 2, y + rh - 3, n, { size: 10.5, fill: UI.text, anchor: "middle", mono: true });
      }
      b += box(x0 + cx * cw, y0 + cy * 8 * rh, cw, 8 * rh, { fill: "none", stroke: UI.quiet, width: 1.5 });
    }
  }
  b += text(x0 + 4 * cw + 12, y0 + 4 * rh, "…", { size: 18, fill: UI.quiet });
  b += text(x0 + 4 * cw + 12, y0 + 12 * rh, "…", { size: 18, fill: UI.quiet });
  b += text(x0, y0 + 16 * rh + 18, t("each box: one byte, 4 dots of a row; its number counts from $E000", "jeder Kasten: ein Byte, 4 Punkte einer Reihe; seine Nummer zählt ab $E000"), { size: 11.5, fill: UI.quiet });
  const fx = 420, fy = y0;
  b += text(fx, fy, t("The byte of a row of dots", "Das Byte einer Reihe Punkte"), { size: 12.5, weight: 600 });
  b += rich(fx, fy + 30, [["$E000", UI.warning], [" + ", UI.quiet], [t("field row", "Feldreihe"), UI.note], [" × 320 + ", UI.quiet], [t("field", "Feld"), UI.note], [" × 8 + ", UI.quiet], [t("row", "Reihe"), UI.note]], { size: 13, mono: true });
  b += text(fx, fy + 62, t(
    "• the 8 bytes of a field lie one after the other,\n  top to bottom\n• then the field to the right: 8 bytes further\n• 40 fields make a row of fields: 320 bytes\n• 25 rows of fields: 8000 bytes",
    "• die 8 Bytes eines Felds liegen hintereinander,\n  von oben nach unten\n• dann das Feld rechts daneben: 8 Bytes weiter\n• 40 Felder ergeben eine Feldreihe: 320 Bytes\n• 25 Feldreihen: 8000 Bytes",
  ), { size: 12.5, fill: UI.text, gap: 1.45 });
  b += note(fx, fy + 170, 380, t(
    "The same order as the characters of the text screen: the VIC\nreads a field's bytes as it would read a character's.",
    "Dieselbe Ordnung wie die Zeichen des Textbildschirms: Der VIC\nliest die Bytes eines Felds, wie er die eines Zeichens liest.",
  ), { color: UI.note, size: 12 });
  return card(840, y0 + 16 * rh + 44, t("In which order the dots lie in memory", "In welcher Ordnung die Punkte im Speicher liegen"), t("Not row by row across the screen, but field by field.", "Nicht Reihe für Reihe über den Bildschirm, sondern Feld für Feld."), b);
}

/** The Koala file, and where show() puts its parts. */
function places(t) {
  let b = "";
  const x0 = 40, w = 760;
  b += text(x0, 92, t("The picture in the program: the Koala Painter format, 10,003 bytes", "Das Bild im Programm: das Format von Koala Painter, 10.003 Bytes"), { size: 12.5, weight: 600 });
  const parts = [
    { n: 2, color: UI.line, text: "", ink: UI.text },
    { n: 8000, color: UI.warning, text: t("8000 bytes of dots", "8000 Bytes Punkte") },
    { n: 1000, color: C64.lightBlue, text: "01, 10" },
    { n: 1000, color: UI.good, text: "11" },
    { n: 1, color: C64.darkGray, text: "" },
  ];
  let at = 0;
  const X = (n) => x0 + (n / 10003) * w;
  const fileY = 102;
  for (const p of parts) {
    b += box(X(at), fileY, Math.max(X(at + p.n) - X(at), 3), 34, { fill: p.color, stroke: "#00000066" });
    if (p.text) b += text((X(at) + X(at + p.n)) / 2, fileY + 21, p.text, { size: 12, fill: "#000", anchor: "middle", weight: 600 });
    p.from = at;
    at += p.n;
  }
  b += text(x0, fileY + 52, t("2 bytes: the address it was saved from", "2 Bytes: die Adresse, von der es gespeichert wurde"), { size: 11.5, fill: UI.quiet });
  b += text(x0 + w, 92, t("the last byte: the background", "das letzte Byte: der Hintergrund"), { size: 11.5, fill: UI.quiet, anchor: "end" });
  const memY = 268;
  b += text(x0, memY - 14, t("Where show() copies them: the VIC's last 16 KB, $C000 to $FFFF", "Wohin show() sie kopiert: die letzten 16 KB des VIC, $C000 bis $FFFF"), { size: 12.5, weight: 600 });
  b += memory(x0, memY, w, [
    { from: 0xc000, to: 0xc3e8, color: C64.lightBlue, text: "" },
    { from: 0xd000, to: 0xd400, color: UI.line, text: t("VIC, SID", "VIC, SID"), ink: UI.text },
    { from: 0xd800, to: 0xdbe8, color: UI.good, text: "" },
    { from: 0xe000, to: 0xff40, color: UI.warning, text: t("dots, under the KERNAL", "Punkte, unter dem KERNAL") },
  ], { from: 0xc000, to: 0x10000, h: 34, ticks: [0xc000, 0xd000, 0xd800, 0xe000, 0xff40] });
  const M = (a) => x0 + ((a - 0xc000) / 0x4000) * w;
  b += arrow((X(2) + X(8002)) / 2, fileY + 36, M(0xef00), memY - 2, { stroke: UI.warning });
  b += arrow((X(8002) + X(9002)) / 2, fileY + 36, M(0xc1f0), memY - 2, { stroke: C64.lightBlue });
  b += arrow((X(9002) + X(10002)) / 2, fileY + 36, M(0xd9f0), memY - 2, { stroke: UI.good });
  b += note(x0, memY + 74, w, t(
    "The colour RAM is always at $D800: only its lower 4 bits exist. The background goes to $D021, the VIC's register.\nThe dots are under the KERNAL's ROM: the processor reads the KERNAL there, the VIC the RAM below it, so the program\nloses nothing. The VIC sees 16 KB at a time: the screen at $C000 and the dots at $E000 are in the same 16 KB.",
    "Das Farb-RAM ist immer bei $D800: Nur seine unteren 4 Bits gibt es. Der Hintergrund kommt nach $D021, ins Register des VIC.\nDie Punkte liegen unter dem ROM des KERNAL: Der Prozessor liest dort den KERNAL, der VIC das RAM darunter, also verliert\ndas Programm nichts. Der VIC sieht 16 KB auf einmal: Der Bildschirm bei $C000 und die Punkte bei $E000 sind in denselben 16 KB.",
  ), { color: UI.warning, size: 12 });
  return card(840, memY + 160, t("From the program onto the screen", "Aus dem Programm auf den Bildschirm"), t("PICTURE.show() copies each part to where the VIC looks for it, then switches it to bitmap mode.", "PICTURE.show() kopiert jeden Teil dorthin, wo der VIC ihn sucht, und schaltet ihn dann in den Bitmap-Modus."), b);
}

export default { block, order, places };

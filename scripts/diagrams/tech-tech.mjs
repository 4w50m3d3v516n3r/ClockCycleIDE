// The drawings of examples/effects/tech-tech. The program takes "C64" from the C64's character ROM, which is
// not ours to show: the drawings spell it in glyphs of our own. The rest follows the SDK's fx::TechTech:
// place p is set p >> 3 and fine scrolling p & 7; row r of the logo has codes 1 + 30r to 30 + 30r.
import { box, C64, card, cycles, line, note, rich, sine, text, tick, UI } from "../diagram-kit.mjs";

const RAINBOW = ["red", "orange", "yellow", "lightGreen", "cyan", "lightBlue", "purple", "lightRed"].map((c) => C64[c]);
const WAVE = sine(28, 27);
/** Our own C, 6 and 4. */
const GLYPHS = [
  ["..####..", ".#....#.", "#.......", "#.......", "#.......", ".#....#.", "..####..", "........"],
  ["...###..", "..#.....", ".#......", "#.####..", "##....#.", "#.....#.", ".#####..", "........"],
  ["....##..", "...#.#..", "..#..#..", ".#...#..", "#######.", ".....#..", ".....#..", "........"],
];
/** The logo: 24 codes across, 8 rows; 1 is a ball. */
const LOGO = Array.from({ length: 8 }, (_, r) => Array.from({ length: 24 }, (_, c) => (GLYPHS[c >> 3][r][c & 7] === "#" ? 1 : 0)));
/** The program's FONT: character 1, a ball. */
const BALL = [0x3c, 0x7e, 0xff, 0xff, 0xff, 0xff, 0x7e, 0x3c];
const SPAN = 24 + 7 - 1;

/** A ball's line y as a run of dots: [first, after]. */
const run = (y) => {
  const v = BALL[y];
  let a = 0;
  while (!(v & (0x80 >> a))) a++;
  let z = 8;
  while (!(v & (0x80 >> (z - 1)))) z--;
  return [a, z];
};

/** A ball, `d` screen units a dot. */
const ball = (x, y, d, fill) => BALL.map((_, j) => { const [a, z] = run(j); return box(x + a * d, y + j * d, (z - a) * d, d + 0.05, { fill }); }).join("");

/** The screen's codes, the seven sets, and one line put together from a set and the fine scrolling. */
function sets(t) {
  let b = "";
  const r = 3, cw = 22, d = 2.75, x0 = 190, y0 = 92, color = RAINBOW[r];
  // The screen's row: the same 30 codes in all 8 lines of the row.
  b += text(40, y0 + 16, t("The screen, row 11", "Der Bildschirm, Zeile 11"), { size: 12.5, weight: 600 });
  b += text(40, y0 + 32, t("columns 5 to 34", "Spalten 5 bis 34"), { size: 11, fill: UI.quiet });
  for (let c = 0; c < SPAN; c++) {
    b += box(x0 + c * cw, y0, cw - 2, 24, { fill: UI.raised, rx: 2 });
    b += text(x0 + c * cw + (cw - 2) / 2, y0 + 16, 1 + SPAN * r + c, { size: 9, anchor: "middle", mono: true, fill: UI.quiet });
  }
  // The sets: set k shows logo code c - k in code c.
  const sy = y0 + 66;
  b += text(40, sy - 12, t("The same codes in the 7 sets", "Dieselben Codes in den 7 Sätzen"), { size: 12.5, weight: 600 });
  for (let k = 0; k < 7; k++) {
    const y = sy + k * 32;
    b += text(40, y + 16, `${t("set", "Satz")} ${k} $${(0xc000 + k * 0x800).toString(16).toUpperCase()}`, { size: 11.5, mono: true, fill: UI.quiet });
    b += box(x0 - 2, y - 2, SPAN * cw + 2, 26, { fill: C64.black });
    for (let c = 0; c < SPAN; c++) {
      const l = c - k;
      if (l >= 0 && l < 24 && LOGO[r][l]) b += ball(x0 + c * cw, y, d, color);
      b += line(x0 + c * cw - 1, y - 2, x0 + c * cw - 1, y + 24, { stroke: "#ffffff14" });
    }
    b += text(x0 + SPAN * cw + 12, y + 16, t(`places ${8 * k} to ${8 * k + 7}`, `Plätze ${8 * k} bis ${8 * k + 7}`), { size: 11.5, fill: UI.quiet });
  }
  // One line at place 21: set 2, and the fine scrolling pushes it 5 dots further.
  const ly = sy + 7 * 32 + 30, p = 21, k = p >> 3, s = p & 7;
  b += text(40, ly + 16, t("A line at place 21", "Eine Zeile bei Platz 21"), { size: 12.5, weight: 600 });
  b += box(x0 - 2, ly - 2, SPAN * cw + 2 + 8 * d, 26, { fill: C64.black });
  for (let c = 0; c < SPAN; c++) {
    const l = c - k;
    if (l >= 0 && l < 24 && LOGO[r][l]) b += ball(x0 + c * cw + s * d, ly, d, color);
  }
  b += rich(x0 + SPAN * cw + 12 + 8 * d, ly + 16, [[t("set 2", "Satz 2"), UI.warning], [" + ", UI.text], [t("5 dots", "5 Punkte"), UI.note]], { size: 11.5 });
  b += rich(x0, ly + 46, [["21 = 8 × 2 + 5", UI.text], [t(":  ", ":  "), UI.text], ["$D018", UI.warning], [t(" names set 21 >> 3 = 2, ", " nennt Satz 21 >> 3 = 2, "), UI.text], ["$D016", UI.note], [t(" scrolls 21 & 7 = 5 dots", " scrollt 21 & 7 = 5 Punkte"), UI.text]], { size: 12 });
  // The two writes, before the VIC reads the line's dots.
  const cy = ly + 120;
  b += text(40, cy + 17, t("A bad line", "Eine Bad Line"), { size: 12.5, weight: 600 });
  b += text(40, cy + 33, t("of the band", "des Bands"), { size: 11, fill: UI.quiet });
  b += cycles(x0, cy, 63 * 11, { marks: [{ from: 11, to: 54, color: UI.bad }] });
  const at = (c, label, color) => line(x0 + (c + 0.5) * 11, cy - 4, x0 + (c + 0.5) * 11, cy + 30, { stroke: color, width: 2 }) + text(x0 + (c + 0.5) * 11, cy - 8, label, { size: 11, anchor: "middle", fill: color });
  b += at(2, "$D016", UI.note) + at(10, "$D018", UI.warning) + at(15, t("first dots", "erste Punkte"), UI.good);
  b += text(x0 + 33 * 11, cy + 17, t("the VIC has the processor: cycles 11 to 53", "der VIC hat den Prozessor: Zyklen 11 bis 53"), { size: 11, anchor: "middle", fill: "#000", weight: 600 });
  b += note(40, cy + 50, 920, t(
    "The VIC reads a row's codes once, in its first line, but each character's dots in every line, from the set $D018 names at that moment. Each set\nhas the logo one character further right. So a line moves 8 dots with the set, and 0 to 7 more with the fine scrolling: places 0 to 55, every line on\nits own, while not a byte of the screen changes. Both writes come before cycle 15; in a bad line the one in cycle 10 is just in time.",
    "Der VIC liest die Codes einer Zeile einmal, in ihrer ersten Rasterzeile, aber die Punkte jedes Zeichens in jeder Rasterzeile, aus dem Satz, den $D018\nin dem Moment nennt. Jeder Satz hat das Logo ein Zeichen weiter rechts. Also wandert eine Zeile mit dem Satz um 8 Punkte, und mit dem feinen Scrollen\num 0 bis 7 mehr: Plätze 0 bis 55, jede Zeile für sich, während sich kein Byte des Bildschirms ändert. Beide Schreibzugriffe kommen vor Zyklus 15; in\neiner Bad Line ist der in Zyklus 10 gerade noch rechtzeitig.",
  ), { color: UI.note, size: 12 });
  return card(1000, cy + 150, t("Seven character sets", "Sieben Zeichensätze"), t("Row 3 of the logo: the screen's codes, the sets, and a line. The logo is spelt in glyphs of our own.", "Zeile 3 des Logos: die Codes des Bildschirms, die Sätze und eine Zeile. Das Logo ist in eigenen Zeichen geschrieben."), b);
}

/** The logo as the band shows it, every line at its place, swaying as on the C64. */
function wave(t) {
  let b = "", css = "";
  const d = 2.2, x0 = 40, top = 100, first = 100, last = 190, y = (l) => top + (l - first) * d;
  const sx = (dot) => x0 + dot * d;
  b += box(sx(0), y(first), 320 * d, (last - first) * d, { fill: C64.black });
  b += box(sx(0), y(115), 320 * d, 64 * d, { fill: "none", stroke: "#ffffff33", dash: "3 3" });
  // Line l of the band: logo row l >> 3, the balls' line l & 7, from column 5.
  const content = (l) => {
    const r = l >> 3, j = l & 7, [a, z] = run(j);
    let g = "";
    LOGO[r].forEach((v, c) => {
      if (v) g += box(sx(40 + 8 * c + a), y(115 + l), (z - a) * d, d + 0.05, { fill: RAINBOW[r] });
    });
    return g;
  };
  let defs = "";
  for (let l = 0; l < 64; l++) defs += `<g id="tt${l}">${content(l)}</g>`;
  b += `<defs>${defs}</defs>\n`;
  for (let l = 0; l < 64; l++) {
    b += `<use href="#tt${l}" class="still" transform="translate(${(WAVE[(2 * l) & 255] * d).toFixed(1)} 0)"/>`;
    b += `<use href="#tt${l}" class="moving sway" style="animation-delay:${(-l * 0.02).toFixed(2)}s"/>\n`;
  }
  // Line l in picture n stands at WAVE[2n + 2l]: line 0's motion, l pictures ahead. 128 pictures a round.
  const stops = [];
  for (let i = 0; i <= 64; i++) stops.push(`${(i * 100) / 64}%{transform:translateX(${(WAVE[(4 * i) & 255] * d).toFixed(1)}px)}`);
  css += `.sway{animation:sway 2.56s linear infinite}@keyframes sway{${stops.join("")}}.still{display:none}@media (prefers-reduced-motion:reduce){.still{display:inline}}`;
  // The ruler.
  const rx = sx(320) + 46;
  b += line(rx, y(first), rx, y(last), { stroke: UI.line });
  const marks = [
    [102, 100, [[t("the interrupt, 13 lines early", "der Interrupt, 13 Zeilen früher"), UI.text]]],
    [115, 115, [["fx::tech_tech(115, 64)", UI.good]]],
    [115, 122, [[t("the band: rows 8 to 15", "das Band: Zeilen 8 bis 15"), UI.text]]],
    [179, 181, [[t("the old set and scrolling", "der alte Satz und das alte Scrollen"), UI.text]]],
  ];
  for (const [l, at, parts] of marks) {
    b += tick(rx, y(l), l);
    b += line(rx + 4, y(l), rx + 14, y(at) - 4, { stroke: UI.line });
    b += rich(rx + 16, y(at), parts, { size: 12 });
  }
  const ny = y(last) + 22;
  b += rich(40, ny, [[t("Line l in picture n: ", "Zeile l in Bild n: "), UI.quiet], ["place = WAVE[2n + 2l]", UI.note], [t(", WAVE = ", ", WAVE = "), UI.quiet], ["fx::sine(28, 27)", UI.note], [t(": 1 to 55", ": 1 bis 55"), UI.quiet]], { size: 12.5 });
  b += note(40, ny + 16, 920, t(
    "fx::sample(&WAVE, angle, 2, &mut places) takes every second step of the wave for the 64 lines: half a wave over the logo. angle grows by 2 each\npicture, so line l does what line 0 did l pictures ago: the wave runs down through the logo, round after 128 pictures. Each row of balls has its\ncolour in the colour RAM; the colours stay where they are while the dots move.",
    "fx::sample(&WAVE, angle, 2, &mut places) nimmt jeden zweiten Schritt der Welle für die 64 Zeilen: eine halbe Welle über das Logo. angle wächst um 2 in\njedem Bild, also tut Zeile l, was Zeile 0 vor l Bildern tat: Die Welle läuft durch das Logo nach unten, herum nach 128 Bildern. Jede Zeile Bälle hat\nihre Farbe im Farb-RAM; die Farben bleiben, wo sie sind, während die Punkte wandern.",
  ), { color: UI.note, size: 12 });
  return card(1000, ny + 96, t("The logo sways", "Das Logo schwingt"), t("Lines 100 to 189 of the screen, 320 dots wide; the lines move as on the C64. The logo is spelt in glyphs of our own.", "Zeilen 100 bis 189 des Bildschirms, 320 Punkte breit; die Zeilen bewegen sich wie auf dem C64. Das Logo ist in eigenen Zeichen geschrieben."), b, css);
}

export default { sets, wave };

// The drawings of examples/effects/multiplexer. The plan is `show()`'s, as the SDK's asm/mux.s and
// docs/effects/multiplexer.md describe it: sorted by Y, the 9th waits for the 1st, writes of 2 or 3 lines.
import { readFileSync } from "node:fs";
import { box, C64, card, line, note, path, rich, text, tick, UI } from "../diagram-kit.mjs";

const COLORS = ["red", "orange", "yellow", "lightGreen", "cyan", "lightBlue", "purple", "lightRed"].map((c) => C64[c]);
const QUARTER = [0, 6, 12, 18, 24, 30, 35, 40, 45, 49, 53, 56, 59, 61, 62, 63, 64];
const SINE = Array.from({ length: 64 }, (_, i) => (i < 16 ? QUARTER[i] : i < 32 ? QUARTER[32 - i] : i < 48 ? -QUARTER[i - 32] : -QUARTER[64 - i]));
const sin = (a) => SINE[a % 64], cos = (a) => SINE[(a + 16) % 64];

/** The 24 balls of picture `time`, as the program places them. */
function balls(time) {
  return Array.from({ length: 24 }, (_, n) => {
    const [angle, shift] = n < 16 ? [time + n * 4, 2] : [128 - (time % 64) + n * 8, 3];
    return { n, x: 148 + ((cos(angle) * 5) >> shift), y: 90 + ((sin(angle) * 4) >> shift), color: COLORS[n % 8] };
  });
}

// asm/mux.s: the first write at line 14, then 2 lines (FALL) or 3 (SLOW) from write to write, one more with a
// bad line; a write in time for a Y at least 2 lines (AHEAD) later.
const [TOP, FALL, SLOW, AHEAD] = [14, 2, 3, 2];
const bad = (from, k) => Array.from({ length: k + 1 }, (_, i) => from + i).some((l) => l >= 48 && l <= 247 && (l & 7) === 3);
function plan(list) {
  const order = list.map((b) => ({ ...b, Y: b.y + 50 })).sort((a, b) => a.Y - b.Y || a.n - b.n);
  let [pstart, lb] = [TOP - FALL, TOP - 1];
  const taken = [], left = [];
  for (const b of order) {
    const from = taken.length < 8 ? 0 : taken[taken.length - 8].Y + 22;
    let begin = lb + 1 >= from ? pstart + FALL + bad(pstart, FALL) : Math.max(pstart + SLOW + bad(pstart, SLOW), from);
    if (from > 255 || begin >= 255 || b.Y < begin + AHEAD) {
      left.push(b);
      continue;
    }
    [pstart, lb] = [begin, Math.max(from, lb + 1)];
    taken.push({ ...b, sprite: taken.length % 8, from, begin });
  }
  return { taken, left };
}

const shape = () => {
  const src = readFileSync(new URL("../../examples/effects/multiplexer/assets/balls.sprites.ron", import.meta.url), "utf8");
  const rows = [...src.matchAll(/"([.#]{24})"/g)].slice(0, 21).map((m) => m[1]);
  let d = "";
  rows.forEach((r, y) => {
    const a = r.indexOf("#"), z = r.lastIndexOf("#");
    if (a >= 0) d += `M${a},${y}h${z - a + 1}v1h${-(z - a + 1)}z`;
  });
  return d;
};

/** The picture beside the VIC's 8 sprites: which balls each one draws, and when the next is written into it. */
function lanes(t) {
  const T = 0;
  const { taken } = plan(balls(T));
  const s = 1.7, [l0, l1] = [66, 236], top = 96;
  const y = (l) => top + (l - l0) * s;
  // The picture: dots 76 to 316 of VICE's 384 (sprite X + 24 is the VIC's X, the picture's dot is that + 8).
  const px = 40, [d0, d1] = [76, 316], dx = (d) => px + (d - d0) * s;
  let b = `<defs><path id="ball" d="${shape()}"/></defs>`;
  b += box(dx(d0), y(l0), (d1 - d0) * s, (l1 - l0) * s, { fill: C64.black, stroke: UI.line });
  for (const k of taken) {
    const [X, Y] = [dx(k.x + 32), y(k.Y + 1)];
    b += `<use href="#ball" transform="translate(${X},${Y}) scale(${s})" fill="${k.color}"/>`;
    b += text(X + 11.5 * s, Y + 10.5 * s + 4, k.sprite, { size: 11.5, anchor: "middle", weight: 700, fill: "#000" });
  }
  b += text(dx(d0), y(l0) - 10, t("the picture, each ball with the VIC's sprite that draws it", "das Bild, jeder Ball mit dem Sprite des VIC, das ihn zeichnet"), { size: 12, fill: UI.quiet });
  // The ruler.
  const rx = dx(d1) + 52;
  b += line(rx, y(l0), rx, y(l1), { stroke: UI.line });
  for (const l of [80, 100, 120, 140, 160, 180, 200, 220]) b += tick(rx, y(l), l);
  // The lanes.
  const lx = rx + 18, lw = 34;
  b += text(lx, y(l0) - 10, t("the VIC's sprites 0 to 7: the lines each one draws", "die Sprites 0 bis 7 des VIC: die Zeilen, die jedes zeichnet"), { size: 12, fill: UI.quiet });
  for (let k = 0; k < 8; k++) {
    const x = lx + k * (lw + 6);
    b += box(x, y(l0), lw, (l1 - l0) * s, { fill: UI.raised, rx: 3 });
    b += text(x + lw / 2, y(l1) + 16, k, { size: 12, anchor: "middle", mono: true, fill: UI.quiet });
  }
  for (const k of taken) {
    const x = lx + k.sprite * (lw + 6);
    b += box(x + 3, y(k.Y + 1), lw - 6, 21 * s, { fill: k.color, rx: 3 });
    b += text(x + lw / 2, y(k.Y + 11) + 4, k.n, { size: 10.5, anchor: "middle", mono: true, fill: "#000", weight: 600 });
    if (k.from > 0) b += box(x, y(k.begin), lw, FALL * s, { fill: UI.warning, rx: 1 });
  }
  const shown = taken.filter((k) => k.from > 0).length;
  // Over all 64 pictures of the program: the most balls in a line, and how many show() leaves out.
  let [mostAll, leftAll] = [0, 0];
  for (let time = 0; time < 64; time++) {
    const p = plan(balls(time));
    leftAll += p.left.length;
    for (let l = 0; l < 312; l++) mostAll = Math.max(mostAll, p.taken.filter((k) => l >= k.Y + 1 && l <= k.Y + 21).length);
  }
  // How many share each line.
  const cx = lx + 8 * (lw + 6) + 14;
  b += text(cx, y(l0) - 10, t("balls in the line", "Bälle in der Zeile"), { size: 12, fill: UI.quiet });
  b += line(cx + 8 * 9, y(l0), cx + 8 * 9, y(l1), { stroke: UI.bad, dash: "3 3" });
  b += text(cx + 8 * 9, y(l1) + 16, "8", { size: 11, anchor: "middle", mono: true, fill: UI.bad });
  for (let l = l0; l < l1; l++) {
    const c = taken.filter((k) => l >= k.Y + 1 && l <= k.Y + 21).length;
    if (c) b += box(cx, y(l), c * 9, s, { fill: c > 8 ? UI.bad : UI.accent, opacity: 0.8 });
  }
  const ny = y(l1) + 40;
  b += rich(40, ny, [["■ ", UI.warning], [t(`the write: Y, shape, X and colour of the next ball into a sprite that has just finished (2 lines). ${shown} such writes in this picture.`, `der Schreibzugriff: Y, Form, X und Farbe des nächsten Balls in ein Sprite, das gerade fertig ist (2 Zeilen). ${shown} solche in diesem Bild.`), UI.text]], { size: 12 });
  b += note(40, ny + 16, 900, t(
    `show() sorts the balls from top to bottom; the 1st, 9th and 17th go to sprite 0, the 2nd, 10th and 18th to sprite 1, and so on. The first 8 are\nwritten at line 14, above the picture. The 9th waits for the 1st: its sprite is free from 22 lines below the 1st's Y. In all 64 pictures of this\nprogram at most ${mostAll} balls share a line, and every write comes in time: all 24 are shown (${leftAll} left out). The numbers in the lanes are the balls' n.`,
    `show() sortiert die Bälle von oben nach unten; der 1., 9. und 17. gehen an Sprite 0, der 2., 10. und 18. an Sprite 1 und so weiter. Die ersten 8\nwerden bei Zeile 14 geschrieben, über dem Bild. Der 9. wartet auf den 1.: Sein Sprite ist ab 22 Zeilen unter dem Y des 1. frei. In allen 64 Bildern\ndieses Programms teilen sich höchstens ${mostAll} Bälle eine Zeile, und jeder Schreibzugriff kommt rechtzeitig: Alle 24 sind zu sehen (${leftAll} weggelassen).\nDie Zahlen in den Bahnen sind das n der Bälle.`,
  ), { color: UI.note, size: 12 });
  return card(1040, ny + 100, t("24 balls, 8 sprites", "24 Bälle, 8 Sprites"), t(`Picture ${T} of the program, lines ${l0} to ${l1}: the balls and the plan that show() makes for them.`, `Bild ${T} des Programms, Zeilen ${l0} bis ${l1}: die Bälle und der Plan, den show() für sie macht.`), b);
}

/** The circle from a table of 64 sines, and the rings' sizes from shifts. */
function circle(t) {
  let b = "";
  // The table as bars.
  const x0 = 40, y0 = 170, bw = 7;
  b += text(x0, 92, t("SINE: 64 steps of a circle, -64 to 64", "SINE: 64 Schritte eines Kreises, -64 bis 64"), { size: 12.5, weight: 600 });
  b += line(x0, y0, x0 + 64 * bw, y0, { stroke: UI.line });
  SINE.forEach((v, i) => (b += box(x0 + i * bw + 1, v >= 0 ? y0 - v : y0, bw - 2, Math.max(Math.abs(v), 1), { fill: i < 17 ? UI.accent : UI.line, rx: 1 })));
  for (const i of [0, 16, 32, 48]) b += text(x0 + i * bw + bw / 2, y0 + 82, i, { size: 10.5, anchor: "middle", mono: true, fill: UI.quiet });
  b += text(x0 + 64 * bw + 8, y0 - 60, "64", { size: 10.5, mono: true, fill: UI.quiet });
  b += text(x0 + 64 * bw + 8, y0 + 68, "-64", { size: 10.5, mono: true, fill: UI.quiet });
  b += rich(x0, y0 + 106, [["quarter", UI.accent], [t(": 17 numbers written by hand; the loop mirrors them into the other three quarters", ": 17 von Hand geschriebene Zahlen; die Schleife spiegelt sie in die anderen drei Viertel"), UI.text]], { size: 12 });
  b += rich(x0, y0 + 126, [["sin(a) = SINE[a % 64]", UI.note], ["   ", UI.text], ["cos(a) = SINE[(a + 16) % 64]", UI.note], [t(": a quarter further", ": ein Viertel weiter"), UI.text]], { size: 12 });
  // The rings on the screen.
  const sx0 = 560, sy0 = 92, sc = 1.1;
  const X = (x) => sx0 + (x + 12) * sc, Y = (y) => sy0 + (y + 10) * sc;
  b += box(sx0, sy0, 320 * sc, 200 * sc, { fill: C64.black, stroke: UI.line });
  b += `<ellipse cx="${X(148)}" cy="${Y(90)}" rx="${80 * sc}" ry="${64 * sc}" fill="none" stroke="${UI.accent}" stroke-dasharray="4 3"/>`;
  b += `<ellipse cx="${X(148)}" cy="${Y(90)}" rx="${40 * sc}" ry="${32 * sc}" fill="none" stroke="${UI.pink}" stroke-dasharray="4 3"/>`;
  for (const k of balls(0)) b += `<circle cx="${X(k.x)}" cy="${Y(k.y)}" r="${7 * sc}" fill="${k.color}"/>`;
  b += line(X(148), Y(90), X(228), Y(90), { stroke: UI.text, width: 1 }) + text(X(188), Y(90) - 5, "80", { size: 11, anchor: "middle", mono: true });
  b += line(X(148), Y(90), X(148), Y(26), { stroke: UI.text, width: 1 }) + text(X(148) - 5, Y(58), "64", { size: 11, mono: true, anchor: "end" });
  b += text(sx0, sy0 + 200 * sc + 18, t("the screen, 320 x 200: both rings around (148, 90);\na ball's middle is 12 and 10 dots further, at (160, 100)", "der Bildschirm, 320 x 200: beide Ringe um (148, 90);\ndie Mitte eines Balls ist 12 und 10 Punkte weiter, bei (160, 100)"), { size: 11.5, fill: UI.quiet });
  // The sizes.
  const ty = 360;
  b += text(40, ty, t("The sizes, without a division", "Die Größen, ohne Division"), { size: 12.5, weight: 600 });
  const rows = [
    [t("outer ring, 16 balls", "äußerer Ring, 16 Bälle"), "(cos * 5) >> 2", "64 · 5 / 4 = 80", "(sin * 4) >> 2", "64 · 4 / 4 = 64", "time + n * 4"],
    [t("inner ring, 8 balls", "innerer Ring, 8 Bälle"), "(cos * 5) >> 3", "64 · 5 / 8 = 40", "(sin * 4) >> 3", "64 · 4 / 8 = 32", "128 - time % 64 + n * 8"],
  ];
  const cols = [40, 210, 340, 480, 610, 750];
  [t("", ""), "x", t("across", "quer"), "y", t("down", "hoch"), t("angle", "Winkel")].forEach((h, i) => (b += text(cols[i], ty + 26, h, { size: 11, fill: UI.quiet })));
  rows.forEach((r, j) => r.forEach((c, i) => (b += text(cols[i], ty + 50 + j * 24, c, { size: 12, mono: i > 0, fill: i === 0 ? (j ? UI.pink : UI.accent) : UI.text }))));
  b += note(40, ty + 110, 860, t(
    ">> 2 moves the bits 2 places to the right: a division by 4 in a few cycles. The 6502 has no division; / 4 on a signed number becomes a loop of\nhundreds of cycles, 24 times a picture. The outer ring's 16 balls are 4 steps apart, 64 in all: one circle. The inner one's 8 are 8 apart and turn the\nother way: - time. The rings are wider than high, as the screen is: 320 by 200.",
    ">> 2 schiebt die Bits um 2 Stellen nach rechts: eine Division durch 4 in ein paar Zyklen. Der 6502 kann nicht dividieren; / 4 auf einer Zahl mit\nVorzeichen wird eine Schleife von Hunderten Zyklen, 24-mal pro Bild. Die 16 Bälle des äußeren Rings sind 4 Schritte auseinander, 64 in allen: ein Kreis.\nDie 8 des inneren sind 8 auseinander und drehen sich andersherum: - time. Die Ringe sind breiter als hoch,\nwie der Bildschirm: 320 mal 200.",
  ), { color: UI.note, size: 12 });
  return card(960, ty + 200, t("Circles from a table", "Kreise aus einer Tabelle"), t("Where the balls' places come from: a table of sines, and shifts instead of divisions.", "Woher die Plätze der Bälle kommen: eine Tabelle von Sinuswerten, und Verschiebungen statt Divisionen."), b);
}

export default { lanes, circle };

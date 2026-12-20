// The drawings of examples/effects/scroller.
import { box, C64, card, line, note, picture, rich, text, UI } from "../diagram-kit.mjs";

const ROW = 20;
const FIRST = 51 + ROW * 8;
const SHADES = ["darkGray", "gray", "lightGray", "white", "white", "white", "white", "white"].map((c) => C64[c]);
const TEXT = "Hello from Rust! This line moves";

/** The picture, with the two entries that give the scroller's row its own fine scrolling. */
function frame(t) {
  const paint = (y, sx, s) => {
    let b = "";
    for (const [row, len] of [[4, 23], [6, 20]]) b += line(sx(32 + 32), y(51 + row * 8 + 4), sx(32 + 32 + len * 8), y(51 + row * 8 + 4), { stroke: C64.lightBlue, width: 5 * s, dash: "6 2" });
    b += `<g class="moving slide">${line(sx(32), y(FIRST + 4), sx(352), y(FIRST + 4), { stroke: C64.white, width: 6 * s, dash: `${6 * s} ${2 * s}` })}</g>`;
    return b;
  };
  const regions = [{ from: 0, to: 312, border: C64.blue, background: C64.black }];
  const whole = picture({ s: 1.1, w: 240, regions, paint, brackets: [{ from: FIRST - 12, to: FIRST + 24, label: "" }], ticks: [0, 51, 251, 311] });
  const [from, to] = [FIRST - 14, FIRST + 26];
  const zoom = picture({
    s: 6.6,
    x0: 400,
    w: 220,
    from,
    to,
    beam: false,
    regions,
    paint,
    marks: [
      { line: FIRST - 2, parts: [["scroll_x(FIRST_LINE - 2, fine)", UI.note]] },
      { line: FIRST, at: FIRST + 3, parts: [[t(`row ${ROW}: the scroller`, `Zeile ${ROW}: der Scroller`), UI.text]] },
      { line: FIRST + 10, parts: [["scroll_x(FIRST_LINE + 10, 0)", UI.note]] },
      { line: FIRST + 16, parts: [["wait_line(FIRST_LINE + 16)", UI.good]] },
    ],
    ticks: [FIRST + 7],
  });
  let b = whole.body + zoom.body;
  b += line(40 + 240 + 50, whole.y(FIRST - 12), 396, zoom.y(from), { stroke: UI.quiet, dash: "3 3" });
  b += line(40 + 240 + 50, whole.y(FIRST + 24), 396, zoom.y(to), { stroke: UI.quiet, dash: "3 3" });
  const bottom = Math.max(whole.bottom, zoom.bottom);
  b += note(40, bottom + 16, 800, t(
    "The VIC moves the whole screen 0 to 7 dots to the right with $D016. The copper list sets the scroller's value 2 lines above its row\nand 0 again 2 lines below it: only the row moves, the rest stands still. The main loop waits until the beam is below the row (line 227).",
    "Der VIC schiebt mit $D016 den ganzen Bildschirm um 0 bis 7 Punkte nach rechts. Die Copper-Liste setzt den Wert des Scrollers 2 Zeilen\nüber seiner Zeile und 2 Zeilen darunter wieder 0: Nur die Zeile bewegt sich, der Rest steht still. Die Hauptschleife wartet, bis der Strahl\nunter ihr ist (Zeile 227).",
  ), { color: UI.note, size: 12 });
  const css = whole.css + `.slide{animation:slide .16s steps(8,end) infinite}@keyframes slide{from{transform:translateX(0)}to{transform:translateX(-5px)}}`;
  return card(900, bottom + 90, t("One row with its own fine scrolling", "Eine Zeile mit eigenem feinem Scrollen"), t(`The whole picture, and the lines around row ${ROW} larger: the scroller is lines ${FIRST} to ${FIRST + 7}.`, `Das ganze Bild, und die Zeilen um Zeile ${ROW} größer: Der Scroller sind die Zeilen ${FIRST} bis ${FIRST + 7}.`), b, css);
}

/** Ten pictures: the fine scrolling counts down, then the characters move one place. */
function steps(t) {
  let b = "";
  const x0 = 150, y0 = 104, cell = 16, cols = 6, rowH = 30;
  let [fine, start] = [7, 0];
  b += text(x0 - 12, y0 - 10, "fine", { size: 11.5, anchor: "end", mono: true, fill: UI.note });
  b += text(x0 + cols * cell + 20, y0 - 10, t("the row's first characters in memory", "die ersten Zeichen der Zeile im Speicher"), { size: 11.5, fill: UI.quiet });
  for (let k = 0; k < 10; k++) {
    // advance(1): below 1 left, the characters move first.
    if (fine < 1) {
      start++;
      fine += 8;
    }
    fine -= 1;
    const y = y0 + k * rowH;
    const stepped = fine === 7 && k > 0;
    b += text(x0 - 60, y + 17, `${t("picture", "Bild")} ${k + 1}`, { size: 11, fill: UI.quiet, anchor: "end" });
    b += text(x0 - 12, y + 17, fine, { size: 13, anchor: "end", mono: true, weight: 700, fill: stepped ? UI.warning : UI.note });
    b += `<svg x="${x0}" y="${y}" width="${cols * cell}" height="24" viewBox="0 0 ${cols * 8} 12">` + box(0, 0, cols * 8, 12, { fill: C64.black });
    for (let j = 0; j < cols + 1; j++) b += text((j * 8) + fine * 1 + 4 - 8 + 8, 9.5, TEXT[start + j], { size: 10, anchor: "middle", fill: "#fff", mono: true });
    b += "</svg>";
    b += box(x0, y, cols * cell, 24, { fill: "none", stroke: stepped ? UI.warning : UI.line, width: stepped ? 2 : 1 });
    const mem = TEXT.slice(start, start + 8).split("");
    mem.forEach((c, i) => (b += box(x0 + cols * cell + 20 + i * 22, y + 2, 20, 20, { fill: UI.raised, stroke: UI.line, rx: 2 }) + text(x0 + cols * cell + 30 + i * 22, y + 16, c, { size: 12, anchor: "middle", mono: true })));
    if (stepped) b += text(x0 + cols * cell + 210, y + 16, t("← step(): one place to the left, a new one at column 39", "← step(): eine Stelle nach links, eine neue bei Spalte 39"), { size: 11.5, fill: UI.warning });
  }
  // The colours of the row.
  const cy = y0 + 10 * rowH + 24;
  b += text(40, cy, t("The row's colours: they belong to the places, not to the characters", "Die Farben der Zeile: Sie gehören zu den Plätzen, nicht zu den Zeichen"), { size: 12.5, weight: 600 });
  for (let c = 0; c < 40; c++) b += box(40 + c * 20, cy + 10, 19, 22, { fill: SHADES[Math.min(Math.min(c, 39 - c), 7)], rx: 2 });
  for (const c of [0, 7, 32, 39]) b += text(40 + c * 20 + 10, cy + 48, c, { size: 10, anchor: "middle", mono: true, fill: UI.quiet });
  b += rich(40, cy + 68, [["SHADES[min(column, 39 - column).min(7)]", UI.note], [t(": dark at the edges, white in the middle", ": dunkel an den Rändern, weiß in der Mitte"), UI.text]], { size: 12 });
  return card(860, cy + 90, t("A dot at a time", "Punkt für Punkt"), t("scroller.advance(1) in ten pictures: 7 dots with the register, the eighth by moving the characters.", "scroller.advance(1) in zehn Bildern: 7 Punkte mit dem Register, der achte durch Verschieben der Zeichen."), b);
}

export default { frame, steps };

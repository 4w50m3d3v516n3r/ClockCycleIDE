// The drawings of examples/effects/fld.
import { box, C64, card, line, note, picture, rich, steps, text, UI } from "../diagram-kit.mjs";

const LOGO = ["#### #   #  #### #####", "#  # #   # #       #  ", "#### #   #  ###    #  ", "# #  #   #     #   #  ", "#  #  ###  ####    #  "];
const COLORS = ["red", "orange", "yellow", "lightGreen", "cyan"].map((c) => C64[c]);
const HEIGHT = [0, 0, 1, 3, 5, 8, 11, 15, 19, 23, 28, 33, 38, 40, 38, 33, 28, 23, 19, 15, 11, 8, 5, 3, 1, 0, 0, 0, 0, 0, 0, 0];

/** The picture: the logo pushed down by the first gap, the rows below kept in place by the second. */
function gaps(t) {
  const s = 1.3;
  const p = picture({
    s,
    regions: [{ from: 0, to: 312, border: C64.black, background: C64.black }],
    paint: (y, sx) => {
      let b = `<g class="moving logo">`;
      LOGO.forEach((row, r) =>
        [...row].forEach((c, k) => {
          if (c === "#") b += box(sx(32 + (9 + k) * 8), y(51 + r * 8), sx(8) - sx(0) - 0.6, 8 * s - 0.6, { fill: COLORS[r] });
        }),
      );
      b += "</g>\n";
      for (const [row, len] of [[7, 36], [8, 37], [9, 33], [10, 34], [11, 34], [13, 35], [14, 29]]) b += line(sx(32 + 16), y(51 + 40 + row * 8 + 4), sx(32 + 16 + len * 8), y(51 + 40 + row * 8 + 4), { stroke: C64.lightGray, width: 5 * s, dash: "6 2" });
      return b;
    },
    marks: [
      { line: 51, parts: [["fx::fld(ROW_0, gap)", UI.note], [t(": gap 1, 0 to 40 lines", ": Lücke 1, 0 bis 40 Zeilen"), UI.text]] },
      { line: 91, parts: [["fx::fld(ROW_0 + gap + 40, 40 - gap)", UI.note], [t(": gap 2", ": Lücke 2"), UI.text]] },
      { line: 131, parts: [[t("row 5 and below: always here, 40 lines lower than without the gaps", "Zeile 5 und darunter: immer hier, 40 Zeilen tiefer als ohne die Lücken"), UI.good]] },
      { line: 251, parts: [["wait_line(251)", UI.good], [t(": the next gaps", ": die nächsten Lücken"), UI.text]] },
      { line: 258, at: 270, parts: [["scroll_y(258, 3)", UI.note], [t(": the scrolling put back", ": das Scrollen zurückgestellt"), UI.text]] },
    ],
    brackets: [{ from: 51, to: 131, label: "" }],
    ticks: [0, 311],
  });
  let b = p.body;
  b += text(40 + 300 + 66, p.y(111), t("gap 1 + logo (40 lines) + gap 2 = 80 lines", "Lücke 1 + Logo (40 Zeilen) + Lücke 2 = 80 Zeilen"), { size: 11.5, fill: UI.quiet });
  b += note(40, p.bottom + 16, 800, t(
    "The logo is in rows 0 to 4 of the screen's memory, and stays there. Gap 1 makes the VIC begin its rows later, so the logo is drawn\nlower; gap 2 is as big as the rest of 40 lines, so the rows below the logo begin at line 131 as always. Here the logo bounces as in\nthe program: the gap above it follows HEIGHT, 32 numbers, one in each picture.",
    "Das Logo steht in den Zeilen 0 bis 4 des Bildschirmspeichers und bleibt dort. Lücke 1 lässt den VIC seine Zeilen später beginnen,\nalso wird das Logo tiefer gezeichnet; Lücke 2 ist so groß wie der Rest von 40 Zeilen, also beginnen die Zeilen unter dem Logo wie\nimmer bei Zeile 131. Hier hüpft das Logo wie im Programm: Die Lücke darüber folgt HEIGHT, 32 Zahlen, eine in jedem Bild.",
  ), { color: UI.note, size: 12 });
  const css = p.css + `.logo{animation:bounce .64s steps(1,end) infinite}` + steps("bounce", HEIGHT.map((h) => `translateY(${h * s}px)`));
  return card(880, p.bottom + 90, t("Two gaps", "Zwei Lücken"), t("Lines of the picture: the logo moves, not a byte of it does.", "Zeilen des Bildes: Das Logo wandert, kein Byte davon."), b, css);
}

/** Line by line: when the VIC begins a row, and how the gap prevents it. */
function lines(t) {
  let b = "";
  const x0 = 40, y0 = 112, rh = 22;
  const gap = [51, 6];
  const last = gap[0] + gap[1] - 1;
  const cols = [0, 70, 150, 270, 400];
  const head = [t("line", "Zeile"), "line & 7", t("YSCROLL in the line", "YSCROLL in der Zeile"), t("a row begins?", "beginnt eine Zeile?"), ""];
  const table = (x, title, rows) => {
    let r = text(x, y0 - 30, title, { size: 12.5, weight: 600 });
    head.slice(0, 4).forEach((h, i) => (r += text(x + cols[i] * 0.85, y0 - 8, h, { size: 11, fill: UI.quiet })));
    rows.forEach(([l, ys, begins, hint], i) => {
      const y = y0 + i * rh;
      if (begins) r += box(x - 6, y - 4, 360, rh - 2, { fill: UI.good, opacity: 0.14, rx: 3 });
      r += text(x + cols[0] * 0.85, y + 12, l, { size: 12, mono: true });
      r += text(x + cols[1] * 0.85, y + 12, l & 7, { size: 12, mono: true, fill: UI.note });
      r += text(x + cols[2] * 0.85, y + 12, ys, { size: 12, mono: true, fill: hint ? UI.warning : UI.text });
      r += text(x + cols[3] * 0.85, y + 12, begins ? t("yes", "ja") : "", { size: 12, fill: UI.good, weight: 600 });
    });
    return r;
  };
  const normal = [];
  for (let l = 49; l <= 60; l++) normal.push([l, 3, (l & 7) === 3, false]);
  b += table(x0, t("Without FLD: YSCROLL is 3", "Ohne FLD: YSCROLL ist 3"), normal);
  const fld = [];
  let ys = 3;
  for (let l = 49; l <= 60; l++) {
    const inGap = l >= gap[0] && l <= last;
    const before = ys;
    if (inGap) ys = l === last ? (l + 1) & 7 : (l + 3) & 7;
    fld.push([l, inGap ? `${before} → ${ys}` : ys, (l & 7) === ys && (l & 7) === before, inGap]);
  }
  b += table(x0 + 420, t(`With a gap of ${gap[1]} lines at ${gap[0]}`, `Mit einer Lücke von ${gap[1]} Zeilen bei ${gap[0]}`), fld);
  b += note(x0, y0 + 12 * rh + 14, 800, t(
    "The VIC begins a row of text in a line whose lowest 3 bits are YSCROLL ($D011, bits 0 to 2), in lines 48 to 247: a bad line, in which it\nreads the row's 40 characters. In each line of the gap the SDK writes (line + 3) & 7, which fits neither this line nor the next two: no\nrow begins, the VIC draws empty lines. In the gap's last line it writes (line + 1) & 7: the next line fits, and the rows go on from\nthere, every 8 lines, with the changed YSCROLL. That is why the list puts it back to 3 at line 258.",
    "Der VIC beginnt eine Textzeile in einer Rasterzeile, deren unterste 3 Bits YSCROLL sind ($D011, Bits 0 bis 2), in den Zeilen 48 bis 247:\neine Bad Line, in der er die 40 Zeichen der Zeile liest. In jeder Zeile der Lücke schreibt das SDK (Zeile + 3) & 7, das weder zu dieser\nZeile noch zu den nächsten zwei passt: Keine Textzeile beginnt, der VIC zeichnet leere Zeilen. In der letzten Zeile der Lücke schreibt\nes (Zeile + 1) & 7: Die nächste Zeile passt, und die Textzeilen gehen von dort weiter, alle 8 Zeilen, mit dem geänderten YSCROLL.\nDarum stellt die Liste es bei Zeile 258 wieder auf 3.",
  ), { color: UI.warning, size: 12 });
  b += rich(x0, y0 + 12 * rh + 128, [["■ ", UI.good], [t("a row begins: the VIC reads 40 characters and draws their first line", "eine Textzeile beginnt: Der VIC liest 40 Zeichen und zeichnet ihre erste Zeile"), UI.text]], { size: 11.5 });
  return card(880, y0 + 12 * rh + 150, t("How a gap is made", "Wie eine Lücke entsteht"), t("Twelve lines around line 51, without and with FLD.", "Zwölf Zeilen um Zeile 51, ohne und mit FLD."), b);
}

export default { gaps, lines };

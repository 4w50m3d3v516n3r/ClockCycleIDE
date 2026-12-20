// The drawings of examples/basics/hello.
import { arrow, box, C64, card, code, hex, line, note, PALETTE, rich, screen, text, UI } from "../diagram-kit.mjs";

const NAMES = ["black", "white", "red", "cyan", "purple", "green", "blue", "yellow", "orange", "brown", "light red", "dark grey", "grey", "light green", "light blue", "light grey"];
const NAMEN = ["schwarz", "weiß", "rot", "türkis", "lila", "grün", "blau", "gelb", "orange", "braun", "hellrot", "dunkelgrau", "grau", "hellgrün", "hellblau", "hellgrau"];

/** The screen as the program fills it, and where one place is in memory. */
function places(t) {
  const marks = [{ c: 14, r: 1, text: "Hello, C64!" }, { c: 4, r: 23, text: "A key changes the border's colour" }];
  for (let n = 0; n < 16; n++) {
    const [c, r] = [2 + Math.floor(n / 8) * 19, 5 + (n % 8) * 2];
    marks.push({ c, r, w: 2, fill: PALETTE[n] }, { c: c + 3, r, text: `${n < 10 ? " " : ""}${n} ${NAMES[n]}`, color: C64.lightBlue });
  }
  marks.push({ c: 2, r: 5, w: 1, stroke: UI.warning });
  const x0 = 58, y0 = 104, cell = 10;
  let b = screen(x0, y0, { cell, marks });
  b += text(x0 + 200, y0 + 25 * cell + 40, t("40 columns × 25 rows = 1000 places", "40 Spalten × 25 Zeilen = 1000 Plätze"), { size: 12, fill: UI.quiet, anchor: "middle" });
  // Where place (2, 5) is.
  const px = 510;
  b += arrow(x0 + 2 * cell + 12, y0 + 5 * cell + 5, px - 8, 120, { stroke: UI.warning });
  b += rich(px, 116, [["screen::cell(2, 5)", UI.note], [" = 5 × 40 + 2 = ", UI.quiet], ["202", UI.warning]], { size: 12.5, mono: true });
  b += text(px, 136, t("row × 40 + column: the place's number", "Zeile × 40 + Spalte: die Nummer des Platzes"), { size: 12, fill: UI.quiet });
  const strip = (y, title, base, values, show) => {
    let s = text(px, y, title, { size: 12.5, fill: UI.text, weight: 600 });
    values.forEach((v, i) => {
      const hot = i === 2;
      s += box(px + i * 54, y + 10, 50, 34, { fill: hot ? "#3a3220" : UI.raised, stroke: hot ? UI.warning : UI.line, rx: 4 });
      s += show(v, px + i * 54, y + 10);
      s += text(px + i * 54 + 25, y + 58, hex(base + 200 + i), { size: 10, fill: hot ? UI.warning : UI.quiet, anchor: "middle", mono: true });
    });
    return s;
  };
  b += strip(176, t("Screen memory, from $0400: which character", "Bildschirmspeicher ab $0400: welches Zeichen"), 0x0400, [32, 32, 160, 160, 32], (v, x, y) => text(x + 25, y + 22, v, { size: 13, anchor: "middle", mono: true }));
  b += strip(266, t("Colour memory, from $D800: which colour", "Farbspeicher ab $D800: welche Farbe"), 0xd800, [1, 1, 0, 0, 1], (v, x, y) => box(x + 8, y + 8, 18, 18, { fill: PALETTE[v], stroke: UI.quiet }) + text(x + 31, y + 22, v, { size: 13, mono: true }));
  b += note(px, 340, 290, t("$0400 + 202 = $04CA holds 160, a full\nsquare; $D800 + 202 = $D8CA holds 0,\nblack. Together: a black square.", "$0400 + 202 = $04CA enthält 160, ein\nvolles Quadrat; $D800 + 202 = $D8CA\nenthält 0, Schwarz. Zusammen: ein\nschwarzes Quadrat."), { color: UI.warning });
  return card(830, 430, t("1000 places, each in two places of memory", "1000 Plätze, jeder an zwei Stellen im Speicher"), t("What a place shows is in screen memory, its colour in colour memory: the same number in both.", "Was ein Platz zeigt, steht im Bildschirmspeicher, seine Farbe im Farbspeicher: dieselbe Nummer in beiden."), b);
}

/** The 16 colours, and why the border goes from 15 back to 0. */
function colours(t) {
  let b = "";
  for (let n = 0; n < 16; n++) {
    const [x, y] = [40 + (n % 8) * 94, 84 + Math.floor(n / 8) * 78];
    b += box(x, y, 84, 40, { fill: PALETTE[n], stroke: UI.line, rx: 4 });
    b += text(x + 6, y + 15, n, { size: 12, mono: true, fill: [0, 2, 4, 6, 8, 9, 11, 12].includes(n) ? "#fff" : "#000", weight: 600 });
    b += text(x, y + 56, t(NAMES[n], NAMEN[n]), { size: 11.5, fill: UI.quiet });
  }
  b += text(40, 270, t("The border's next colour:", "Die nächste Farbe des Rahmens:"), { size: 12.5, weight: 600 });
  b += code(40, 280, "let next = vic::BORDER.read() as u8 + 1;\nvic::BORDER.write(Color::from_nibble(next));");
  const row = (y, label, bitsText, value, color) =>
    text(470, y, label, { size: 12, fill: UI.quiet }) + text(660, y, bitsText, { size: 13, mono: true, fill: color ?? UI.text }) + text(765, y, value, { size: 13, mono: true, fill: color ?? UI.text, anchor: "end" });
  b += row(282, t("light grey", "hellgrau"), "0000 1111", "15");
  b += row(302, "+ 1", "0001 0000", "16");
  b += line(470, 310, 768, 310, { stroke: UI.line });
  b += row(328, t("from_nibble: the lower 4 bits", "from_nibble: die unteren 4 Bits"), "0000 0000", "0", UI.good);
  b += note(40, 352, 705, t(
    "A colour has 4 bits, 0 to 15. Color::from_nibble keeps only the lower 4 bits of a number, as the VIC does with its\ncolour registers: 16 becomes 0, so after light grey comes black again. The VIC ignores bits 4 to 7 of $D020.",
    "Eine Farbe hat 4 Bits, 0 bis 15. Color::from_nibble behält nur die unteren 4 Bits einer Zahl, so wie der VIC bei\nseinen Farbregistern: Aus 16 wird 0, also kommt nach Hellgrau wieder Schwarz. Die Bits 4 bis 7 von $D020 übergeht der VIC.",
  ), { color: UI.good });
  return card(800, 412, t("The 16 colours", "Die 16 Farben"), t("Numbers 0 to 15, as the SDK's Color names them. The colour registers and the colour memory hold these numbers.", "Die Nummern 0 bis 15, wie das Color des SDK sie nennt. Die Farbregister und der Farbspeicher enthalten diese Nummern."), b);
}

export default { places, colours };

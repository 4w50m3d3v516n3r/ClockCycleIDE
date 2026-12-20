// The drawings of examples/effects/borders.
import { arrow, box, C64, card, line, note, picture, rich, steps, text, UI } from "../diagram-kit.mjs";

const COLORS = ["red", "orange", "yellow", "lightGreen", "cyan", "lightBlue", "purple", "lightRed"].map((c) => C64[c]);
const QUARTER = [0, 1, 2, 3, 5, 6, 7, 8, 8, 9, 10, 10, 11, 11, 12, 12];
const BOB = Array.from({ length: 64 }, (_, i) => (i < 16 ? 12 + QUARTER[i] : i < 32 ? 12 + QUARTER[31 - i] : i < 48 ? 12 - QUARTER[i - 32] : 12 - QUARTER[63 - i]));

/** The picture with its borders opened, and the balls in them, each twice. */
function opened(t) {
  const s = 1.25;
  const p = picture({
    s,
    w: 384 * s,
    regions: [{ from: 0, to: 312, border: C64.black, background: C64.black }],
    paint: (y, sx) => {
      // The side borders close from line 48 to 250: there the VIC switches them on as always.
      let b = box(sx(0), y(48), sx(32) - sx(0), y(251) - y(48), { fill: C64.blue }) + box(sx(352), y(48), sx(384) - sx(352), y(251) - y(48), { fill: C64.blue });
      for (const [row, len] of [[10, 30], [11, 31], [12, 32], [13, 25]]) b += line(sx(32 + 40), y(51 + row * 8 + 4), sx(32 + 40 + len * 8), y(51 + row * 8 + 4), { stroke: C64.lightBlue, width: 5 * s, dash: "6 2" });
      // Each ball: X from its place in the program (2 dots a picture, 50 apart), Y from BOB; drawn at line Y + 1
      // and again at Y + 1 + 256. Sprite X 24 is the text's left edge, dot 32 of the picture.
      b += `<clipPath id="pic"><rect x="${sx(0)}" y="${y(16)}" width="${sx(384) - sx(0)}" height="${y(312) - y(16)}"/></clipPath><g clip-path="url(#pic)">`;
      COLORS.forEach((c, k) => {
        const ball = (l) => `<circle cx="${sx(8 + 12)}" cy="${y(l + 1 + 10)}" r="${8 * s}" fill="${c}"/>`;
        b += `<g class="moving across" style="animation-delay:${-k * 0.5}s"><g class="moving bob" style="animation-delay:${-k * 0.16}s">${ball(0)}${ball(256)}</g></g>`;
      });
      return b + "</g>\n";
    },
    marks: [
      { line: 13, at: 20, parts: [[t("a ball at Y 12: drawn from line 13 ...", "ein Ball bei Y 12: gezeichnet ab Zeile 13 ..."), UI.text]] },
      { line: 48, at: 46, parts: [[t("the side borders close: the VIC's usual work", "die seitlichen Rahmen schließen sich: die übliche Arbeit des VIC"), UI.text]] },
      { line: 100, parts: [["wait_line(100)", UI.good], [t(": the balls' places", ": die Plätze der Bälle"), UI.text]] },
      { line: 241, at: 236, parts: [[t("the interrupt: it gets ready", "der Interrupt: Er macht sich bereit"), UI.note]] },
      { line: 251, at: 250, parts: [[t("no border, sides open in each line", "kein Rahmen, Seiten offen in jeder Zeile"), UI.note]] },
      { line: 269, parts: [[t("... and again from line 269 = 13 + 256", "... und wieder ab Zeile 269 = 13 + 256"), UI.text]] },
    ],
    brackets: [],
    ticks: [0, 311],
    beam: false,
  });
  let b = p.body;
  b += note(40, p.bottom + 16, 840, t(
    "Black is open border: the VIC shows the background colour there, and sprites. The blue is what is left of the side borders, from line 48 to 250:\nthe trick opens them only from line 251 for 109 lines, to line 47 of the next picture. A sprite's Y has 8 bits, 0 to 255, and the picture has 312 lines:\nthe VIC draws a sprite when the line's lowest 8 bits are its Y, so twice in a picture, at Y + 1 and Y + 257.",
    "Schwarz ist offener Rahmen: Der VIC zeigt dort die Hintergrundfarbe und Sprites. Das Blau ist, was von den seitlichen Rahmen bleibt, Zeile 48 bis 250:\nDer Trick öffnet sie nur ab Zeile 251 für 109 Zeilen, bis Zeile 47 des nächsten Bildes. Das Y eines Sprites hat 8 Bits, 0 bis 255, und das Bild\nhat 312 Zeilen: Der VIC zeichnet ein Sprite, wenn die untersten 8 Bits der Zeile sein Y sind, also zweimal pro Bild, bei Y + 1 und Y + 257.",
  ), { color: UI.note, size: 12 });
  const css =
    `.across{animation:across 4s linear infinite}@keyframes across{from{transform:translateX(0)}to{transform:translateX(${400 * s}px)}}` +
    `.bob{animation:bob 1.28s steps(1,end) infinite}` +
    steps("bob", BOB.map((v) => `translateY(${v * s}px)`));
  return card(1000, p.bottom + 90, t("Sprites where there is no screen", "Sprites, wo kein Bildschirm ist"), t("The whole picture as VICE shows it, lines 16 to 287, and below it to 311.", "Das ganze Bild, wie VICE es zeigt, Zeilen 16 bis 287, und darunter bis 311."), b, css);
}

/** The two switches the VIC forgets: the upper and lower border at line 247 or 251, the sides at X 335 or 344. */
function tricks(t) {
  let b = "";
  // Upper and lower border: nine lines, two rows.
  const x0 = 200, y0 = 116, cw = 66, lines = [245, 246, 247, 248, 249, 250, 251, 252, 253];
  b += text(40, y0 - 30, t("1. Upper and lower border: line by line", "1. Oberer und unterer Rahmen: Zeile für Zeile"), { size: 13.5, weight: 600 });
  lines.forEach((l, i) => (b += text(x0 + i * cw + cw / 2, y0 - 6, l, { size: 12, anchor: "middle", mono: true, fill: UI.quiet })));
  const row = (y, title, rsel, border, checks) => {
    let r = text(40, y + 17, title, { size: 12.5, weight: 600 });
    r += text(40, y + 40, t("rows ($D011 bit 3)", "Zeilen ($D011 Bit 3)"), { size: 11, fill: UI.quiet });
    r += text(40, y + 66, t("the border", "der Rahmen"), { size: 11, fill: UI.quiet });
    lines.forEach((l, i) => {
      const x = x0 + i * cw;
      r += box(x + 1, y + 26, cw - 2, 20, { fill: rsel[i] === 24 ? UI.warning : UI.raised, opacity: rsel[i] === 24 ? 0.3 : 1, rx: 2 });
      r += text(x + cw / 2, y + 40, rsel[i], { size: 12, anchor: "middle", mono: true, fill: rsel[i] === 24 ? UI.warning : UI.text });
      r += box(x + 1, y + 52, cw - 2, 20, { fill: border[i] ? C64.blue : C64.black, stroke: UI.line, rx: 2 });
    });
    for (const [l, ok, label] of checks) {
      const x = x0 + lines.indexOf(l) * cw + cw / 2;
      r += text(x, y + 92, label, { size: 11, anchor: "middle", fill: ok ? UI.good : UI.quiet });
    }
    return r;
  };
  b += row(y0, t("Usually", "Sonst"), lines.map(() => 25), lines.map((l) => l >= 251), [
    [247, false, t("24 rows? no", "24 Zeilen? nein")],
    [251, true, t("25 rows? yes: on", "25 Zeilen? ja: an")],
  ]);
  b += row(y0 + 112, t("The trick", "Der Trick"), lines.map((l) => (l >= 249 && l <= 251 ? 24 : 25)), lines.map(() => false), [
    [247, false, t("24 rows? no", "24 Zeilen? nein")],
    [251, false, t("25 rows? no", "25 Zeilen? nein")],
  ]);
  b += note(40, y0 + 222, 840, t(
    "The VIC switches the border on where the text ends: at line 251 with 25 rows, at line 247 with 24 rows. It looks at the setting of that moment. The SDK\nswitches to 24 rows at the end of line 248 and back to 25 at line 252: at 247 it was still 25, at 251 it is 24. Neither fits, and nothing switches\nthe border on until the text of the next picture begins, at line 51.",
    "Der VIC schaltet den Rahmen dort ein, wo der Text endet: bei Zeile 251 mit 25 Textzeilen, bei Zeile 247 mit 24. Er schaut auf die Einstellung in diesem\nAugenblick. Das SDK schaltet am Ende von Zeile 248 auf 24 Textzeilen und bei Zeile 252 zurück auf 25: Bei 247 war es noch 25, bei 251 ist es 24.\nKeins passt, und nichts schaltet den Rahmen ein, bis der Text des nächsten Bildes beginnt, bei Zeile 51.",
  ), { color: UI.note, size: 12 });

  // The sides: the end of one line, in dots.
  const y1 = y0 + 344, sx = (x) => 200 + (x - 300) * 9;
  b += text(40, y1 - 30, t("2. The sides: dot by dot, in each line from 251 on", "2. Die Seiten: Punkt für Punkt, in jeder Zeile ab 251"), { size: 13.5, weight: 600 });
  const band = (y, title, edge, open) => {
    let r = text(40, y + 17, title, { size: 12.5, weight: 600 });
    r += box(sx(300), y, sx(edge) - sx(300), 26, { fill: C64.black, stroke: UI.line });
    r += box(sx(edge), y, sx(372) - sx(edge), 26, { fill: open ? C64.black : C64.blue, stroke: UI.line });
    r += text(sx(320), y + 17, t("text", "Text"), { size: 11.5, fill: UI.quiet, anchor: "middle" });
    if (!open) r += text((sx(edge) + sx(372)) / 2, y + 17, t("border", "Rahmen"), { size: 11.5, fill: "#fff", anchor: "middle" });
    else r += text((sx(edge) + sx(372)) / 2, y + 17, t("open: sprites, background", "offen: Sprites, Hintergrund"), { size: 11.5, fill: UI.good, anchor: "middle" });
    return r;
  };
  const marksX = (y) => {
    let r = "";
    for (const [x, label] of [[335, t("X 335: the end with 38 columns", "X 335: das Ende bei 38 Spalten")], [344, t("X 344: with 40 columns", "X 344: bei 40 Spalten")]]) {
      r += line(sx(x), y - 6, sx(x), y + 32, { stroke: UI.warning, dash: "3 2" });
    }
    return r;
  };
  b += band(y1, t("40 columns", "40 Spalten"), 344, false) + marksX(y1);
  b += band(y1 + 46, t("38 columns", "38 Spalten"), 335, false) + marksX(y1 + 46);
  b += band(y1 + 92, t("The trick", "Der Trick"), 344, true) + marksX(y1 + 92);
  b += text(sx(335), y1 - 12, "X 335", { size: 11, anchor: "middle", mono: true, fill: UI.warning });
  b += text(sx(344), y1 - 12, "X 344", { size: 11, anchor: "middle", mono: true, fill: UI.warning });
  b += arrow(sx(339.5), y1 + 152, sx(339.5), y1 + 122, { stroke: UI.good });
  b += rich(sx(339.5) - 120, y1 + 168, [[t("here: 38 columns, then 40 again", "hier: 38 Spalten, dann wieder 40"), UI.good]], { size: 12 });
  for (let x = 300; x <= 370; x += 10) b += text(sx(x), y1 + 140, x, { size: 10, anchor: "middle", mono: true, fill: UI.quiet });
  b += note(40, y1 + 190, 840, t(
    "The beam draws a line from left to right. The VIC switches the side border on where the text ends: at X 344 with 40 columns, at X 335 with 38. In the\nsame cycle of every line (cycle 55, with the stable timer) the SDK switches to 38 columns while the beam is between the two: 335 has passed with 40\ncolumns, at 344 it is 38. Nothing switches the border on, and the line stays open to its end. Then 40 columns again, for the next line.",
    "Der Strahl zeichnet eine Zeile von links nach rechts. Der VIC schaltet den seitlichen Rahmen dort ein, wo der Text endet: bei X 344 mit 40 Spalten, bei X 335\nmit 38. Im selben Zyklus jeder Zeile (Zyklus 55, mit dem stabilen Timer) schaltet das SDK auf 38 Spalten, während der Strahl zwischen beiden ist: 335 ist\nmit 40 Spalten vorbei, bei 344 sind es 38. Nichts schaltet den Rahmen ein, und die Zeile bleibt bis zu ihrem Ende offen. Dann wieder 40 Spalten, für die nächste.",
  ), { color: UI.note, size: 12 });
  return card(920, y1 + 270, t("What the VIC forgets", "Was der VIC vergisst"), t("Two switches that the VIC throws only if a setting fits at one moment.", "Zwei Schalter, die der VIC nur umlegt, wenn eine Einstellung in einem Augenblick passt."), b);
}

export default { opened, tricks };

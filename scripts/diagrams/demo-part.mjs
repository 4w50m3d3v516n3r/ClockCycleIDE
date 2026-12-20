// The drawings of examples/effects/demo-part.
import { box, C64, card, line, note, picture, rich, steps, text, tick, UI } from "../diagram-kit.mjs";

const c = (names) => names.map((n) => C64[n]);
const GOLD = c(["brown", "brown", "orange", "orange", "yellow", "yellow", "white", "yellow", "yellow", "orange", "orange", "brown", "brown"]);
const SEA = c(["blue", "blue", "lightBlue", "lightBlue", "cyan", "cyan", "white", "cyan", "cyan", "lightBlue", "lightBlue", "blue", "blue"]);
const RUN = c(["blue", "lightBlue", "cyan", "white", "cyan", "lightBlue", "blue", "purple", "lightRed", "orange", "yellow", "white", "yellow", "orange", "lightRed", "purple"]);
const SWING = [
  0, 0, 0, 1, 1, 2, 3, 4, 5, 7, 8, 10, 11, 13, 14, 16, 18, 20, 22, 23, 25, 26, 28, 29, 31, 32, 33, 34, 35, 35, 36, 36,
  36, 36, 36, 35, 35, 34, 33, 32, 31, 29, 28, 26, 25, 23, 22, 20, 18, 16, 14, 13, 11, 10, 8, 7, 5, 4, 3, 2, 1, 1, 0, 0,
];
const LOGO = ["#### #  #  ### #####    ##  #  #", "#  # #  # #      #     #    #  #", "#### #  #  ##    #     ###  ####", "# #  #  #    #   #     #  #    #", "#  #  ##  ###    #      ##     #"];
const [GOLD_TOP, SEA_BOTTOM, ROW] = [110, 205, 23];
const ROW_LINE = 51 + ROW * 8;

/** A bar of one colour per line, across the whole picture. */
const bar = (y, sx, s, top, colors) => colors.map((col, i) => box(sx(0), y(top + i), sx(384) - sx(0), s + 0.3, { fill: col })).join("");

/** The whole picture: what is drawn where, and who draws it. */
function frame(t) {
  const s = 1.35;
  const p = picture({
    s,
    regions: [{ from: 0, to: 312, border: C64.black, background: C64.black }],
    paint: (y, sx) => {
      let b = "";
      LOGO.forEach((r, row) =>
        [...r].forEach((ch, k) => {
          // Column k shows RUN[(k + time / 2) % 16]: k colours ahead, 2 pictures (0.04 s) each.
          if (ch === "#") b += `<rect x="${sx(32 + (4 + k) * 8)}" y="${y(51 + (2 + row) * 8)}" width="${sx(8) - sx(0) - 0.6}" height="${8 * s - 0.6}" fill="${RUN[k % 16]}" class="run" style="animation-delay:${(-k * 0.04).toFixed(2)}s"/>`;
        }),
      );
      b += `<g class="moving gold">${bar(y, sx, s, GOLD_TOP, GOLD)}</g><g class="moving sea">${bar(y, sx, s, SEA_BOTTOM, SEA)}</g>`;
      b += `<g class="moving slide">${line(sx(32 + 24), y(ROW_LINE + 4), sx(352 - 24), y(ROW_LINE + 4), { stroke: "#fff", width: 6 * s, dash: `${6 * s} ${2 * s}` })}</g>`;
      return b;
    },
    marks: [
      { line: 67, at: 80, parts: [[t("the logo, rows 2 to 6: colours from the colour RAM", "das Logo, Zeilen 2 bis 6: Farben aus dem Farb-RAM"), UI.text]] },
      { line: GOLD_TOP, at: 112, parts: [["copper::bar(GOLD_TOP + s, &GOLD)", UI.note], [t(": 110 to 146", ": 110 bis 146"), UI.text]] },
      { line: SEA_BOTTOM, at: 196, parts: [["copper::bar(SEA_BOTTOM - s, &SEA)", UI.note], [t(": 205 up to 169", ": 205 hinauf bis 169"), UI.text]] },
      { line: ROW_LINE - 2, at: 226, parts: [["scroll_x", UI.note], [t(" at 233 and 245: row 23, the scroller, moves alone", " bei 233 und 245: Zeile 23, der Scroller, bewegt sich allein"), UI.text]] },
      { line: ROW_LINE + 16, at: 258, parts: [["wait_line(ROW_LINE + 16)", UI.good], [t(": the main program", ": das Hauptprogramm"), UI.text]] },
    ],
    ticks: [0, 311],
  });
  let b = p.body;
  b += note(40, p.bottom + 16, 860, t(
    "Three things share each picture. The copper list draws the two bars and switches the scroller's fine scrolling on and off. The main program waits\nfor line 251, below everything, and prepares the next picture: the bars' lines from SWING, the scroller's next 2 dots, and the colours of the logo's 63 blocks.\nThe music plays in its own interrupt, 50 times a second, beside them; you don't see it here.",
    "Drei Dinge teilen sich jedes Bild. Die Copper-Liste zeichnet die zwei Balken und schaltet das feine Scrollen des Scrollers ein und aus. Das Hauptprogramm\nwartet auf Zeile 251, unter allem, und bereitet das nächste Bild vor: die Zeilen der Balken aus SWING, die nächsten 2 Punkte des Scrollers und die Farben\nder 63 Blöcke des Logos. Die Musik spielt in ihrem eigenen Interrupt, 50-mal pro Sekunde, daneben; man sieht sie hier nicht.",
  ), { color: UI.note, size: 12 });
  const css =
    p.css +
    `.gold{animation:gold 1.28s steps(1,end) infinite}.sea{animation:sea 1.28s steps(1,end) infinite}.run{animation:run .64s steps(1,end) infinite}` +
    `.slide{animation:slide .08s steps(4,end) infinite}@keyframes slide{from{transform:translateX(0)}to{transform:translateX(${-8 * s}px)}}` +
    steps("gold", SWING.map((v) => `translateY(${v * s}px)`)) +
    steps("sea", SWING.map((v) => `translateY(${-v * s}px)`)) +
    steps("run", RUN, "fill");
  return card(900, p.bottom + 90, t("Everything at once", "Alles auf einmal"), t("The whole picture, lines 0 to 311: the logo, two bars, the scroller, and the main program below them.", "Das ganze Bild, Zeilen 0 bis 311: das Logo, zwei Balken, der Scroller, und das Hauptprogramm darunter."), b, css);
}

/** The bars' lines in all 64 pictures of SWING: they come close, never closer than the copper allows. */
function swing(t) {
  let b = "";
  const x0 = 110, y0 = 90, pw = 11, s = 2.2, [l0, l1] = [100, 250];
  const y = (l) => y0 + (l - l0) * s;
  b += box(x0, y(l0), 64 * pw, (l1 - l0) * s, { fill: UI.raised, rx: 3 });
  SWING.forEach((v, i) => {
    const x = x0 + i * pw;
    GOLD.forEach((col, k) => (b += box(x, y(GOLD_TOP + v + k), pw - 1, s, { fill: col })));
    SEA.forEach((col, k) => (b += box(x, y(SEA_BOTTOM - v + k), pw - 1, s, { fill: col })));
  });
  // The scroller's two entries.
  for (const [l, label] of [[ROW_LINE - 2, "scroll_x(233, …)"], [ROW_LINE + 10, "scroll_x(245, 0)"]]) {
    b += line(x0, y(l), x0 + 64 * pw, y(l), { stroke: UI.note, width: 1.5 });
    b += text(x0 + 64 * pw + 8, y(l) + 4, label, { size: 11.5, mono: true, fill: UI.note });
  }
  // The narrowest place, picture 30 to 34: s = 36.
  const nx = x0 + 32 * pw + pw / 2;
  b += line(nx, y(GOLD_TOP + 36 + 13), nx, y(SEA_BOTTOM - 36), { stroke: UI.warning, width: 2 });
  b += text(nx + 10, y(163) + 4, t("10 lines: as close as the copper allows", "10 Zeilen: so nah, wie der Copper erlaubt"), { size: 12, fill: UI.warning, weight: 600 });
  const gx = x0 + 2 * pw;
  b += line(gx, y(SEA_BOTTOM + 13), gx, y(ROW_LINE - 2), { stroke: UI.good, width: 2 });
  b += text(gx + 8, y(225) + 4, t("15 lines before the scroller's entry", "15 Zeilen vor dem Eintrag des Scrollers"), { size: 12, fill: UI.good });
  // Ruler and pictures.
  b += line(x0 - 10, y(l0), x0 - 10, y(l1), { stroke: UI.line });
  for (const l of [110, 123, 146, 159, 169, 205, 218, 233, 245]) b += tick(x0 - 10, y(l), l);
  for (const i of [0, 16, 32, 48, 63]) b += text(x0 + i * pw + pw / 2, y(l1) + 16, i, { size: 10.5, anchor: "middle", mono: true, fill: UI.quiet });
  b += text(x0 + 32 * pw, y(l1) + 34, t("picture: time % 64", "Bild: time % 64"), { size: 11.5, anchor: "middle", fill: UI.quiet });
  b += rich(40, y(l1) + 62, [["GOLD_TOP + s", UI.warning], ["   ", UI.text], ["SEA_BOTTOM - s", UI.note], [t("   with s = SWING[time % 64], 0 to 36: the bars move towards each other and apart.", "   mit s = SWING[time % 64], 0 bis 36: Die Balken bewegen sich aufeinander zu und auseinander."), UI.text]], { size: 12 });
  b += note(40, y(l1) + 80, 880, t(
    "The copper's rule: its entries in the order of their lines, and at least 10 lines before a bar, counted from the end of the entry before it (Copper::new checks\nit while the program is compiled, set() while it runs). A bar is 13 lines here. The gold bar's lowest end is 146 + 12 = 158, the sea bar's highest start 169:\n10 lines between, from line 159 to 168. A larger SWING, and set() would stop the program with a message.",
    "Die Regel des Coppers: seine Einträge in der Reihenfolge ihrer Zeilen, und mindestens 10 Zeilen vor einem Balken, gezählt vom Ende des Eintrags davor\n(Copper::new prüft das, während das Programm übersetzt wird, set() während es läuft). Ein Balken ist hier 13 Zeilen hoch. Das tiefste Ende des goldenen ist\n146 + 12 = 158, der höchste Anfang des blauen 169: 10 Zeilen dazwischen, Zeile 159 bis 168. Ein größeres SWING, und set() hielte das Programm mit einer Meldung an.",
  ), { color: UI.note, size: 12 });
  return card(960, y(l1) + 170, t("Two bars that never meet", "Zwei Balken, die sich nie treffen"), t("Lines 100 to 250 in each of the 64 pictures of SWING, one column per picture.", "Zeilen 100 bis 250 in jedem der 64 Bilder von SWING, eine Spalte pro Bild."), b);
}

export default { frame, swing };

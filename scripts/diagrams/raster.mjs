// The drawings of examples/basics/raster.
import { box, C64, card, cycles, line, note, picture, steps, text, UI } from "../diagram-kit.mjs";

const [MIDDLE, BOTTOM, LAST] = [51 + 7 * 8, 51 + 18 * 8, 295];
const GOLD_AT = MIDDLE + 14;
const ICE_AT = GOLD_AT + 13 + 14;
const SWING = [0, 0, 1, 2, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 22, 23, 24, 23, 22, 21, 19, 17, 15, 13, 11, 9, 7, 5, 3, 2, 1, 0];
const GOLD = ["brown", "brown", "orange", "orange", "yellow", "yellow", "white", "yellow", "yellow", "orange", "orange", "brown", "brown"].map((c) => C64[c]);
const ICE = ["blue", "blue", "lightBlue", "lightBlue", "cyan", "cyan", "white", "cyan", "cyan", "lightBlue", "lightBlue", "blue", "blue"].map((c) => C64[c]);

/** The picture in three parts, the bars swinging, and the list's five entries. */
function zones(t) {
  const s = 1.3;
  const text_rows = [[1, C64.white], [3, C64.white], [4, C64.white], [5, C64.white], [6, C64.white], [18, C64.lightGray], [19, C64.lightGray], [20, C64.lightGray], [21, C64.lightGray], [22, C64.lightGray]];
  const p = picture({
    s,
    regions: [
      { from: 0, to: MIDDLE, border: C64.lightBlue, background: C64.blue },
      { from: MIDDLE, to: BOTTOM, border: C64.black, background: C64.black },
      { from: BOTTOM, to: LAST, border: C64.darkGray, background: C64.black },
      { from: LAST, to: 312, border: C64.lightBlue, background: C64.blue },
    ],
    paint: (y, sx) => {
      let b = "";
      for (const [row, c] of text_rows) b += line(sx(40), y(51 + row * 8 + 4), sx(40 + 8 * (row === 1 ? 25 : 35)), y(51 + row * 8 + 4), { stroke: c, width: 5 * s, dash: "6 2" });
      for (const [at, colors, cls] of [[GOLD_AT, GOLD, "gold"], [ICE_AT, ICE, "ice"]]) {
        b += `<g class="moving ${cls}">${colors.map((c, i) => box(40, y(at + i), 300, s + 0.3, { fill: c })).join("")}</g>\n`;
      }
      return b;
    },
    marks: [
      { line: MIDDLE, parts: [["border_and_background(MIDDLE, Black, Black)", UI.note]] },
      { line: GOLD_AT, parts: [["bar(GOLD_AT + swing, &GOLD)", UI.note]] },
      { line: ICE_AT, parts: [["bar(ICE_AT + swing, &ICE)", UI.note]] },
      { line: BOTTOM, parts: [["border_and_background(BOTTOM, DarkGray, Black)", UI.note]] },
      { line: BOTTOM + 8, at: BOTTOM + 16, parts: [["wait_line(BOTTOM + 8)", UI.good], [t(": the loop moves the bars", ": die Schleife bewegt die Balken"), UI.text]] },
      { line: LAST, parts: [["border_and_background(LAST, LightBlue, Blue)", UI.note]] },
    ],
    brackets: [{ from: 0, to: 51, label: "" }],
    ticks: [0, 51, 251, 311],
  });
  let b = p.body;
  const lx = 40 + 300 + 62;
  b += text(lx, p.y(30), t("the top part: start() set these colours", "der obere Teil: start() hat diese Farben gesetzt"), { size: 12, fill: UI.quiet });
  b += text(lx, p.y(GOLD_AT + 6) + 13, t("(at the top of its swing; it goes 24 lines lower)", "(oben in seinem Schwung; er geht 24 Zeilen tiefer)"), { size: 11.5, fill: UI.quiet });
  b += text(lx, p.y(LAST) + 17, t("the next picture begins as the top part", "das nächste Bild beginnt wie der obere Teil"), { size: 11.5, fill: UI.quiet });
  b += note(40, p.bottom + 16, 760, t(
    "Every colour change is an entry of the copper list ZONES, at its line, in every picture. The main loop only moves the two\nbars: once per picture, below them, after vic::wait_line(BOTTOM + 8).",
    "Jeder Farbwechsel ist ein Eintrag der Copper-Liste ZONES, bei seiner Zeile, in jedem Bild. Die Hauptschleife bewegt nur die\nzwei Balken: einmal je Bild, unter ihnen, nach vic::wait_line(BOTTOM + 8).",
  ), { color: UI.note, size: 12 });
  const moves = SWING.map((v) => `translateY(${v * s}px)`);
  const css = p.css + `.gold,.ice{animation:swing 1.28s steps(1,end) infinite}` + steps("swing", moves);
  return card(840, p.bottom + 76, t("One screen, three parts", "Ein Bildschirm, drei Teile"), t("Lines of the picture, top to bottom: where each part begins, and where the bars swing.", "Zeilen des Bildes von oben nach unten: wo jeder Teil beginnt und wo die Balken schwingen."), b, css);
}

/** The swing, and why the bars always keep the list's rules. */
function swing(t) {
  let b = "";
  const x0 = 60, base = 160, k = 3.4, c = 12;
  SWING.forEach((v, i) => (b += box(x0 + i * c + 1, base - v * k, c - 3, Math.max(v * k, 1.5), { fill: UI.warning, rx: 1 })));
  b += line(x0, base, x0 + 32 * c, base, { stroke: UI.line });
  for (const v of [0, 12, 24]) b += text(x0 - 8, base - v * k + 4, v, { size: 10, fill: UI.quiet, anchor: "end", mono: true });
  b += text(x0, 82, t("SWING: 32 numbers, lines below the top of the swing", "SWING: 32 Zahlen, Zeilen unter dem oberen Ende"), { size: 12, fill: UI.quiet });
  b += text(x0, base + 20, t("slow at the ends (0, 0, 1, 2 … 23, 24, 23), fast in the middle (steps of 2)", "langsam an den Enden (0, 0, 1, 2 … 23, 24, 23), schnell in der Mitte (Schritte von 2)"), { size: 11.5, fill: UI.quiet });
  // Both ends of the swing against the rules.
  const ax = 60, s = 4.6, from = 100;
  const X = (l) => ax + (l - from) * s;
  const row = (y, sw, title) => {
    let r = text(ax, y - 30, title, { size: 12.5 });
    const items = [[MIDDLE, 1, "MIDDLE", C64.lightGray], [GOLD_AT + sw, 13, "GOLD", UI.warning], [ICE_AT + sw, 13, "ICE", C64.cyan], [BOTTOM, 1, "BOTTOM", C64.lightGray]];
    for (const [at, len, name, color] of items) {
      if (len > 1) r += box(X(at - 10), y - 20, 10 * s, 18, { fill: "#ffffff10", dash: "3 2", stroke: UI.quiet });
      r += box(X(at), y - 20, Math.max(len * s, 3), 18, { fill: color, rx: 2 });
      r += text(X(at) + (len > 1 ? 4 : -4), y - 7, name, { size: 10.5, fill: len > 1 ? "#000" : UI.text, mono: true, anchor: len > 1 ? undefined : "end" });
    }
    r += line(X(from), y, X(200), y, { stroke: UI.line });
    for (let l = from; l <= 200; l += 10) r += line(X(l), y, X(l), y + 4, { stroke: UI.line }) + (l % 20 === 0 ? text(X(l), y + 15, l, { size: 10, fill: UI.quiet, anchor: "middle", mono: true }) : "");
    r += text(X(200) + 14, y - 6, "✓", { size: 18, fill: UI.good, weight: 700 });
    return r;
  };
  b += row(250, 0, t("swing = 0: the bars at their highest", "swing = 0: die Balken ganz oben"));
  b += row(330, 24, t("swing = 24: the bars at their lowest", "swing = 24: die Balken ganz unten"));
  b += note(60, 362, 560, t(
    "The two bars move together, so the 14 lines between them never change.\nAt the top 13 lines lie between MIDDLE and the gold bar, at the bottom\n10 between the ice bar's end (184) and BOTTOM (195): the rules hold\nat both ends, and so everywhere between.",
    "Die beiden Balken bewegen sich zusammen, also ändern sich die 14 Zeilen\nzwischen ihnen nie. Oben liegen 13 Zeilen zwischen MIDDLE und dem\ngoldenen Balken, unten 10 zwischen dem Ende des Eisbalkens (184) und\nBOTTOM (195): Die Regeln gelten an beiden Enden, also überall dazwischen.",
  ), { color: UI.good, size: 12 });
  return card(660, 456, t("The swing and the rules", "Der Schwung und die Regeln"), t("Each bar needs 10 free lines before it; other entries 8 after the one before.", "Jeder Balken braucht 10 freie Zeilen davor; andere Einträge 8 nach dem vorigen."), b);
}

/** Why the bars stand still: the change comes in the same cycle of the line in every picture. */
function stable(t) {
  let b = "";
  const x0 = 200, w = 504;
  const rows = (y, title, at, ok) => {
    let r = text(40, y - 12, title, { size: 12.5, weight: 600, fill: ok ? UI.good : UI.bad });
    at.forEach((c, i) => {
      const yy = y + i * 36;
      r += text(x0 - 12, yy + 17, `${t("picture", "Bild")} ${i + 1}`, { size: 11.5, fill: UI.quiet, anchor: "end" });
      r += cycles(x0, yy, w, { h: 24, label: i === at.length - 1, marks: [{ from: 0, to: c, color: C64.blue }, { from: c, to: 63, color: C64.orange }] });
    });
    return r;
  };
  b += rows(100, t("An interrupt alone: up to 7 cycles late, differently each time", "Ein Interrupt allein: bis zu 7 Takte zu spät, jedes Mal anders"), [10, 14, 8, 15], false);
  b += rows(290, t("With the SDK's stable start: the same cycle in every picture", "Mit dem stabilen Start des SDK: in jedem Bild derselbe Takt"), [2, 2, 2, 2], true);
  b += text(x0 + w / 2, 458, t("cycles of one line: 63, each 8 dots of the picture wide", "Takte einer Zeile: 63, jeder 8 Punkte des Bildes breit"), { size: 11.5, fill: UI.quiet, anchor: "middle" });
  b += note(40, 474, 664, t(
    "The processor finishes the instruction it is in before it takes an interrupt: 2 to 7 cycles. One cycle is 8 dots, so the\nedge of a colour would jump by up to 56 dots, a little differently in every picture. The SDK's c64-irq measures how late\nit is with a CIA timer and waits for the rest: the colour changes in cycle 2 of its line, every time, on every C64.",
    "Der Prozessor beendet den Befehl, in dem er ist, bevor er einen Interrupt annimmt: 2 bis 7 Takte. Ein Takt sind 8 Punkte,\nalso spränge die Kante einer Farbe um bis zu 56 Punkte, in jedem Bild etwas anders. c64-irq des SDK misst mit einem\nTimer der CIA, wie spät es ist, und wartet den Rest ab: Die Farbe wechselt in Takt 2 ihrer Zeile, jedes Mal, auf jedem C64.",
  ), { color: UI.warning, size: 12 });
  return card(744, 560, t("Standing still to the dot", "Stillstehen auf den Punkt"), t("Where in a line the colour changes: blue before, orange after.", "Wo in einer Zeile die Farbe wechselt: Blau davor, Orange danach."), b);
}

export default { zones, swing, stable };

// The drawings of examples/effects/demo: the show on the music's clock, after the SDK's demo::run, and the bars with
// their fade, as the program's GRADIENT, RAINBOW and the SDK's demo::darker make them.
import { box, C64, card, line, note, picture, rich, text, UI } from "../diagram-kit.mjs";

/** The SDK's `demo::darker`: one step towards black, at most 4. */
const DARKER = {
  white: "lightGray", lightGray: "gray", gray: "darkGray", yellow: "orange", lightGreen: "green", cyan: "lightBlue", lightBlue: "blue",
  lightRed: "red", purple: "blue", orange: "brown", red: "brown", green: "darkGray", black: "black", blue: "black", brown: "black", darkGray: "black",
};
const dim = (c, n) => (n === 0 ? c : dim(DARKER[c], n - 1));

const GRADIENT = ["blue", "blue", "lightBlue", "cyan", "white", "cyan", "lightBlue", "purple", "red", "orange", "yellow", "white", "yellow", "orange", "red", "purple"];
const RAINBOW = ["red", "orange", "yellow", "lightGreen", "cyan", "lightBlue", "purple", "lightRed"];

/** The three parts on the music's clock: what shows, what the main program does, which raster table runs. */
function show(t) {
  let b = "";
  const px = (s) => 190 + s * 32, y0 = 104;
  const lane = (y, title, sub) => text(40, y + 15, title, { size: 12.5, weight: 600 }) + text(40, y + 31, sub, { size: 11, fill: UI.quiet });
  // The clock: seconds below, the tune's moments above.
  b += line(px(0), y0 + 18, px(24), y0 + 18, { stroke: UI.line });
  for (let s = 0; s <= 24; s += 2) {
    b += line(px(s), y0 + 14, px(s), y0 + 22, { stroke: UI.line });
    b += text(px(s), y0 + 8, 50 * s, { size: 10.5, anchor: "middle", mono: true, fill: UI.quiet });
    b += text(px(s), y0 + 36, `${s} s`, { size: 10.5, anchor: "middle", fill: UI.quiet });
  }
  b += text(40, y0 + 12, t("the tune's moment", "Moment der Musik"), { size: 11, fill: UI.quiet }) + text(40, y0 + 36, t("time", "Zeit"), { size: 11, fill: UI.quiet });
  const top = y0 + 50;
  // On the screen.
  const ys = top + 4;
  b += lane(ys, t("On the screen", "Auf dem Bildschirm"), t("what is seen", "was man sieht"));
  b += `<defs><linearGradient id="bars" x1="0" x2="1">${GRADIENT.map((c, i) => `<stop offset="${(i / 15).toFixed(3)}" stop-color="${C64[c]}"/>`).join("")}</linearGradient>`;
  b += `<linearGradient id="barsfade" x1="0" x2="1">${[0, 1, 2, 3, 4].map((n) => `<stop offset="${n / 4}" stop-color="${C64[dim("cyan", n)]}"/>`).join("")}</linearGradient>`;
  b += `<linearGradient id="wavefade" x1="0" x2="1">${[0, 1, 2, 3, 4].map((n) => `<stop offset="${n / 4}" stop-color="${C64[dim("yellow", n)]}"/>`).join("")}</linearGradient></defs>`;
  b += box(px(0), ys, px(4) - px(0), 34, { fill: "url(#bars)" }) + text(px(2), ys + 22, t("Bars", "Balken"), { size: 12.5, weight: 600, anchor: "middle", fill: "#000" });
  b += box(px(4), ys, px(4.64) - px(4), 34, { fill: "url(#barsfade)" });
  b += box(px(4.64), ys, px(20) - px(4.64), 34, { fill: C64.black, stroke: UI.line });
  RAINBOW.forEach((c, i) => (b += box(px(5) + i * 30, ys + 12, 30, 10, { fill: C64[c] })));
  b += text(px(15), ys + 22, t("Wave: the scroll text", "Welle: der Lauftext"), { size: 12.5, weight: 600, anchor: "middle" });
  b += box(px(20), ys, px(20.64) - px(20), 34, { fill: "url(#wavefade)" });
  b += box(px(20.64), ys, px(24) - px(20.64), 34, { fill: C64.black, stroke: UI.line }) + text(px(22.3), ys + 22, t("That was it.", "That was it."), { size: 12, anchor: "middle", fill: C64.cyan, mono: true });
  // The main program.
  const ym = ys + 70;
  for (const [s, label] of [[4, "Until::Music(200)"], [20, "Until::Music(1000)"]]) {
    b += line(px(s), top - 6, px(s), ym + 34, { stroke: UI.warning, dash: "4 3" });
    b += text(px(s) + 5, ys + 52, label, { size: 11.5, mono: true, fill: UI.warning });
  }
  b += lane(ym, t("The main program", "Das Hauptprogramm"), "demo::run");
  const wait = (a, z, label) => line(px(a), ym + 17, px(z), ym + 17, { stroke: UI.quiet, dash: "3 3" }) + text((px(a) + px(z)) / 2, ym + 12, label, { size: 11, anchor: "middle", fill: UI.quiet });
  const mark = (s, color) => box(px(s) - 3, ym + 3, 6, 28, { fill: color, rx: 2 });
  b += mark(0, UI.good) + box(px(0) + 5, ym + 3, 12, 28, { fill: UI.note, rx: 2 });
  b += wait(0.7, 4, t("until moment 200", "bis Moment 200"));
  b += box(px(4), ym + 3, px(4.64) - px(4), 28, { fill: UI.warning, rx: 2 });
  b += mark(4.64, UI.good);
  b += box(px(4.64) + 4, ym + 3, px(20) - px(4.64) - 4, 28, { fill: UI.accent, opacity: 0.85, rx: 2 });
  b += text(px(12.3), ym + 21, t("run: draws the wave, once a picture, until moment 1000", "run: zeichnet die Welle, einmal pro Bild, bis Moment 1000"), { size: 12, anchor: "middle", fill: "#000" });
  b += box(px(20), ym + 3, px(20.64) - px(20), 28, { fill: UI.warning, rx: 2 });
  b += box(px(20.64), ym + 3, 6, 28, { fill: UI.note, rx: 2 }) + box(px(20.64) + 8, ym + 3, 6, 28, { fill: UI.good, rx: 2 });
  b += wait(21.2, 24, "Until::Done");
  // The steps, numbered below the lane, and what each does.
  const cy = ym + 50;
  const steps = [
    [0, px(0) + 2, UI.good, [["start", UI.good], [t(" Bars: the screen off, the table BARS", " Balken: Bildschirm aus, die Tabelle BARS"), UI.text]]],
    [0.4, px(0) + 22, UI.note, [["prepare", UI.note], [t(" Wave, at once: Bars has no run", " Welle, sofort: Balken hat kein run"), UI.text]]],
    [4.32, px(4) - 8, UI.warning, [["fade", UI.warning], [t(": 4 steps darker, 8 pictures each", ": 4 Stufen dunkler, je 8 Bilder"), UI.text]]],
    [4.64, px(4.64) + 14, UI.good, [["start", UI.good], [t(" Wave: the VIC to its screen, the table QUIET", " Welle: der VIC auf ihren Bildschirm, die Tabelle QUIET"), UI.text]]],
    [20.32, px(20) - 8, UI.warning, [["fade", UI.warning], [t(": 4 steps, while run goes on for 8 pictures each", ": 4 Stufen, während run je 8 Bilder weiterläuft"), UI.text]]],
    [20.8, px(20.64) + 14, UI.good, [["prepare", UI.note], [", ", UI.text], ["start", UI.good], [t(" End: only after the fade, as Wave runs", " Ende: erst nach dem Abblenden, weil Welle läuft"), UI.text]]],
  ];
  steps.forEach(([s, x, color, label], i) => {
    b += line(px(s), ym + 32, x, cy - 8, { stroke: UI.line });
    b += `<circle cx="${x}" cy="${cy}" r="8" fill="${color}"/>` + text(x, cy + 4, i + 1, { size: 11, weight: 700, anchor: "middle", fill: "#000" });
    const lx = 190 + (i % 2) * 390, ly = cy + 30 + Math.floor(i / 2) * 18;
    b += `<circle cx="${lx + 7}" cy="${ly - 4}" r="7" fill="${color}"/>` + text(lx + 7, ly, i + 1, { size: 10, weight: 700, anchor: "middle", fill: "#000" });
    b += rich(lx + 20, ly, label, { size: 11.5 });
  });
  const ly = cy + 10;
  // The raster table.
  const yr = ly + 80;
  b += lane(yr, t("The raster table", "Die Rastertabelle"), "irq::set_rasters");
  b += box(px(0), yr + 3, px(4.64) - px(0), 28, { fill: UI.raised, stroke: UI.line, rx: 2 }) + text(px(2.3), yr + 21, t("BARS: 17 entries", "BARS: 17 Einträge"), { size: 11.5, anchor: "middle", mono: true });
  b += box(px(4.64), yr + 3, px(24) - px(4.64), 28, { fill: UI.raised, stroke: UI.line, rx: 2 }) + text(px(14.3), yr + 21, t("QUIET: one entry at line 251, so that irq::frames counts; End keeps it", "QUIET: ein Eintrag bei Zeile 251, damit irq::frames zählt; Ende behält sie"), { size: 11.5, anchor: "middle", mono: true });
  b += note(40, yr + 52, 920, t(
    "demo::run takes the parts in turn: start (interrupts blocked), the next part's prepare at once if this one has no run, run until its Until, fade until it\nsays true, the next part's prepare now if this one runs, stop. The music's clock is counted by the player's interrupt, 50 moments a second: a part\nthat comes late gets less time, and the next one begins on its beat again.",
    "demo::run nimmt die Teile der Reihe nach: start (Interrupts gesperrt), das prepare des nächsten Teils sofort, wenn dieser kein run hat, run bis zu\nseinem Until, fade, bis es true sagt, das prepare des nächsten Teils jetzt, wenn dieser läuft, stop. Die Uhr der Musik zählt der Interrupt des\nPlayers, 50 Momente pro Sekunde: Ein Teil, der spät kommt, bekommt weniger Zeit, und der nächste beginnt wieder auf seinem Schlag.",
  ), { color: UI.note, size: 12 });
  return card(1000, yr + 136, t("Three parts on the music's clock", "Drei Teile nach der Uhr der Musik"), t("After the SDK's demo::run; the fades take 4 × 8 pictures, 0.64 seconds.", "Nach demo::run des SDK; das Abblenden dauert 4 × 8 Bilder, 0,64 Sekunden."), b);
}

/** Part 1 as VICE shows it, the bars moving as the interrupts move them; and the fades, step by step. */
function bars(t) {
  const s = 1.1;
  const p = picture({
    s,
    w: 380,
    from: 16,
    to: 288,
    regions: [{ from: 16, to: 288, border: C64.black }],
    paint: (y, sx) => {
      // 32 bars, the gradient twice, moved one bar up every 4 pictures: 16 bars in 1.28 seconds.
      let b = `<clipPath id="band"><rect x="${sx(0)}" y="${y(56)}" width="${sx(384) - sx(0)}" height="${y(248) - y(56)}"/></clipPath><g clip-path="url(#band)"><g class="roll">`;
      for (let k = 0; k < 32; k++) b += box(sx(0), y(56 + 12 * k), sx(384) - sx(0), 12 * s + 0.4, { fill: C64[GRADIENT[k & 15]] });
      return `${b}</g></g>\n`;
    },
    marks: [
      { line: 56, parts: [["first_bar", UI.good], [t(": bar 0, PHASE + 1", ": Balken 0, PHASE + 1"), UI.text]] },
      { line: 68, at: 76, parts: [["next_bar", UI.good], [t(": the next, every 12 lines", ": der nächste, alle 12 Zeilen"), UI.text]] },
      { line: 248, parts: [["end_bars", UI.good], [t(": black until line 56", ": Schwarz bis Zeile 56"), UI.text]] },
    ],
    ticks: [16, 287],
    beam: false,
  });
  let b = p.body;
  const css = `.roll{animation:roll 1.28s steps(16) infinite}@keyframes roll{to{transform:translateY(${-16 * 12 * s}px)}}`;
  b += text(40, p.bottom + 22, t("The screen is off: the border fills the picture. Dashed: where the screen would be.", "Der Bildschirm ist aus: Der Rahmen füllt das Bild. Gestrichelt: wo der Bildschirm wäre."), { size: 11.5, fill: UI.quiet });
  b += rich(40, p.bottom + 40, [[t("Bar n shows ", "Balken n zeigt "), UI.quiet], ["GRADIENT[(n + PHASE / 4) & 15]", UI.note], [t(": a bar up every 4 pictures", ": alle 4 Bilder ein Balken nach oben"), UI.quiet]], { size: 11.5 });
  // The fades.
  const cw = 24, ch = 11;
  const grid = (fx, y, title, colours, sub) => {
    let g = text(fx, y - 26, title, { size: 12.5, weight: 600 }) + text(fx, y - 12, sub, { size: 11, fill: UI.quiet });
    [0, 1, 2, 3, 4].forEach((n) => (g += text(fx + n * cw + cw / 2 - 1, y + colours.length * ch + 14, n, { size: 10.5, anchor: "middle", mono: true, fill: UI.quiet })));
    colours.forEach((c, i) => [0, 1, 2, 3, 4].forEach((n) => (g += box(fx + n * cw, y + i * ch, cw - 2, ch - 1, { fill: C64[dim(c, n)] }))));
    return g;
  };
  b += grid(760, p.y(16) + 30, t("Bars: DIM 0 to 4", "Balken: DIM 0 bis 4"), GRADIENT, t("one step every 8 pictures", "eine Stufe alle 8 Bilder"));
  b += grid(910, p.y(16) + 30, t("Wave: dim 0 to 4", "Welle: dim 0 bis 4"), RAINBOW, t("8 pictures of run each", "je 8 Bilder run"));
  b += note(40, p.bottom + 58, 980, t(
    "demo::darker makes a colour one step darker, by the brightness the VIC gives it, keeping a hue near its own: white goes over the greys, yellow over\norange and brown, cyan over the blues. From any colour black is at most 4 steps away, so 4 steps fade everything. bar_color() darkens the bar's\ncolour DIM times; Wave's paint() writes its rainbow into the colour RAM again, dim steps darker.",
    "demo::darker macht eine Farbe eine Stufe dunkler, nach der Helligkeit, die der VIC ihr gibt, mit einem Farbton nahe ihrem eigenen: Weiß geht über die\nGrautöne, Gelb über Orange und Braun, Cyan über die Blautöne. Von jeder Farbe ist Schwarz höchstens 4 Stufen entfernt, also blenden 4 Stufen alles ab.\nbar_color() macht die Farbe des Balkens DIM-mal dunkler; paint() der Welle schreibt ihren Regenbogen neu ins Farb-RAM, dim Stufen dunkler.",
  ), { color: UI.note, size: 12 });
  return card(1060, p.bottom + 136, t("The bars and the fades", "Die Balken und das Abblenden"), t("Part 1 as VICE shows it, lines 16 to 287, the bars moving as on the C64; and each colour's way to black.", "Teil 1, wie VICE ihn zeigt, Zeilen 16 bis 287, die Balken bewegt wie auf dem C64; und der Weg jeder Farbe nach Schwarz."), b, p.css + css);
}

export default { show, bars };

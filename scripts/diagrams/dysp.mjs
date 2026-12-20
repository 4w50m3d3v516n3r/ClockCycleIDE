// The drawings of examples/effects/dysp. The balls are the program's own (BALL), and they move as its loop
// moves them; one line of the band follows the SDK's asm/sides.s and the times it measured in VICE.
import { box, C64, card, cycles, line, note, picture, rich, sine, text, UI } from "../diagram-kit.mjs";

const COLORS = ["red", "orange", "yellow", "lightGreen", "cyan", "lightBlue", "purple", "lightRed"].map((c) => C64[c]);
const SIDE1 = sine(110, 106);
const SIDE2 = sine(64, 60);
const UP_DOWN = sine(144, 69);

/** The program's BALL: 12 dots of two widths across, 21 lines; 1 white, 2 the sprite's colour, 3 grey. */
const BALL = Array.from({ length: 21 }, (_, y) =>
  Array.from({ length: 12 }, (_, x) => {
    const [dx, dy] = [4 * x + 2 - 24, 2 * y + 1 - 21];
    if (dx * dx + dy * dy > 21 * 21) return 0;
    if ((dx + 8) * (dx + 8) + (dy + 8) * (dy + 8) < 7 * 7) return 1;
    return dx + dy > 13 ? 3 : 2;
  }),
);

/** Ball k in picture t, as the loop places it: the sprite's X and Y. */
function place(t, k) {
  const x = SIDE1[(2 * t + 20 * k) & 255] + SIDE2[(3 * t + 28 * k) & 255];
  return { x, y: UP_DOWN[(3 * t + 24 * k) & 255] };
}

/** The whole picture: three rows, the band with its open sides, two rows; the balls as they move. */
function band(t) {
  const s = 1.5;
  let css = "";
  const p = picture({
    s,
    w: 384 * s,
    from: 16,
    to: 288,
    regions: [{ from: 16, to: 288, border: C64.blue, background: C64.black }],
    paint: (y, sx) => {
      // The band: 160 lines in which the side borders stay open and no row begins.
      let b = box(sx(0), y(75), sx(384) - sx(0), y(235) - y(75), { fill: C64.black });
      const row = (r, l, s2) => `<text x="${sx(32)}" y="${y(l + 7)}" font-size="${9.6 * s / 1.5}" fill="${C64.lightBlue}" class="mono" textLength="${(s2.length * 8 * (sx(384) - sx(0))) / 384}" lengthAdjust="spacingAndGlyphs">${s2.replace(/ /g, "\u00a0")}</text>\n`;
      b += row(1, 59, "   dysp: different y sprite positions");
      b += row(3, 236, " eight sprites through the side borders");
      b += row(4, 244, "    a band of 160 lines without text");
      // The ball once; each sprite shows it in its colour (currentColor), lower numbers in front.
      b += "<defs><g id=\"ball\">";
      BALL.forEach((r, j) =>
        r.forEach((v, i) => {
          if (v) b += `<rect x="${(i * 2 * s).toFixed(2)}" y="${(j * s).toFixed(2)}" width="${(2 * s + 0.05).toFixed(2)}" height="${(s + 0.05).toFixed(2)}" fill="${[null, "#ffffff", "currentColor", C64.darkGray][v]}"/>`;
        }),
      );
      b += "</g></defs>\n";
      for (let k = 7; k >= 0; k--) {
        const a = place(0, k);
        b += `<use href="#ball" class="snake${k}" color="${COLORS[k]}" x="${sx(a.x + 8).toFixed(2)}" y="${y(a.y + 1).toFixed(2)}"/>\n`;
        // 256 pictures, one round of all three waves, every fourth; 5.12 seconds as on the C64.
        const stops = [];
        for (let i = 0; i <= 64; i++) {
          const q = place(4 * i, k);
          stops.push(`${(i * 100) / 64}%{transform:translate(${((q.x - a.x) * s).toFixed(1)}px,${((q.y - a.y) * s).toFixed(1)}px)}`);
        }
        css += `.snake${k}{animation:snake${k} 5.12s linear infinite}@keyframes snake${k}{${stops.join("")}}`;
      }
      return b;
    },
    marks: [
      { line: 51, parts: [[t("rows 0 to 2 of text; 3 and 4 from line 236", "Zeilen 0 bis 2 Text; 3 und 4 ab Zeile 236"), UI.text]] },
      { line: 75, parts: [["fx::open_sides(75, 160)", UI.good], [t(": the band, lines 75 to 234", ": das Band, Zeilen 75 bis 234"), UI.text]] },
      { line: 240, at: 246, parts: [["wait_line(240)", UI.good], [t(": the balls' places", ": die Plätze der Bälle"), UI.text]] },
      { line: 258, at: 266, parts: [["scroll_y(258, 3)", UI.good], [t(": the scrolling back", ": das Scrollen zurück"), UI.text]] },
    ],
    brackets: [],
    ticks: [16, 287],
    beam: false,
  });
  let b = p.body;
  b += rich(40, p.bottom + 26, [[t("The balls as the program moves them: ", "Die Bälle, wie das Programm sie bewegt: "), UI.quiet], ["x = SIDE1[2t + 20k] + SIDE2[3t + 28k]", UI.note], ["   ", UI.text], ["y = UP_DOWN[3t + 24k]", UI.note]], { size: 12.5 });
  b += note(40, p.bottom + 42, 940, t(
    "In the band, lines 75 to 234, the side borders stay open and the VIC begins no row of text: there a sprite shows at any X, from the picture's left edge\nto its right one, at any height. Above and below it the sides are closed, and the rows go on: three above, two below. The balls' Y stays from 75 to 213,\nso each one's 21 lines are in the band, and their X from 8 to 340: a ball is 24 dots wide, the picture 384.",
    "Im Band, Zeilen 75 bis 234, bleiben die seitlichen Rahmen offen, und der VIC beginnt keine Textzeile: Dort zeigt sich ein Sprite bei jedem X, vom linken\nRand des Bildes bis zum rechten, in jeder Höhe. Darüber und darunter sind die Seiten zu, und die Zeilen gehen weiter: drei oben, zwei unten. Das Y der\nBälle bleibt zwischen 75 und 213, also sind die 21 Zeilen jedes Balls im Band, und ihr X zwischen 8 und 340: Ein Ball ist 24 Punkte breit, das Bild 384.",
  ), { color: UI.note, size: 12 });
  return card(1020, p.bottom + 120, t("Sprites over the whole width", "Sprites über die ganze Breite"), t("The whole picture as VICE shows it, lines 16 to 287; the balls move as on the C64.", "Das ganze Bild, wie VICE es zeigt, Zeilen 16 bis 287; die Bälle bewegen sich wie auf dem C64."), b, p.css + css);
}

/** One line of the band in cycles, without sprites and with all eight; and the vertical scrolling. */
function line1(t) {
  let b = "";
  const x0 = 210, w = 63 * 11.5, y0 = 112;
  const cx = (c) => x0 + (c / 63) * w;
  const at = (c, y, label, color) => line(cx(c + 0.5), y - 6, cx(c + 0.5), y + 32, { stroke: color, width: 2 }) + text(cx(c + 0.5), y - 10, label, { size: 11, anchor: "middle", fill: color });
  const hatch = `<pattern id="hatch" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="6" height="6" fill="${UI.raised}"/><line x1="0" y1="0" x2="0" y2="6" stroke="${UI.line}" stroke-width="3"/></pattern>\n`;
  b += `<defs>${hatch}</defs>`;
  const rowA = y0, rowB = y0 + 108;
  b += text(40, rowA + 17, t("No sprite", "Kein Sprite"), { size: 12.5, weight: 600 });
  b += text(40, rowA + 33, t("in the line", "in der Zeile"), { size: 11.5, fill: UI.quiet });
  b += cycles(x0, rowA, w, {
    marks: [
      { from: 0, to: 16, color: UI.accent, text: "bne ldy sty lda sbc" },
      { from: 16, to: 23, color: UI.accent, text: "sta jmp" },
      { from: 23, to: 50, color: UI.pink, text: t("the slide: 26 + 1 cycles", "die Rutsche: 26 + 1 Zyklen") },
      { from: 50, to: 56, color: UI.good, text: "dec" },
      { from: 56, to: 62, color: UI.good, text: "inc" },
      { from: 62, to: 63, color: UI.accent },
    ],
  });
  b += at(9, rowA, "$D011", UI.note) + at(15, rowA, t("timer: 15", "Timer: 15"), UI.warning) + at(55, rowA, "$D016", UI.good);
  b += text(40, rowB + 17, t("All 8 sprites", "Alle 8 Sprites"), { size: 12.5, weight: 600 });
  b += text(40, rowB + 33, t("in the line", "in der Zeile"), { size: 11.5, fill: UI.quiet });
  b += cycles(x0, rowB, w, {
    marks: [
      { from: 0, to: 33, color: "url(#hatch)" },
      { from: 33, to: 40, color: UI.accent, text: "sta jmp" },
      { from: 40, to: 50, color: UI.pink, text: "9 + 1" },
      { from: 50, to: 56, color: UI.good, text: "dec" },
      { from: 56, to: 63, color: "url(#hatch)" },
    ],
  });
  b += text(cx(1) , rowB + 17, t("the same, and the sprites' cycles", "dasselbe, und die Zyklen der Sprites"), { size: 10.5, fill: UI.text, weight: 600 });
  b += at(32, rowB, t("timer: 32", "Timer: 32"), UI.warning) + at(55, rowB, "$D016", UI.good);
  b += rich(x0, rowB + 64, [[t("The read comes 17 cycles later: the sprites took them. The slide is 17 shorter, and ", "Das Lesen kommt 17 Zyklen später: Die Sprites haben sie genommen. Die Rutsche ist 17 kürzer, und "), UI.text], ["dec $D016", UI.good], [t(" begins in cycle 50 as before.", " beginnt wie vorher in Zyklus 50."), UI.text]], { size: 12 });
  // The vertical scrolling of eight lines.
  const ty = rowB + 120, cw = 62;
  b += text(40, ty - 10, t("No row in the band: $D011 in each line", "Keine Zeile im Band: $D011 in jeder Zeile"), { size: 13, weight: 600 });
  const labels = [t("line M", "Zeile M"), "M & 7", t("scrolling (M + 3) & 7", "Scrollen (M + 3) & 7")];
  labels.forEach((l, i) => (b += text(x0 - 12, ty + 20 + i * 26, l, { size: 11.5, anchor: "end", fill: UI.quiet })));
  for (let i = 0; i < 8; i++) {
    const m = 75 + i, x = x0 + i * cw;
    b += box(x, ty + 4, cw - 4, 22, { fill: UI.raised, rx: 2 }) + text(x + (cw - 4) / 2, ty + 20, m, { size: 12, anchor: "middle", mono: true });
    b += box(x, ty + 30, cw - 4, 22, { fill: UI.raised, rx: 2 }) + text(x + (cw - 4) / 2, ty + 46, m & 7, { size: 12, anchor: "middle", mono: true, fill: UI.quiet });
    b += box(x, ty + 56, cw - 4, 22, { fill: UI.note, opacity: 0.25, rx: 2 }) + text(x + (cw - 4) / 2, ty + 72, (m + 3) & 7, { size: 12, anchor: "middle", mono: true, fill: UI.note });
  }
  b += text(x0 + 8 * cw + 10, ty + 46, t("a row begins where they are equal: never", "eine Zeile beginnt, wo sie gleich sind: nie"), { size: 11.5, fill: UI.quiet });
  b += note(40, ty + 96, 920, t(
    "The trick of the borders (40 to 38 columns with the write in cycle 55) in every line, and the trick of FLD: a vertical scrolling that fits\nno line near it, so no bad line takes the processor's cycles. But each sprite in a line takes 2 of them, and which sprites are there changes\nwith every picture. So the SDK reads CIA 2's timer, which runs with the beam, and jumps n = 41 − c bytes before the end of a slide of 2-cycle\ninstructions: dec $D016 begins in cycle 50 whatever the sprites took. Measured in VICE on PAL; on NTSC the timer shows 13 and 31.",
    "Der Trick der Rahmen (40 auf 38 Spalten mit dem Schreiben in Zyklus 55) in jeder Zeile, und der Trick von FLD: ein vertikales Scrollen, das zu\nkeiner Zeile in der Nähe passt, also nimmt keine Bad Line dem Prozessor Zyklen. Aber jedes Sprite in einer Zeile nimmt 2 davon, und welche\nSprites da sind, ändert sich mit jedem Bild. Also liest das SDK den Timer von CIA 2, der mit dem Strahl läuft, und springt n = 41 − c Bytes vor\ndas Ende einer Rutsche aus Befehlen von 2 Zyklen: dec $D016 beginnt in Zyklus 50, was die Sprites auch genommen haben. In VICE auf PAL\ngemessen; auf NTSC zeigt der Timer 13 und 31.",
  ), { color: UI.note, size: 12 });
  return card(1000, ty + 200, t("One line of the band", "Eine Zeile des Bands"), t("63 cycles of a PAL line, cycle 0 where $D012 shows the line; after the SDK's asm/sides.s.", "63 Zyklen einer PAL-Zeile, Zyklus 0, wo $D012 die Zeile zeigt; nach asm/sides.s des SDK."), b);
}

export default { band, line: line1 };

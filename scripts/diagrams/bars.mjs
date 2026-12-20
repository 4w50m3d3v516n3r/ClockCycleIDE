// The drawings of examples/effects/bars.
import { arrow, box, bracket, C64, card, code, line, note, path, rich, steps, text, tick, UI } from "../diagram-kit.mjs";

const RAINBOW = ["blue", "blue", "purple", "purple", "lightRed", "lightRed", "orange", "orange", "yellow", "yellow", "white", "yellow", "yellow", "orange",
  "orange", "lightRed", "lightRed", "purple", "purple", "blue", "blue", "purple", "purple", "lightRed", "lightRed", "orange", "orange", "yellow"].map((c) => C64[c]);
const WAVE = [3, 4, 5, 6, 6, 7, 7, 7, 7, 7, 6, 6, 5, 4, 3, 3, 3, 2, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 2, 3, 3, 3];

/** One picture from top to bottom, with what happens at which line. */
function frame(t) {
  const top = 78, s = 1.42, x0 = 40, w = 300;
  const y = (l) => top + l * s;
  const sx = (dot) => x0 + (dot * w) / 384;
  let b = "";
  b += box(x0, y(0), w, 16 * s, { fill: "#0c0b11" });
  b += text(x0 + w / 2, y(8) + 4, t("not shown: the beam goes back up", "nicht zu sehen: der Strahl läuft nach oben"), { size: 10.5, fill: UI.quiet, anchor: "middle" });
  b += box(x0, y(16), w, (312 - 16) * s, { fill: C64.black });
  b += box(sx(32), y(51), sx(352) - sx(32), 200 * s, { fill: "none", stroke: UI.quiet, dash: "4 3" });
  b += text(sx(192), y(240), t("the screen: 25 rows of 8 lines", "der Bildschirm: 25 Zeilen zu 8 Rasterzeilen"), { size: 11, fill: UI.quiet, anchor: "middle" });
  for (const at of [70, 100, 200]) for (let i = 0; i < 13; i++) b += box(x0, y(at + i), w, s + 0.3, { fill: RAINBOW[(at / 10 + i) % 28] });
  // The two rows of text, each line pushed by the wave.
  for (let i = 0; i < 16; i++) {
    const dx = WAVE[i] * 1.6;
    b += line(sx(104) + dx, y(139 + i) + s / 2, sx(296) + dx, y(139 + i) + s / 2, { stroke: i < 8 ? C64.white : C64.lightBlue, width: s * 0.8, dash: i % 8 === 7 ? "0 9" : "5 3" });
  }
  // The beam.
  b += `<g class="moving beam">${line(x0 - 6, 0, x0 + w + 6, 0, { stroke: "#fff", width: 1.5 })}${box(x0 - 6, -6, w + 12, 6, { fill: "#ffffff", opacity: 0.12 })}</g>\n`;
  const rx = x0 + w + 46;
  b += line(rx, y(0), rx, y(312), { stroke: UI.line });
  for (const l of [0, 16, 51, 70, 100, 139, 155, 200, 215, 251, 311]) b += tick(rx, y(l), l);
  const lx = rx + 16;
  const label = (l, words, color = UI.text, size = 12.5) => text(lx, y(l) + 4, words, { size, fill: color });
  b += label(0, t("line 0: the VIC begins a new picture", "Zeile 0: der VIC beginnt ein neues Bild"), UI.quiet);
  b += bracket(rx + 2, y(16), y(50), t("the border above the screen", "der Rahmen über dem Bildschirm"), { size: 12 });
  b += label(51, t("line 51: the screen's first line, row 0", "Zeile 51: die erste des Bildschirms, Zeile 0"));
  b += rich(lx, y(70) + 4, [["copper::bar(70, …)", UI.note], [t(" 13 lines, one colour each", " 13 Zeilen, je eine Farbe"), UI.text]], { size: 12.5 });
  b += rich(lx, y(100) + 4, [["copper::bar(100, …)", UI.note], [t(" the second bar", " der zweite Balken"), UI.text]], { size: 12.5 });
  b += rich(lx, y(139) + 4, [["copper::wave(TEXT_LINE, …)", UI.note], [t(" 16 lines:", " 16 Zeilen:"), UI.text]], { size: 12.5 });
  b += label(155, t("rows 11 and 12 wave, 139 to 154", "die Zeilen 11 und 12 wellen sich, 139 bis 154"), UI.quiet, 12);
  b += rich(lx, y(200) + 4, [["copper::bar(200, …)", UI.note], [t(" the third bar", " der dritte Balken"), UI.text]], { size: 12.5 });
  b += rich(lx, y(215) + 4, [["vic::wait_line(215)", UI.good], [t(": the main loop changes the list", ": die Hauptschleife ändert die Liste"), UI.text]], { size: 12.5 });
  b += bracket(rx + 2, y(251), y(311), t("the border below the screen. From 215\nto line 59 of the next picture the list\nleaves the main loop alone", "der Rahmen unter dem Bildschirm. Von 215\nbis Zeile 59 des nächsten Bildes lässt\ndie Liste die Hauptschleife in Ruhe"), { size: 12 });
  b += note(x0, y(312) + 16, 740, t("312 lines are one picture, 50 pictures a second (PAL). A line takes 63 cycles of the processor, 64 µs: that is\nthe time an interrupt has for each line of a bar. The beam above shows the order, much slower than the VIC.", "312 Zeilen sind ein Bild, 50 Bilder in der Sekunde (PAL). Eine Zeile dauert 63 Takte des Prozessors, 64 µs: So viel\nZeit hat ein Interrupt für jede Zeile eines Balkens. Der Strahl oben zeigt die Reihenfolge, viel langsamer als der VIC."), { color: UI.accent });
  const css = `.beam{animation:beam 4s linear infinite}@keyframes beam{from{transform:translateY(${y(0)}px)}to{transform:translateY(${y(312)}px)}}`;
  return card(820, top + 312 * s + 76, t("One picture, line by line", "Ein Bild, Zeile für Zeile"), t("The VIC draws 312 lines from top to bottom. A copper list changes something at chosen lines, in every picture.", "Der VIC zeichnet 312 Zeilen von oben nach unten. Eine Copper-Liste ändert an bestimmten Zeilen etwas, in jedem Bild."), b, css);
}

/** Where a row of text is in lines: 51 + 8 × row. */
function rows(t) {
  let b = "";
  // A character of our own, 8 × 8 dots: each row of dots is one line of the picture.
  const ball = ["...##...", "..####..", ".######.", "########", "...##...", "...##...", "...##...", "...##..."];
  const cx = 70, cy = 96, c = 17;
  for (let r = 0; r < 8; r++) {
    for (let k = 0; k < 8; k++) b += box(cx + k * c, cy + r * c, c - 1, c - 1, { fill: ball[r][k] === "#" ? C64.white : C64.blue });
    b += text(cx - 8, cy + r * c + 12.5, 139 + r, { size: 11, fill: UI.quiet, anchor: "end", mono: true });
  }
  b += text(cx + 4 * c, cy + 8 * c + 22, t("one character: 8 × 8 dots", "ein Zeichen: 8 × 8 Punkte"), { size: 12, fill: UI.quiet, anchor: "middle" });
  b += text(cx + 4 * c, cy + 8 * c + 38, t("8 dots high = 8 lines", "8 Punkte hoch = 8 Zeilen"), { size: 12, fill: UI.quiet, anchor: "middle" });
  b += text(cx - 36, cy - 10, t("line", "Zeile"), { size: 11, fill: UI.quiet });
  // The rows and their lines.
  const tx = 300, ty = 92, h = 21;
  const shown = [0, 1, 2, null, 10, 11, 12, 13, null, 24];
  b += text(tx, ty - 12, t("row", "Zeile"), { size: 11.5, fill: UI.quiet });
  b += text(tx + 70, ty - 12, t("its lines", "ihre Rasterzeilen"), { size: 11.5, fill: UI.quiet });
  shown.forEach((r, i) => {
    const yy = ty + i * h;
    if (r === null) return void (b += text(tx + 14, yy + 14, "⋮", { size: 13, fill: UI.quiet }));
    const hot = r === 11 || r === 12;
    b += box(tx - 8, yy, 330, h - 3, { fill: hot ? "#2b2550" : UI.raised, rx: 4, stroke: hot ? UI.accent : undefined });
    b += text(tx, yy + 13.5, r, { size: 12.5, mono: true, fill: hot ? UI.text : UI.quiet });
    b += rich(tx + 70, yy + 13.5, [[`51 + 8 × ${r}`, UI.quiet], [" = ", UI.quiet], [`${51 + 8 * r}`, hot ? UI.warning : UI.text], [` … ${58 + 8 * r}`, hot ? UI.text : UI.quiet]], { size: 12.5, mono: true });
    if (r === 11) b += text(tx + 250, yy + 13.5, "TEXT_ROW", { size: 11.5, mono: true, fill: UI.accent });
  });
  b += arrow(cx + 8 * c + 10, cy + 4, tx - 14, ty + 5 * h + 8, { stroke: UI.accent });
  b += code(40, 336, "const TEXT_ROW: u8 = 11;\nconst TEXT_LINE: u16 = 51 + TEXT_ROW as u16 * 8; // 139", {});
  b += note(40, 392, 660, t(
    "51: the lines 0 to 50 are above the screen, the top border. With 25 rows the VIC shows the first row from line 51 ($33) on.\n" +
      "8: a character is 8 dots high, and each row of dots is one line of the picture.\n" +
      "u16: the picture has 312 lines, a u8 only goes to 255. \"as u16\" makes the row a u16 before it is multiplied.",
    "51: Die Zeilen 0 bis 50 liegen über dem Bildschirm, im oberen Rahmen. Mit 25 Zeilen zeigt der VIC die erste ab Zeile 51 ($33).\n" +
      "8: Ein Zeichen ist 8 Punkte hoch, und jede Punktreihe ist eine Zeile des Bildes.\n" +
      "u16: Das Bild hat 312 Zeilen, ein u8 reicht nur bis 255. „as u16“ macht die Zeile zum u16, bevor sie malgenommen wird.",
  ), { color: UI.warning, size: 12 });
  return card(720, 470, t("Rows of text and lines of the picture", "Textzeilen und Rasterzeilen"), t("Text is placed by rows (0 to 24), the copper list counts lines. One row is 8 lines.", "Text wird nach Zeilen (0 bis 24) gesetzt, die Copper-Liste zählt Rasterzeilen. Eine Textzeile sind 8 Rasterzeilen."), b);
}

/** A bar shows 13 colours of the rainbow, from another one in each picture. */
function bar(t) {
  const x0 = 40, y0 = 92, c = 22;
  let b = "";
  RAINBOW.forEach((col, i) => {
    b += box(x0 + i * c, y0, c - 2, 26, { fill: col, rx: 2 });
    b += text(x0 + i * c + (c - 2) / 2, y0 + 42, i, { size: 10, fill: UI.quiet, anchor: "middle", mono: true });
  });
  b += text(x0, y0 - 10, t("RAINBOW: 28 colours", "RAINBOW: 28 Farben"), { size: 12, fill: UI.quiet, mono: false });
  // The window of 13 that this picture's bar takes; it moves one on in each picture, 16 places, then from the start.
  b += `<g class="moving window">${box(x0 - 3, y0 - 4, 13 * c + 2, 34, { fill: "none", stroke: UI.warning, width: 2.5, rx: 4 })}</g>\n`;
  b += box(x0 - 3, y0 - 4, 13 * c + 2, 34, { fill: "none", stroke: UI.warning, width: 2.5, rx: 4, cls: "still" });
  b += rich(x0, y0 + 66, [["colors(time)", UI.note], [" = ", UI.quiet], ["&RAINBOW[time % 16..][..13]", UI.text]], { size: 12.5, mono: true });
  b += text(x0, y0 + 84, t("13 colours from place time % 16 on: 0, 1, 2 … 15, then 0 again", "13 Farben ab der Stelle time % 16: 0, 1, 2 … 15, dann wieder 0"), { size: 12, fill: UI.quiet });
  // The bar on the screen: 13 lines, the same window.
  const by = 214, lh = 9, bw = 300;
  b += text(x0, by - 10, t("the bar: line 70, 71 … 82", "der Balken: Zeile 70, 71 … 82"), { size: 12, fill: UI.quiet });
  b += `<clipPath id="bar13"><rect x="${x0}" y="${by}" width="${bw}" height="${13 * lh}"/></clipPath>\n`;
  b += `<g clip-path="url(#bar13)"><g class="moving stripes">${RAINBOW.map((col, i) => box(x0, by + i * lh, bw, lh, { fill: col })).join("")}</g>`;
  b += `<g class="still">${RAINBOW.slice(0, 13).map((col, i) => box(x0, by + i * lh, bw, lh, { fill: col })).join("")}</g></g>\n`;
  for (let i = 0; i <= 13; i++) b += line(x0 + bw, by + i * lh, x0 + bw + 6, by + i * lh, { stroke: UI.quiet });
  b += note(x0 + bw + 34, by - 4, 400, t(
    "In each line the interrupt writes the next colour to\nthe border ($D020) and the background ($D021),\nexactly at the line's start: that is copper::bar.\n\nThe main loop takes 13 colours one place further in\neach picture: they seem to run through the bar.",
    "In jeder Zeile schreibt der Interrupt die nächste Farbe\nin den Rahmen ($D020) und den Hintergrund ($D021),\ngenau zu Beginn der Zeile: das ist copper::bar.\n\nDie Hauptschleife nimmt in jedem Bild 13 Farben eine\nStelle weiter: sie scheinen durch den Balken zu laufen.",
  ), { color: UI.warning });
  const at = Array.from({ length: 16 }, (_, i) => i);
  const css =
    `.still{display:none}.moving{animation-duration:5.12s;animation-timing-function:steps(1,end);animation-iteration-count:infinite}` +
    `.window{animation-name:window}.stripes{animation-name:stripes}` +
    steps("window", at.map((i) => `translateX(${i * c}px)`)) +
    steps("stripes", at.map((i) => `translateY(${-i * lh}px)`)) +
    `@media (prefers-reduced-motion:reduce){.still{display:inline}}`;
  return card(800, 354, t("A bar, and colours that run through it", "Ein Balken, und Farben, die durch ihn laufen"), t("13 lines, each with its own colour; in each picture the 13 colours are taken from one place further on.", "13 Zeilen mit je eigener Farbe; in jedem Bild werden die 13 Farben eine Stelle weiter genommen."), b, css);
}

/** The wave: each line of the text gets its own fine scrolling, 0 to 7 dots. */
function wave(t) {
  const x0 = 44, base = 196, k = 12, c = 13;
  let b = "";
  // The table: 32 numbers, a sine twice.
  b += line(x0, base, x0 + 32 * c, base, { stroke: UI.line });
  for (let v = 0; v <= 7; v++) b += text(x0 - 8, base - v * k + 4, v, { size: 10, fill: UI.quiet, anchor: "end", mono: true });
  WAVE.forEach((v, i) => {
    b += box(x0 + i * c + 2, base - v * k, c - 4, Math.max(v * k, 1.5), { fill: i < 16 ? UI.note : "#3d6f96", rx: 1 });
  });
  b += text(x0, 86, t("WAVE: 32 numbers from 0 to 7, how far each line is pushed", "WAVE: 32 Zahlen von 0 bis 7, wie weit jede Zeile geschoben wird"), { size: 12, fill: UI.quiet });
  b += `<g class="moving window">${box(x0, 96, 16 * c, base - 92, { fill: "none", stroke: UI.warning, width: 2.5, rx: 4 })}</g>\n`;
  b += box(x0, 96, 16 * c, base - 92, { fill: "none", stroke: UI.warning, width: 2.5, rx: 4, cls: "still" });
  b += rich(x0, base + 24, [["&WAVE[time / 2 % 16..][..16]", UI.text]], { size: 12, mono: true });
  b += text(x0, base + 42, t("16 numbers, one per line; the start moves every second picture", "16 Zahlen, eine je Zeile; der Anfang rückt jedes zweite Bild weiter"), { size: 12, fill: UI.quiet });
  // The text's 16 lines, each pushed by its number of dots.
  const tx = 520, ty = 96, lh = 7.5, dot = 4;
  b += text(tx, 86, t("rows 11 and 12: lines 139 to 154", "Zeilen 11 und 12: Rasterzeilen 139 bis 154"), { size: 12, fill: UI.quiet });
  for (let i = 0; i < 16; i++) {
    const offsets = Array.from({ length: 16 }, (_, s) => `translateX(${WAVE[(s + i) % 32] * dot}px)`);
    b += `<style>${steps(`l${i}`, offsets)}.l${i}{animation:l${i} 2.56s steps(1,end) infinite}</style>\n`;
    const stroke = i < 8 ? C64.white : C64.lightBlue;
    const dash = i % 8 === 7 ? "0 99" : "7 4";
    b += `<g class="l${i}" transform="translate(${WAVE[i] * dot} 0)">${line(tx, ty + i * lh + lh / 2, tx + 190, ty + i * lh + lh / 2, { stroke, width: lh - 2, dash })}</g>\n`;
  }
  b += line(tx - 6, ty, tx - 6, ty + 16 * lh, { stroke: UI.quiet });
  b += text(tx - 10, ty + 8, "139", { size: 10, fill: UI.quiet, anchor: "end", mono: true });
  b += text(tx - 10, ty + 16 * lh, "154", { size: 10, fill: UI.quiet, anchor: "end", mono: true });
  b += arrow(x0 + 16 * c + 12, 150, tx - 26, 150, { stroke: UI.accent });
  b += note(x0, 270, 712, t(
    "$D016, bits 0 to 2, says how many dots (0 to 7) the VIC pushes the picture to the right. copper::wave writes it anew\nin each line, exactly between two lines: so every line has its own place. Bad lines (every 8th) are timed too.",
    "$D016, Bits 0 bis 2, sagt, um wie viele Punkte (0 bis 7) der VIC das Bild nach rechts schiebt. copper::wave schreibt es\nin jeder Zeile neu, genau zwischen zwei Zeilen: So hat jede Zeile ihren eigenen Platz. Auch die Bad Lines sind abgezählt.",
  ), { size: 12 });
  const css =
    `.still{display:none}.window{animation:window 2.56s steps(1,end) infinite}` +
    steps("window", Array.from({ length: 16 }, (_, i) => `translateX(${i * c}px)`)) +
    `@media (prefers-reduced-motion:reduce){.still{display:inline}}`;
  return card(800, 330, t("The wave", "Die Welle"), t("Two rows of text, and each of their 16 lines is pushed to the right by its own number of dots.", "Zwei Textzeilen, und jede ihrer 16 Rasterzeilen wird um ihre eigene Zahl von Punkten nach rechts geschoben."), b, css);
}

/** The rules of a copper list, as this example meets them, and where TEXT_ROW = 1 breaks them. */
function list(t) {
  const x0 = 70, from = 45, to = 225, s = 3.55;
  const x = (l) => x0 + (l - from) * s;
  let b = "";
  const axis = (y) => {
    let a = line(x(from), y, x(to), y, { stroke: UI.line });
    for (let l = 50; l <= 220; l += 10) a += line(x(l), y, x(l), y + 4, { stroke: UI.line }) + (l % 50 === 0 ? text(x(l), y + 16, l, { size: 10, fill: UI.quiet, anchor: "middle", mono: true }) : "");
    return a;
  };
  /** An entry: its 10 lines of getting ready, then its own lines. */
  const entry = (y, at, len, label, color, bad) => {
    let e = box(x(at - 10), y - 22, 10 * s, 20, { fill: "#ffffff10", stroke: bad ? UI.bad : undefined, dash: "3 2" });
    e += box(x(at), y - 22, len * s, 20, { fill: color, rx: 3, opacity: bad ? 0.85 : 1 });
    e += text(x(at) + 4, y - 8, label, { size: 10.5, fill: "#000", mono: true });
    return e;
  };
  const rows = [
    { y: 116, title: t("TEXT_ROW = 11, as the example has it", "TEXT_ROW = 11, wie im Beispiel"), ok: true, items: [[70, 13, "bar", UI.warning], [100, 13, "bar", UI.warning], [139, 16, "wave", UI.note], [200, 13, "bar", UI.warning]] },
    { y: 216, title: t("TEXT_ROW = 1: the wave would be at lines 59 to 74", "TEXT_ROW = 1: die Welle läge bei den Zeilen 59 bis 74"), ok: false, items: [[70, 13, "bar", UI.warning], [100, 13, "bar", UI.warning], [59, 16, "wave", UI.bad, true], [200, 13, "bar", UI.warning]] },
    { y: 316, title: t("TEXT_ROW = 1, the bars moved down: wave(59), bar(100), bar(130), bar(200)", "TEXT_ROW = 1, die Balken nach unten: wave(59), bar(100), bar(130), bar(200)"), ok: true, items: [[59, 16, "wave", UI.note], [100, 13, "bar", UI.warning], [130, 13, "bar", UI.warning], [200, 13, "bar", UI.warning]] },
  ];
  for (const r of rows) {
    b += text(x0, r.y - 34, r.title, { size: 12.5, fill: UI.text });
    b += text(x(to) + 18, r.y - 7, r.ok ? "✓" : "✗", { size: 20, fill: r.ok ? UI.good : UI.bad, weight: 700 });
    for (const [at, len, label, color, bad] of r.items) b += entry(r.y, at, len, label, color, bad);
    b += axis(r.y);
  }
  b += text(x(59) + 2, 236 + 14, t("✗ 59 comes after 100 in the list, and its lines run into the bar at 70", "✗ 59 steht in der Liste nach 100, und ihre Zeilen laufen in den Balken bei 70"), { size: 11.5, fill: UI.bad });
  b += box(x0 - 2, 352, 10 * s, 14, { fill: "#ffffff10", dash: "3 2", stroke: UI.quiet });
  b += text(x0 + 10 * s + 8, 363, t("10 lines in which an entry gets ready: nothing else may be there", "10 Zeilen, in denen sich ein Eintrag vorbereitet: dort darf nichts anderes liegen"), { size: 11.5, fill: UI.quiet });
  b += note(x0 - 30, 378, 700, t(
    "The rules: the entries go down the picture in the order of the list; between two entries there are at least 8 lines,\nbefore a bar or a wave 10, counted from the end of the one before. Copper::new checks them while the program is\ncompiled: a list that breaks them is an error, with a message that says why.",
    "Die Regeln: Die Einträge gehen in der Reihenfolge der Liste das Bild hinunter; zwischen zweien liegen mindestens 8\nZeilen, vor einem Balken oder einer Welle 10, gezählt vom Ende des vorigen. Copper::new prüft sie beim Übersetzen:\nEine Liste, die sie bricht, ist ein Fehler, mit einer Meldung, die sagt, warum.",
  ), { size: 12, color: UI.accent });
  return card(800, 448, t("The copper list's rules", "Die Regeln der Copper-Liste"), t("Each entry needs its lines and some before them. Moving the text means moving what is in its way.", "Jeder Eintrag braucht seine Zeilen und ein paar davor. Wer den Text verschiebt, muss verschieben, was im Weg ist."), b);
}

export default { frame, rows, bar, wave, list };

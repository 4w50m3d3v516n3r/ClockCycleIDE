// The drawing of examples/ui/terminal-wide: 80 columns, two characters in a cell, and what that costs.
import { box, C64, card, line, memory, rich, text, terminal, UI } from "../diagram-kit.mjs";

/** A few of the SDK's letters for 80 columns (c64-ui/font/term80.txt, MIT OR Apache-2.0): 8 lines of 4 dots, `#` a dot. */
const FONT = {
  ".": "..../..../..../..../..../.#../..../....",
  ":": "..../..../.#../..../..../.#../..../....",
  C: "..../.##./#.../#.../#.../.##./..../....",
  d: "..../..#./.##./#.#./#.#./.##./..../....",
  i: "..../.#../..../.#../.#../.#../..../....",
  k: "..../#.../#.../#.#./##../#.#./..../....",
  l: "..../.#../.#../.#../.#../..#./..../....",
  m: "..../..../###./###./#.#./#.#./..../....",
  o: "..../..../.#../#.#./#.#./.#../..../....",
  r: "..../..../#.#./##../#.../#.../..../....",
  s: "..../..../.##./#.../..#./##../..../....",
  t: "..../.#../###./.#../.#../..#./..../....",
  u: "..../..../#.#./#.#./#.#./.##./..../....",
};

/** 16 characters from column `first`, magnified: `px` pixels a dot. `colors`: one for each character, in the order
 * the program writes them; a cell of two takes the colour of the one written last. */
function cells(x, y, px, first, chars, colors, order = [...chars].keys()) {
  let b = box(x, y, 16 * 4 * px, 8 * px, { fill: C64.black });
  const cell = [];
  for (const i of order) if (chars[i] !== " ") cell[Math.floor(i / 2)] = colors[i];
  [...chars].forEach((ch, i) => {
    const rows = (FONT[ch] ?? "").split("/");
    rows.forEach((r, ly) => [...r].forEach((d, lx) => {
      if (d === "#") b += box(x + (i * 4 + lx) * px, y + ly * px, px, px, { fill: cell[Math.floor(i / 2)] });
    }));
  });
  for (let c = 0; c <= 8; c += 1) b += line(x + c * 8 * px, y - 4, x + c * 8 * px, y + 8 * px + 4, { stroke: UI.quiet, width: 1, dash: "2 2" });
  for (let i = 0; i < 16; i += 2) b += text(x + i * 4 * px + 2, y + 8 * px + 16, String(first + i), { size: 10.5, fill: UI.quiet, mono: true });
  return b;
}

const PANEL = [
  [4, 2, "Shop . . . . . . . .", C64.cyan], [4, 24, "Commodore Corner"],
  [5, 2, "Articles . . . . . .", C64.cyan], [5, 24, "1,284"],
  [6, 2, "Value  . . . . . . .", C64.cyan], [6, 24, "38,410.50"],
  [7, 2, "Ordered  . . . . . .", C64.cyan], [7, 24, "12, due Friday"],
  [4, 42, "Drive  . . . . . . .", C64.cyan], [4, 64, "8, 1541-II"],
  [5, 42, "Saved  . . . . . . .", C64.cyan], [5, 64, "1985-06-14"],
  [6, 42, "Sold today . . . . .", C64.cyan], [6, 64, "17"],
  [7, 42, "Below stock  . . . .", C64.cyan], [7, 64, "3 articles"],
  [9, 2, "Choose with a function key, from the menus (RETURN), or type a command:", C64.green],
  [11, 4, "NEW     a new article", C64.yellow], [12, 4, "CHANGE  change one", C64.yellow], [13, 4, "FIND    look for one by its name", C64.yellow],
  [11, 42, "PRINT   the whole list", C64.yellow], [12, 42, "END     leave the program", C64.yellow],
  [15, 2, "Small letters, CAPITALS, the digits 0123456789", C64.lightGray],
];

function wide(t) {
  let b = "";
  const s = 1.35, y0 = 92;
  const term = terminal(50, y0, s, { columns: 80, bar: ["Stock", "Print", "Help"], name: "STOCK 1.0", title: "Inventory - Main Panel", cells: PANEL, keys: "F1=Help F2=Find F3=End F5=New F6=Print F7=Change" });
  b += term.body;
  // Where it lies.
  const mx = 520;
  b += text(mx, y0, t("Where it lies: where the desk's picture lies", "Wo es liegt: wo das Bild des Schreibtischs liegt"), { size: 12.5, weight: 600 });
  const places = [
    [UI.note, "$E000–$FF3F", t("the dots: 320 × 200, under the KERNAL", "die Punkte: 320 × 200, unter dem KERNAL")],
    [UI.warning, "$D000–$D3E7", t("a colour for each cell of 8 × 8 dots,\nunder the I/O chips", "eine Farbe für jede Zelle aus 8 × 8 Punkten,\nunter den I/O-Chips")],
    [UI.pink, "$D400–$DFFF", t("what menus and boxes cover:\n9 bytes for two characters", "was Menüs und Kästen verdecken:\n9 Bytes für zwei Zeichen")],
    [UI.good, "$0400–$07FF", t("the letters, 4 × 8 dots, unpacked from\n512 bytes of the program; the VIC doesn't\nshow the text screen now", "die Buchstaben, 4 × 8 Punkte, ausgepackt\naus 512 Bytes des Programms; den Text-\nbildschirm zeigt der VIC jetzt nicht")],
  ];
  let py = y0 + 24;
  for (const [color, where, what] of places) {
    b += box(mx, py - 12, 4, 16, { fill: color }) + text(mx + 12, py, where, { size: 12, mono: true, fill: color }) + text(mx + 116, py, what, { size: 11.5 });
    py += what.split("\n").length * 15 + 12;
  }
  b += memory(mx, py + 4, 340, [
    { from: 0x0400, to: 0x0800, color: UI.good },
    { from: 0x0801, to: 0xa000, color: UI.accent, text: t("program", "Programm") },
    { from: 0xd000, to: 0xd3e8, color: UI.warning },
    { from: 0xd400, to: 0xe000, color: UI.pink },
    { from: 0xe000, to: 0xff40, color: UI.note },
  ], { ticks: [0x0000, 0x8000, 0xffff] });
  // Two characters in a cell.
  const cy = y0 + 200 * s + 56;
  b += text(40, cy, t("Two characters share a cell of 8 × 8 dots, and so its colour", "Zwei Zeichen teilen sich eine Zelle aus 8 × 8 Punkten und damit ihre Farbe"), { size: 12.5, weight: 600 });
  const px = 4.5, cx = 40;
  const w = Array(16);
  // The terminal's own panel: the value begins in an even column, with spaces in front.
  b += cells(cx, cy + 24, px, 16, " . . .  Commodor", [...w.fill(C64.cyan, 0, 8).fill(C64.white, 8)]);
  b += text(cx + 64 * px + 20, cy + 44, t('line(): the labels to column 21, the value from 24.\nThe cell of columns 22 and 23 is empty: nothing to clash.', 'line(): die Beschriftung bis Spalte 21, der Wert ab 24.\nDie Zelle der Spalten 22 und 23 ist leer: Nichts stößt zusammen.'), { size: 11.5 });
  const red = (from) => [...Array(16)].map((_, i) => (i >= from ? C64.yellow : C64.white));
  b += cells(cx, cy + 96, px, 8, " disks: sold out", red(8));
  b += text(cx + 64 * px + 20, cy + 112, t('write(0, 16, "sold out", Color::Yellow): an even column,\nwith a space in front. ":" stays white.', 'write(0, 16, "sold out", Color::Yellow): eine gerade Spalte,\nmit einem Leerzeichen davor. „:“ bleibt weiß.'), { size: 11.5, fill: UI.good });
  b += cells(cx, cy + 168, px, 8, " disks:sold out ", red(7));
  b += text(cx + 64 * px + 20, cy + 184, t('write(0, 15, "sold out", Color::Yellow): ":" and "s" share\ncolumns 14 and 15, and the colon turns yellow too.', 'write(0, 15, "sold out", Color::Yellow): „:“ und „s“ teilen\nsich die Spalten 14 und 15, und der Doppelpunkt wird auch gelb.'), { size: 11.5, fill: UI.bad });
  // How long.
  const sy = cy + 262;
  b += rich(40, sy, [[t("A character: ", "Ein Zeichen: "), UI.quiet], [t("about 330 cycles", "etwa 330 Takte"), UI.text, 600], [t("     a row of 80: ", "     eine Zeile mit 80: "), UI.quiet], [t("about 26,000", "etwa 26.000"), UI.text, 600], [t(", more than a frame (19,656). Drawing lets interrupts in after every two.", ", mehr als ein Bild (19.656). Beim Zeichnen kommen nach je zwei die Interrupts dran."), UI.quiet]], { size: 12 });
  return card(900, sy + 26, t("80 columns", "80 Spalten"), t("The terminal as a picture of dots, with letters 4 dots wide.", "Das Terminal als Bild aus Punkten, mit Buchstaben von 4 Punkten Breite."), b);
}

export default { wide };

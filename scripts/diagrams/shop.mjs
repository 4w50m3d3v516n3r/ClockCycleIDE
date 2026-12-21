// The drawings of examples/ui/shop: a database on two drives, and one program in both looks.
import { arrow, box, C64, card, code, desk, line, note, rich, text, terminal, UI } from "../diagram-kit.mjs";

/** The articles in the order of their names, after "s" sold one Commodore 64. */
const LIST = [
  ["Commodore 64", "11", "599.00"],
  ["Datasette 1530", "9", "79.00"],
  ["Disk drive 1541-II", "4", "349.00"],
  ["Disks, 10 pieces", "40", "19.90"],
  ["Joystick", "25", "29.90"],
  ["Monitor 1084S", "3", "499.00"],
  ["Mouse 1351", "6", "69.00"],
  ["Programmer's guide", "6", "29.90"],
];

/** A disk drive with the directory of its disk. */
function drive(x, y, number, files, color) {
  let b = box(x, y, 250, 64, { fill: UI.raised, stroke: color, rx: 6 });
  b += box(x + 14, y + 22, 140, 6, { fill: "#000", rx: 2 }) + box(x + 200, y + 40, 14, 6, { fill: C64.red, rx: 1 });
  b += text(x + 14, y + 52, `1541 · ${number}`, { size: 12, mono: true, fill: color, weight: 600 });
  b += box(x, y + 74, 250, 22 + files.length * 18, { fill: C64.blue, rx: 4 });
  files.forEach(([name, kind, what], i) => {
    const fy = y + 92 + i * 18;
    b += text(x + 10, fy, `"${name}"`.padEnd(13) + kind, { size: 12.5, mono: true, fill: C64.lightBlue });
    b += text(x + 262, fy, what, { size: 11.5, fill: UI.quiet });
  });
  return b;
}

function drives(t) {
  let b = "";
  const y0 = 96;
  b += drive(40, y0, 8, [["shop", "prg", t("the program", "das Programm")], ["shop data", "rel", t("the records: articles, customers", "die Datensätze: Artikel, Kunden")]], UI.accent);
  b += drive(40, y0 + 180, 9, [["shop data", "rel", t("page 0: \"I belong to it\"; the indexes", "Seite 0: „Ich gehöre dazu“; die Indizes")]], UI.note);
  // The C64 and its call.
  const cx = 510;
  b += code(cx, y0, ['let memory = ui.memory().expect("the first time");', 'Database::open_on(&[8, 9], "shop data", memory)?'].join("\n"), { size: 11.5, w: 350 });
  b += text(cx, y0 + 66, t("The records go to the drives in turns, the\nindexes to the last one. With [8, 9]: all\nrecords on 8, all indexes on 9. Twice the room\nof one disk; hardly faster, because the C64\ntalks to one drive at a time: they all hang\non one cable.", "Die Datensätze gehen abwechselnd auf die\nLaufwerke, die Indizes auf das letzte. Mit\n[8, 9]: alle Datensätze auf 8, alle Indizes auf 9.\nDoppelt so viel Platz wie eine Diskette; kaum\nschneller, denn der C64 spricht mit einem\nLaufwerk auf einmal: Alle hängen an einem Kabel."), { size: 11.5 });
  // A list's way.
  const ly = y0 + 196;
  b += text(cx, ly, t("A row of the list of articles", "Eine Zeile der Liste der Artikel"), { size: 12.5, weight: 600 });
  b += rich(cx, ly + 24, [["1. ", UI.note, 600], [t("drive 9: the index on name, the next name", "Laufwerk 9: der Index auf name, der nächste Name"), UI.text]], { size: 11.5 });
  b += rich(cx, ly + 44, [["2. ", UI.accent, 600], [t("drive 8: the record that the index points to", "Laufwerk 8: der Datensatz, auf den der Index zeigt"), UI.text]], { size: 11.5 });
  b += note(cx, ly + 64, 300, t("The disks belong together from then on: one\nmissing or in the wrong drive gives\nError::WrongDisk.", "Die Disketten gehören ab dann zusammen:\nEine fehlt oder steckt im falschen Laufwerk:\nError::WrongDisk."), { size: 11.5, color: UI.bad });
  // How the IDE does it.
  const iy = y0 + 370;
  b += text(40, iy, t("Drive 9 in the IDE: one setting in Cargo.toml", "Laufwerk 9 in der IDE: eine Einstellung in Cargo.toml"), { size: 12.5, weight: 600 });
  b += code(40, iy + 14, ["[[package.metadata.c64.disks]]", "drive = 9"].join("\n"), { size: 12, w: 250 });
  const steps = [
    [t("Build", "Erstellen"), t("writes shop.d64 for drive 8\nand an empty shop-9.d64", "schreibt shop.d64 für Laufwerk 8\nund eine leere shop-9.d64")],
    [t("F5, Ctrl+F5", "F5, Strg+F5"), t("start a new VICE with a 1541\nas drive 9 and that disk in it", "starten ein neues VICE mit einer\n1541 als Laufwerk 9 und der Diskette")],
  ];
  steps.forEach(([title, what], i) => {
    const x = 330 + i * 270;
    b += box(x, iy + 14, 250, 62, { fill: UI.raised, stroke: UI.good, rx: 5 }) + text(x + 10, iy + 34, title, { size: 12.5, weight: 600, fill: UI.good }) + text(x + 10, iy + 52, what, { size: 11.5 });
    b += arrow(x - 26, iy + 45, x - 4, iy + 45, { stroke: UI.quiet });
  });
  return card(900, iy + 100, t("One database, two drives", "Eine Datenbank, zwei Laufwerke"), t("The records in drive 8, the indexes in drive 9: the program asks, the database knows where.", "Die Datensätze in Laufwerk 8, die Indizes in Laufwerk 9: Das Programm fragt, die Datenbank weiß, wo."), b);
}

function looks(t) {
  let b = "";
  const s = 1.25, y0 = 112;
  // On the desk.
  b += text(40, y0 - 26, t("const TERMINAL: bool = false;", "const TERMINAL: bool = false;"), { size: 12.5, mono: true, fill: UI.accent });
  const d = desk(50, y0, s, { name: "Shop", menus: ["Shop", "Article"], title: "Articles" });
  b += d.body;
  LIST.forEach(([name, pieces, price], r) => {
    const mid = 41 + r * 11;
    if (r === 0) b += box(d.X(13), d.Y(mid - 5), 283 * s, 10 * s, { fill: "#000" });
    const ink = r === 0 ? C64.white : "#000";
    b += text(d.X(17), d.Y(mid + 3), name, { size: 8 * s, fill: ink }) + text(d.X(178), d.Y(mid + 3), pieces, { size: 8 * s, fill: ink }) + text(d.X(228), d.Y(mid + 3), price, { size: 8 * s, fill: ink });
  });
  // In the terminal.
  b += text(470, y0 - 26, t("const TERMINAL: bool = true;", "const TERMINAL: bool = true;"), { size: 12.5, mono: true, fill: UI.good });
  // The dark row is reversed: black on white, across the whole panel.
  const cells = LIST.slice(1).flatMap(([name, pieces, price], r) => [[5 + r, 1, name], [5 + r, 22, pieces], [5 + r, 28, price]]);
  const term = terminal(480, y0, s, { bar: ["Shop", "Article"], name: "Shop", title: "Articles", cells, keys: "F3=Customers F7=End" });
  b += term.body;
  const [rx, ry] = term.at(4, 0);
  b += box(rx, ry, 40 * term.cw, term.ch, { fill: C64.white });
  for (const [column, words] of [[1, LIST[0][0]], [22, LIST[0][1]], [28, LIST[0][2]]]) {
    b += text(term.at(4, column)[0], ry + term.ch * 0.82, words, { size: term.ch * 1.02, fill: C64.black, mono: true, length: words.length * term.cw });
  }
  // The program.
  const cy = y0 + 200 * s + 34;
  b += code(40, cy, [
    "fn start() {",
    '    if TERMINAL { shop(&mut Terminal::open("Shop")) } else { shop(&mut Desk::open("Shop")) }',
    "}",
    "",
    "fn shop(ui: &mut impl Screen) {",
    "    // ui.browse, ui.form, ui.confirm, ui.message: the same calls for both looks",
  ].join("\n"), { size: 12, w: 820 });
  const rows = [
    ["", t("Desk", "Schreibtisch"), "Terminal"],
    ["ui.memory()", t("the text screen, which nobody sees: free", "der Textbildschirm, den niemand sieht: frei"), t("1 KB of the program's memory", "1 KB vom Speicher des Programms")],
    [t("Sell one: key S", "Sell one: Taste S"), t("S chooses it at once", "S wählt es sofort"), t("type sell and RETURN: letters\nbelong to the command line", "sell tippen und RETURN: Buchstaben\ngehören der Befehlszeile")],
    [t("Key bar", "Tastenleiste"), t("none", "keine"), t("the entries with a function key", "die Einträge mit Funktionstaste")],
    [t("In the program", "Im Programm"), t("only the desk's code", "nur der Code des Schreibtischs"), t("only the terminal's code", "nur der Code des Terminals")],
  ];
  const ty = cy + 146;
  rows.forEach(([what, a, c], i) => {
    const y = ty + i * 24 + (i > 2 ? 14 : 0);
    if (i) b += line(40, y - 16, 860, y - 16, { stroke: UI.line });
    const w = i ? 400 : 600;
    b += text(40, y, what, { size: 12, fill: UI.quiet, mono: i === 1 }) + text(220, y, a, { size: 12, weight: i ? w : 600, fill: i ? UI.text : UI.accent }) + text(540, y, c, { size: 12, weight: i ? w : 600, fill: i ? UI.text : UI.good });
  });
  return card(900, ty + 5 * 24 + 22, t("One program, two looks", "Ein Programm, zwei Gesichter"), t("Written once for impl Screen; a constant chooses the look.", "Einmal für impl Screen geschrieben; eine Konstante wählt das Aussehen."), b);
}

export default { drives, looks };

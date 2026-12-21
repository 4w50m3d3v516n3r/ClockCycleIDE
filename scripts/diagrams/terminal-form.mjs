// The drawing of examples/ui/terminal-form: the same form on the desk and in the terminal.
import { C64, card, code, line, text, terminal, UI } from "../diagram-kit.mjs";
import { form } from "./form.mjs";

/** The fields as the terminal draws them: label, dots up to column 15, the field from column 17 with its width. */
const FIELDS = [
  ["Name", "Disk drive 1541-II", 23],
  ["Kind", "Disk drive", 0],
  ["Price", "349.00", 12],
  ["In stock", "4", 5],
  ["Since", "1988-03-01", 10],
  ["Special offer", "/", 1],
];

/** A label with its dots: the last dot two columns before the field, one in every second column. */
function dotted(label) {
  const cells = Array.from({ length: 15 }, (_, i) => (i < label.length ? label[i] : " "));
  for (let c = 15; c > 1 + label.length; c -= 2) cells[c - 1] = ".";
  return cells.join("").trimEnd();
}

function looks(t) {
  let b = "";
  const s = 1.25, y0 = 112;
  b += text(40, y0 - 26, t("On the desk: Desk::open, desk.form", "Auf dem Schreibtisch: Desk::open, desk.form"), { size: 13, weight: 600, fill: UI.accent });
  b += form(50, y0, s).body;
  b += text(470, y0 - 26, t("In the terminal: Terminal::open, terminal.form", "Im Terminal: Terminal::open, terminal.form"), { size: 13, weight: 600, fill: UI.good });
  const cells = [];
  FIELDS.forEach(([label, value, width], i) => {
    cells.push([4 + i, 1, dotted(label), C64.cyan]);
    cells.push([4 + i, 17, width > 1 ? value.padEnd(width, "_") : value, C64.lightRed]);
  });
  const term = terminal(480, y0, s, { name: "STOCK 1.0", title: "Change an article", cells, keys: "F1=OK  F3=Cancel  RETURN=Next" });
  b += term.body;
  // The cursor in the first field: its first character reversed.
  const [cx, cy] = term.at(4, 17);
  b += `<rect x="${cx}" y="${cy}" width="${term.cw}" height="${term.ch}" fill="${C64.lightRed}"/>` + text(cx, cy + term.ch * 0.82, "D", { size: term.ch * 1.02, fill: C64.black, mono: true, length: term.cw });
  // What is the same, and what differs.
  const cy2 = y0 + 200 * s + 40;
  b += code(40, cy2, [
    "let mut terminal = Terminal::open(\"STOCK 1.0\");   // instead of Desk::open(\"Inventory\")",
    "let ok = terminal.form(\"Change an article\", &mut [   // the same fields, rules and variables",
  ].join("\n"), { size: 12, w: 820 });
  const rows = [
    [t("Fields", "Felder"), t("up to 8", "bis zu 8"), t("up to 16; a label up to 13 characters, a field up to 23", "bis zu 16; eine Beschriftung bis 13 Zeichen, ein Feld bis 23")],
    [t("OK, true", "OK, true"), t("F1, or the button", "F1 oder der Knopf"), t("F1, or RETURN in the last field", "F1 oder RETURN im letzten Feld")],
    [t("Cancel, false", "Cancel, false"), t("RUN/STOP, or the button", "RUN/STOP oder der Knopf"), "F3, RUN/STOP"],
    [t("Empty places", "Leere Stellen"), t("a white box", "ein weißer Kasten"), t("a line at the bottom: 349.00______", "eine Linie unten: 349.00______")],
    ["bool", t("a box with a tick", "ein Kästchen mit Haken"), t("/ for yes, _ for no", "/ für ja, _ für nein")],
    [t("Messages", "Meldungen"), t("below the fields", "unter den Feldern"), t("in row 22, below the panel", "in Zeile 22, unter dem Panel")],
  ];
  const ty = cy2 + 70;
  b += text(40, ty, "", { size: 12 }) + text(200, ty, t("Desk", "Schreibtisch"), { size: 12, weight: 600, fill: UI.accent }) + text(420, ty, "Terminal", { size: 12, weight: 600, fill: UI.good });
  rows.forEach(([what, d, term2], i) => {
    const y = ty + 24 + i * 22;
    b += line(40, y - 15, 860, y - 15, { stroke: UI.line });
    b += text(40, y, what, { size: 12, fill: UI.quiet }) + text(200, y, d, { size: 12 }) + text(420, y, term2, { size: 12 });
  });
  return card(900, ty + 24 + rows.length * 22 + 10, t("One form, two looks", "Ein Formular, zwei Gesichter"), t("The fields and their rules are the program's; the look draws them.", "Die Felder und ihre Regeln sind die des Programms; das Aussehen zeichnet sie."), b);
}

export default { looks };

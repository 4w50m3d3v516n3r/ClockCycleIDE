// The drawings of examples/ui/terminal: the terminal's parts, and the three ways to choose.
import { box, C64, card, code, line, note, text, terminal, UI } from "../diagram-kit.mjs";

const BAR = ["Stock", "Print", "Help"];
const KEYS = "F1=Help F3=End F5=New F6=Print F7=Change";

/** The main panel as the program writes it: whole screen rows, the panel's row + 3. */
const PANEL = [
  [4, 1, "Shop . . . . . . . .", C64.cyan],
  [4, 22, "Commodore Corner"],
  [5, 1, "Articles . . . . . .", C64.cyan],
  [5, 22, "1,284"],
  [6, 1, "Value  . . . . . . .", C64.cyan],
  [6, 22, "38,410.50"],
  [7, 1, "Ordered  . . . . . .", C64.cyan],
  [7, 22, "12, due Friday"],
  [9, 1, "Choose with a function key, from the", C64.green],
  [10, 1, "menus (RETURN), or type a command:", C64.green],
  [12, 3, "NEW     a new article", C64.yellow],
  [13, 3, "CHANGE  change one", C64.yellow],
  [14, 3, "PRINT   the whole list", C64.yellow],
  [15, 3, "END     leave the program", C64.yellow],
];

function parts(t) {
  const s = 1.5, x0 = 50, y0 = 92;
  const term = terminal(x0, y0, s, { bar: BAR, name: "STOCK 1.0", title: "Inventory - Main Panel", cells: PANEL, keys: KEYS });
  let b = term.body;
  const lx = 560;
  const label = (r, c, ly, words, color = UI.warning) => {
    const [px, py] = term.at(r, c);
    const y = py + term.ch / 2;
    return line(px, y, lx - 8, ly + 4, { stroke: color, width: 1.2 }) + `<circle cx="${px}" cy="${y}" r="3" fill="${color}"/>` + text(lx, ly, words, { size: 11.5 });
  };
  b += label(0, 19, y0 - 8, t("the action bar: the menus' titles, and the\nname from Terminal::open(\"STOCK 1.0\")", "die Aktionsleiste: die Titel der Menüs und\nder Name aus Terminal::open(\"STOCK 1.0\")"));
  b += label(2, 32, y0 + 32, t('the panel\'s title: terminal.window("...")', 'der Titel des Panels: terminal.window("...")'), UI.note);
  b += label(4, 38, y0 + 60, t("line(): write(row, 1, label, Color::Cyan),\nthen the value at column 22", "line(): write(row, 1, label, Color::Cyan),\ndann der Wert in Spalte 22"), UI.good);
  b += label(9, 37, y0 + 102, t("terminal.note(6, 1, ...): the colour for notes", "terminal.note(6, 1, ...): die Farbe für Hinweise"), UI.good);
  b += label(13, 22, y0 + 130, t('write(10, 3, "CHANGE ...", Color::Yellow):\na colour of your own', 'write(10, 3, "CHANGE ...", Color::Yellow):\neine eigene Farbe'), UI.good);
  b += label(22, 30, y0 + 214, t('the message row: terminal.say("...")', 'die Meldungszeile: terminal.say("...")'), UI.bad);
  b += label(23, 13, y0 + 242, t("the command line: type a command here", "die Befehlszeile: Hier tippt man einen Befehl"), UI.bad);
  b += label(24, 38, y0 + 270, t("the keys: each entry that has a function key", "die Tasten: jeder Eintrag mit einer Funktionstaste"), UI.bad);
  // The panel's rows beside the screen.
  const [, top] = term.at(3, 0), [, bottom] = term.at(22, 0);
  b += line(x0 - 22, top, x0 - 22, bottom, { stroke: UI.good, width: 1.5 }) + line(x0 - 26, top, x0 - 18, top, { stroke: UI.good, width: 1.5 }) + line(x0 - 26, bottom, x0 - 18, bottom, { stroke: UI.good, width: 1.5 });
  b += text(x0 - 28, (top + bottom) / 2, t("panel rows 0 to 18", "Panel-Zeilen 0 bis 18"), { size: 11, fill: UI.good, anchor: "middle", rotate: -90 });
  // What it costs.
  const ny = y0 + 200 * s + 36;
  b += note(40, ny, 820, t(
    "40 columns × 25 rows: the C64's own text screen at $0400 with the lower-case letters of its ROM. It costs the program no memory,\nand each character has its own colour. The panel's rows count from the panel: text(0, ...) is the screen's row 3.",
    "40 Spalten × 25 Zeilen: der Textbildschirm des C64 bei $0400 mit den Kleinbuchstaben seines ROM. Er kostet das Programm keinen\nSpeicher, und jedes Zeichen hat seine eigene Farbe. Die Zeilen des Panels zählen ab dem Panel: text(0, ...) ist Zeile 3 des Bildschirms.",
  ), { size: 12 });
  return card(900, ny + 70, t("The terminal's parts", "Die Teile des Terminals"), t("The same parts on every panel, from the top.", "Auf jedem Panel dieselben Teile, von oben."), b);
}

/** The menu "Stock" open, as the terminal draws it: a frame under the reversed title, numbered entries with their keys. */
function openMenu(term, chosen) {
  const { at, cw, ch } = term;
  const entries = [["New article", "F5"], ["Change ...", "F7"], ["End", "F3"]];
  const [tx, ty] = at(0, 1);
  let b = box(tx - cw * 0.5, ty, cw * 6, ch, { fill: C64.white }) + text(tx, ty + ch * 0.82, "Stock", { size: ch * 1.02, fill: "#000", mono: true, length: 5 * cw });
  const [fx, fy] = at(1, 0);
  b += box(fx + cw / 2, fy + ch / 2, cw * 21, ch * 3.6, { fill: "#000", stroke: C64.lightBlue, width: 2 });
  entries.forEach(([words, key], i) => {
    const [ex, ey] = at(2 + i, 1);
    const ink = i === chosen ? "#000" : C64.white;
    if (i === chosen) b += box(ex, ey, cw * 20, ch, { fill: C64.white });
    const entry = `${i + 1}. ${words}`;
    b += text(ex + cw, ey + ch * 0.82, entry, { size: ch * 1.02, fill: ink, mono: true, length: entry.length * cw }) + text(at(0, 18)[0], ey + ch * 0.82, key, { size: ch * 1.02, fill: ink, mono: true, length: 2 * cw });
  });
  return b;
}

function ways(t) {
  let b = "";
  const s = 1.2, y0 = 110;
  // The menus.
  const left = terminal(50, y0, s, { bar: BAR, name: "STOCK 1.0", title: "Inventory - Main Panel", cells: PANEL, keys: KEYS });
  b += text(40, y0 - 24, t("1. The menus", "1. Die Menüs"), { size: 13, weight: 600, fill: UI.note });
  b += left.body + openMenu(left, 1);
  // A command.
  const right = terminal(480, y0, s, { bar: BAR, name: "STOCK 1.0", title: "Inventory - Main Panel", cells: [...PANEL, [22, 0, "Unknown command: zz", C64.orange]], keys: KEYS });
  b += text(470, y0 - 24, t("2. A command", "2. Ein Befehl"), { size: 13, weight: 600, fill: UI.warning });
  b += right.body;
  const [cx, cy] = right.at(23, 13);
  b += box(cx, cy, right.cw * 3, right.ch, { fill: C64.black }) + text(cx, cy + right.ch * 0.82, "zz", { size: right.ch * 1.02, fill: C64.white, mono: true, length: 2 * right.cw }) + box(cx + right.cw * 2, cy, right.cw, right.ch, { fill: C64.lightRed });
  const ty = y0 + 200 * s + 30;
  b += text(40, ty, t(
    "←, cursor up, or RETURN on an empty command\nline opens the first menu. The cursor keys go\nthrough it and to the others; RETURN or the\nentry's number (1, 2, 3) chooses, RUN/STOP closes.",
    "←, Cursor hoch oder RETURN auf einer leeren\nBefehlszeile öffnet das erste Menü. Die Cursortasten\ngehen hindurch und zu den anderen; RETURN oder die\nNummer des Eintrags (1, 2, 3) wählt, RUN/STOP schließt.",
  ), { size: 12 });
  b += text(470, ty, t(
    "The first word of an entry, and RETURN: new,\nCHANGE, Print or end. Small or capital letters\nare the same. A word that no entry has gives a\nmessage, and nothing happens.",
    "Das erste Wort eines Eintrags und RETURN: new,\nCHANGE, Print oder end. Klein- und Großbuchstaben\nsind gleich. Ein Wort, das kein Eintrag hat, gibt\neine Meldung, und nichts passiert.",
  ), { size: 12 });
  // Function keys and the pointer.
  const ky = ty + 90;
  b += text(40, ky, t("3. A function key", "3. Eine Funktionstaste"), { size: 13, weight: 600, fill: UI.good });
  b += text(40, ky + 22, t(
    "The key bar shows each entry that has one: F6 chooses \"Print the list\" at once. Letters can't be an entry's key here:\nthey belong to the command line. A joystick in port 2 or a 1351 mouse in port 1 clicks at titles, entries and F6=Print.",
    "Die Tastenleiste zeigt jeden Eintrag, der eine hat: F6 wählt „Print the list“ sofort. Buchstaben können hier keine Taste\neines Eintrags sein: Sie gehören der Befehlszeile. Ein Joystick in Port 2 oder eine Maus 1351 in Port 1 klickt auf Titel,\nEinträge und F6=Print.",
  ), { size: 12 });
  // Themes.
  const hy = ky + 92;
  b += text(40, hy, t("Other colours: terminal.set_theme(...)", "Andere Farben: terminal.set_theme(...)"), { size: 13, weight: 600 });
  const themes = [
    ["Theme::TERMINAL", [C64.cyan, C64.white, C64.lightRed, C64.blue]],
    ["Theme::GREEN", [C64.green, C64.green, C64.lightGreen, C64.green]],
    ["Theme::AMBER", [C64.orange, C64.orange, C64.yellow, C64.brown]],
  ];
  themes.forEach(([name, [label, value, field, rule]], i) => {
    const x = 40 + i * 280;
    b += box(x, hy + 14, 260, 62, { fill: C64.black, rx: 4 });
    b += text(x + 10, hy + 34, "Shop . . . .", { size: 12, mono: true, fill: label }) + text(x + 118, hy + 34, "Commodore", { size: 12, mono: true, fill: value });
    b += line(x + 10, hy + 44, x + 250, hy + 44, { stroke: rule, dash: "4 3" });
    b += text(x + 10, hy + 64, "Command ===>", { size: 12, mono: true, fill: label }) + box(x + 112, hy + 54, 8, 12, { fill: field });
    b += text(x, hy + 94, name, { size: 11.5, mono: true, fill: UI.quiet });
  });
  b += code(40, hy + 112, ["terminal.set_theme(ui::Theme::GREEN);", "terminal.set_theme(ui::Theme { message: Color::LightGreen, ..ui::Theme::TERMINAL });"].join("\n"), { size: 12, w: 820 });
  return card(900, hy + 180, t("Three ways to choose", "Drei Wege zu wählen"), t("The menus, a command, or a function key: choose() gives the same action for each.", "Die Menüs, ein Befehl oder eine Funktionstaste: choose() gibt für jeden dieselbe Aktion."), b);
}

export default { parts, ways };

// The drawings of examples/ui/desk: the desk's parts and its memory, and how choose() and the menus work.
import { arrow, box, C64, card, code, desk, line, memory, note, rich, text, UI } from "../diagram-kit.mjs";

const ARTICLES = ["Floppy disks, box of ten", "Joystick, two buttons", "Datasette 1530", "Printer ribbon MPS 801", "Disk drive 1541-II", "Colour monitor 1702"];

/** A label at the right with a line to a point of the desk. */
function label(px, py, lx, ly, words, color = UI.warning) {
  return line(px, py, lx - 6, ly - 4, { stroke: color, width: 1.2 }) + `<circle cx="${px}" cy="${py}" r="3" fill="${color}"/>` + text(lx, ly, words, { size: 12, fill: UI.text });
}

function parts(t) {
  const s = 1.5, x0 = 50, y0 = 92;
  const d = desk(x0, y0, s, { name: "Inventory", menus: ["Stock", "Program"], title: "Articles", rows: ARTICLES.map((a, i) => [i + 1, 8, a]) });
  let b = d.body;
  const lx = 560;
  b += label(d.X(18), d.Y(6), lx, y0 + 6, t('the menus\' titles: Menu::new("Stock", ...)', 'die Titel der Menüs: Menu::new("Stock", ...)'));
  b += label(d.X(300), d.Y(6), lx, y0 + 40, t('the program\'s name: Desk::open("Inventory")', 'der Name des Programms: Desk::open("Inventory")'));
  b += label(d.X(156), d.Y(27), lx, y0 + 74, t('a window: desk.window("Articles"),\nalways at the same place', 'ein Fenster: desk.window("Articles"),\nimmer an derselben Stelle'));
  b += label(d.X(16), d.Y(36 + 11 + 5), lx, y0 + 124, t("desk.text(1, 8, ...): row 1 of 0 to 13,\n8 dots from the window's left edge", "desk.text(1, 8, ...): Zeile 1 von 0 bis 13,\n8 Punkte vom linken Rand des Fensters"));
  b += label(d.X(150), d.Y(36 + 6 * 11 + 5), lx, y0 + 178, t('after "Delete the last ...": desk.text(6, 8, "")\nempties row 6', 'nach „Delete the last ...“: desk.text(6, 8, "")\nleert Zeile 6'));
  b += label(d.X(306), d.Y(150), lx, y0 + 228, t("the shadow: the desk draws it", "der Schatten: der Schreibtisch zeichnet ihn"));
  b += text(lx, y0 + 268, t("320 × 200 dots, black on white: the VIC's\nbitmap mode. Letters of different widths,\n9 lines high, a row every 11 lines.", "320 × 200 Punkte, schwarz auf weiß: der\nBitmap-Modus des VIC. Buchstaben verschiedener\nBreite, 9 Zeilen hoch, alle 11 Zeilen eine Zeile."), { size: 11.5, fill: UI.quiet });
  // Where it lies.
  const my = y0 + 200 * s + 70;
  b += text(40, my - 14, t("Where the desk lies: where it costs the program nothing", "Wo der Schreibtisch liegt: wo er das Programm nichts kostet"), { size: 12.5, weight: 600 });
  b += memory(40, my, 820, [
    { from: 0x0400, to: 0x0800, color: UI.quiet },
    { from: 0x0801, to: 0x9000, color: UI.accent, text: t("your program", "dein Programm") },
    { from: 0xd000, to: 0xd3e8, color: UI.warning },
    { from: 0xd400, to: 0xe000, color: UI.pink },
    { from: 0xe000, to: 0xff40, color: UI.note, text: t("dots", "Punkte") },
  ], { ticks: [0x0000, 0x4000, 0x8000, 0xc000, 0xffff] });
  const sx = (a) => 40 + (a / 0x10000) * 820;
  b += text(sx(0x0400), my + 74, t("$0400: the text screen,\nnobody sees it now", "$0400: der Textbildschirm,\nden jetzt niemand sieht"), { size: 11.5, fill: UI.quiet });
  b += text(sx(0xd000) - 30, my + 74, t("$D000: the colours,\nunder the I/O chips", "$D000: die Farben,\nunter den I/O-Chips"), { size: 11.5, fill: UI.warning, anchor: "end" });
  b += text(sx(0xd400) - 30, my + 112, t("$D400–$DFFF: 3 KB for what an open menu or box covers", "$D400–$DFFF: 3 KB für das, was ein offenes Menü oder ein Kasten verdeckt"), { size: 11.5, fill: UI.pink, anchor: "end" });
  b += text(860, my + 74, t("$E000: the dots,\nunder the KERNAL", "$E000: die Punkte,\nunter dem KERNAL"), { size: 11.5, fill: UI.note, anchor: "end" });
  b += line(sx(0xd000) + 2, my + 36, sx(0xd000) - 26, my + 62, { stroke: UI.warning }) + line(sx(0xd800), my + 36, sx(0xd400) - 26, my + 100, { stroke: UI.pink }) + line(sx(0xf000), my + 36, 820, my + 60, { stroke: UI.note });
  return card(900, my + 130, t("The desk's parts", "Die Teile des Schreibtischs"), t("What the program says, and what the SDK draws from it.", "Was das Programm sagt und was das SDK daraus zeichnet."), b);
}

function choose(t) {
  let b = "";
  const y0 = 100;
  // The loop.
  b += code(40, y0, [
    "loop {",
    "    // the rows",
    "    desk.text(i as u8 + 1, 8, ...);",
    "    match desk.choose(MENUS) {",
    "        Action::Delete => ...",
    "        Action::Fill => ...",
    "        Action::About => ...",
    "        Action::End => return,",
    "    }",
    "}",
  ].join("\n"), { size: 12.5, w: 330 });
  b += note(40, y0 + 220, 330, t(
    "choose waits: only the menus run\nmeanwhile. It gives the action of the\nentry that was chosen, a copy of it.\nmatch does what it says; then the loop\ndraws the rows again and waits again.",
    "choose wartet: Solange laufen nur die\nMenüs. Es gibt die Aktion des gewählten\nEintrags, eine Kopie davon. match tut,\nwas sie sagt; dann zeichnet die Schleife\ndie Zeilen neu und wartet wieder.",
  ), { size: 12 });
  // The ways to choose.
  const x1 = 410;
  b += text(x1, y0 + 4, t("Three ways to choose \"Fill it up again\"", "Drei Wege, „Fill it up again“ zu wählen"), { size: 12.5, weight: 600 });
  const ways = [
    [UI.good, t("The keys", "Die Tasten"), t("RETURN, cursor down or ← opens the first menu.\nThe cursor keys go through it and to the others,\nRETURN chooses, RUN/STOP closes the menu.", "RETURN, Cursor runter oder ← öffnet das erste Menü.\nDie Cursortasten gehen hindurch und zu den anderen,\nRETURN wählt, RUN/STOP schließt das Menü.")],
    [UI.warning, t("The entry's key", "Die Taste des Eintrags"), t("F3, also while the menus are closed:\nEntry::new(\"Fill it up again\", Key::F(3), Action::Fill)", "F3, auch während die Menüs geschlossen sind:\nEntry::new(\"Fill it up again\", Key::F(3), Action::Fill)")],
    [UI.note, t("The pointer", "Der Zeiger"), t("A joystick in port 2 or a 1351 mouse in port 1.\nIt appears when it moves; fire or the left button\nclicks at a title, then at an entry.", "Ein Joystick in Port 2 oder eine Maus 1351 in Port 1.\nEr erscheint, wenn er sich bewegt; Feuer oder die\nlinke Taste klickt auf einen Titel, dann auf einen Eintrag.")],
  ];
  ways.forEach(([color, title, what], i) => {
    const y = y0 + 22 + i * 92;
    b += box(x1, y, 450, 80, { fill: UI.raised, stroke: color, rx: 5 });
    b += text(x1 + 12, y + 22, title, { size: 12.5, weight: 600, fill: color });
    b += text(x1 + 12, y + 42, what, { size: 11.5 });
  });
  // The question.
  const qy = y0 + 310;
  const d = desk(x1 + 10, qy, 1.05, { name: "Inventory", menus: ["Stock", "Program"], title: "Articles", frame: 6 });
  b += d.body;
  // The box of confirm(), in the middle of the screen: 26 columns.
  const bx = d.X(56), by = d.Y(64), bw = 208 * 1.05, bh = 70 * 1.05;
  b += box(bx + 4, by + 4, bw, bh, { fill: "#000" }) + box(bx, by, bw, bh, { fill: C64.white, stroke: "#000", width: 1.2 });
  b += text(bx + bw / 2, by + 13, "Delete", { size: 9, anchor: "middle", fill: "#000", weight: 600 });
  b += text(bx + 10, by + 30, "Really delete the last article?\nYour customers may miss it.", { size: 8.5, fill: "#000" });
  b += box(bx + 22, by + bh - 20, 68, 13, { fill: C64.white, stroke: "#000" }) + text(bx + 56, by + bh - 10, "Delete", { size: 8.5, anchor: "middle", fill: "#000" });
  b += box(bx + bw - 90, by + bh - 20, 68, 13, { fill: "#000" }) + text(bx + bw - 56, by + bh - 10, "Cancel", { size: 8.5, anchor: "middle", fill: C64.white });
  b += arrow(bx + bw + 70, by + bh + 30, bx + bw - 40, by + bh - 4, { stroke: UI.bad });
  b += note(40, qy + 20, 330, t(
    'desk.confirm("Delete", "Really ...", "Delete")\ngives true only for "Delete". "Cancel" is\nchosen at first: RETURN once too often\ndeletes nothing. RUN/STOP and ← are\n"Cancel" too.',
    'desk.confirm("Delete", "Really ...", "Delete")\ngibt nur für „Delete“ true. „Cancel“ ist\nzuerst gewählt: Einmal RETURN zu viel\nlöscht nichts. RUN/STOP und ← sind\nauch „Cancel“.',
  ), { color: UI.bad, size: 12 });
  b += text(bx + bw + 74, by + bh + 34, t("chosen at first", "zuerst gewählt"), { size: 11.5, fill: UI.bad });
  return card(900, qy + 230 + 50, t("Menus, keys and a question", "Menüs, Tasten und eine Frage"), t("How the program waits for people, and what it gets back.", "Wie das Programm auf Menschen wartet und was es zurückbekommt."), b);
}

export default { parts, choose };

// The drawings of examples/ui/stock: the database on the disk and in memory, and how browse() shows a list of it.
import { arrow, box, C64, card, code, desk, line, note, rich, text, UI } from "../diagram-kit.mjs";

/** The articles in the order of their names, with pieces and price, as the list shows them. */
const SORTED = [
  ["Commodore 64", "12", "599.00"],
  ["Datasette 1530", "9", "79.00"],
  ["Disk drive 1541-II", "4", "349.00"],
  ["Disks, 10 pieces", "40", "19.90"],
  ["Final Cartridge", "7", "89.00"],
  ["Joystick", "25", "29.90"],
  ["Light pen", "4", "49.00"],
  ["Modem 1660", "5", "99.00"],
  ["Monitor 1084S", "3", "499.00"],
  ["Mouse 1351", "6", "69.00"],
  ["Paddles", "8", "19.90"],
  ["Power supply", "15", "39.00"],
  ["Printer MPS 803", "2", "399.00"],
  ["Programmer's guide", "6", "29.90"],
];

function disk(t) {
  let b = "";
  const y0 = 92;
  // The disk's directory.
  b += text(40, y0, t("The disk in drive 8", "Die Diskette in Laufwerk 8"), { size: 12.5, weight: 600 });
  b += box(40, y0 + 12, 300, 92, { fill: C64.blue, rx: 4 });
  const dir = (r, s, color = C64.lightBlue) => text(52, y0 + 34 + r * 18, s, { size: 13, mono: true, fill: color });
  b += dir(0, '0 "shop            " 01 2a', C64.lightBlue);
  b += dir(1, '152  "stock"          prg');
  b += dir(2, '...  "stock data"     rel', C64.white);
  b += dir(3, "...  blocks free.");
  b += note(40, y0 + 118, 300, t(
    "The program and the database are\nfiles on the same disk. A database\nnamed \"stock\" would find the program\nand say NoDatabase: with a space,\nits name can't be a program's.",
    "Das Programm und die Datenbank sind\nDateien auf derselben Diskette. Eine\nDatenbank „stock“ fände das Programm\nund sagte NoDatabase: Mit Leerzeichen\nkann ihr Name kein Programmname sein.",
  ), { size: 12, color: UI.warning });
  // The relative file: pages of 254 bytes.
  const fx = 380;
  b += text(fx, y0, t('"stock data": one relative file, a block of 254 bytes for each page', "„stock data“: eine relative Datei, ein Block mit 254 Bytes für jede Seite"), { size: 12.5, weight: 600 });
  const parts = [
    [90, UI.pink, t("catalogue", "Katalog"), t("pages 0, 1", "Seiten 0, 1")],
    [130, UI.warning, t("journal", "Journal"), "2–25"],
    [260, UI.accent, t("records, indexes, free pages", "Datensätze, Indizes, freie Seiten"), t("26 and on", "ab 26")],
  ];
  let at = fx;
  // Not to scale: the catalogue has 2 pages, the journal 24, and the rest grows as records come.
  for (const [w, color, words, numbers] of parts) {
    b += box(at, y0 + 14, w - 2, 30, { fill: color, rx: 3 });
    if (w > 60) b += text(at + w / 2, y0 + 34, words, { size: 11.5, fill: "#000", anchor: "middle", weight: 600 });
    b += text(at + 2, y0 + 60, numbers, { size: 11, fill: UI.quiet, mono: true });
    at += w;
  }
  b += text(fx, y0 + 82, t("The catalogue is there twice and is written in turns: one is always whole. It knows\nthe tables, where they begin and how many records they have: count() reads nothing.", "Den Katalog gibt es zweimal, abwechselnd geschrieben: Einer ist immer ganz. Er kennt\ndie Tabellen, wo sie anfangen und wie viele Datensätze sie haben: count() liest nichts."), { size: 11.5, fill: UI.pink });
  b += text(fx, y0 + 124, t("A change goes into the journal first. save() writes it, mostly one block: from then on\nnot even a power cut takes it away. The pages themselves follow later, at close() too.", "Eine Änderung kommt zuerst ins Journal. save() schreibt es, meist einen Block: Ab dann\nnimmt sie nicht einmal ein Stromausfall weg. Die Seiten selbst folgen später, auch bei close()."), { size: 11.5, fill: UI.warning });
  // How a record is found.
  const ty = y0 + 190;
  b += text(fx, ty, t('An index on name: like the one at the end of a book, with an index of its own', "Ein Index auf name: wie der am Ende eines Buchs, mit einem eigenen Index"), { size: 12.5, weight: 600 });
  const node = (x, y, w, rows, color, title) => {
    let s = box(x, y, w, 18 + rows.length * 16, { fill: UI.raised, stroke: color, rx: 4 }) + text(x + 8, y + 14, title, { size: 11, fill: color, weight: 600 });
    rows.forEach((r, i) => (s += text(x + 8, y + 31 + i * 16, r, { size: 11.5, mono: true })));
    return s;
  };
  b += node(fx, ty + 16, 150, [31, 32, 33].map((n, i) => `${"AJP"[i]} … → ${t("page", "Seite")} ${n}`), UI.note, t("1. index of the index", "1. Index des Index"));
  b += node(fx + 180, ty + 16, 140, ["Joystick", "Light pen", "Modem 1660", "Monitor 1084S", "Mouse 1351"], UI.note, t("2. a page of the index", "2. eine Seite des Index"));
  b += node(fx + 350, ty + 16, 130, ["Monitor 1084S", "  pieces 3", "  price 499.00"], UI.good, t("3. the record", "3. der Datensatz"));
  b += arrow(fx + 150, ty + 63, fx + 178, ty + 63, { stroke: UI.note }) + arrow(fx + 320, ty + 95, fx + 348, ty + 50, { stroke: UI.good });
  b += text(fx, ty + 132, t("Three blocks of hundreds, about 1.5 seconds with a 1541; from memory 0.03.", "Drei Blöcke von Hunderten, etwa 1,5 Sekunden mit einer 1541; aus dem Speicher 0,03."), { size: 11.5, fill: UI.quiet });
  // Memory.
  const my = ty + 170;
  b += text(40, my, t("In the C64: data::Memory::<12>, 12 pages of 256 bytes, 3 KB", "Im C64: data::Memory::<12>, 12 Seiten zu 256 Bytes, 3 KB"), { size: 12.5, weight: 600 });
  const kept = ["0", "2", "26", "31", "32", "57", "33", "40", "", "", "", ""];
  kept.forEach((p, i) => {
    const x = 40 + i * 68;
    b += box(x, my + 12, 62, 34, { fill: p ? UI.raised : "none", stroke: p ? UI.accent : UI.line, rx: 3, dash: p ? undefined : "3 3" });
    if (p) b += text(x + 31, my + 34, t(`page ${p}`, `Seite ${p}`), { size: 11.5, anchor: "middle" });
  });
  b += text(40, my + 70, t("What was read stays here as long as there is room: mostly only the last one or two blocks come from the disk.\nMore pages make it faster, and cost the program memory.", "Was gelesen wurde, bleibt hier, solange Platz ist: Meist kommen nur die letzten ein, zwei Blöcke von der Diskette.\nMehr Seiten machen es schneller und kosten das Programm Speicher."), { size: 11.5, fill: UI.quiet });
  // How long.
  const hy = my + 120;
  const times = [
    [t("making it, the first time", "anlegen, beim ersten Mal"), "27 s"],
    [t("opening it later", "später öffnen"), "3 s"],
    [t("a row of the list", "eine Zeile der Liste"), "0.9 s"],
    ["add", t("0.7 to 3 s", "0,7 bis 3 s")],
    ["save", "1.5 s"],
    [t("close, after many changes", "close, nach vielen Änderungen"), "17 s"],
  ];
  b += text(40, hy, t("How long it takes with a 1541 (the SDK's measurements)", "Wie lange es mit einer 1541 dauert (die Messungen des SDK)"), { size: 12.5, weight: 600 });
  times.forEach(([what, s], i) => {
    const x = 40 + (i % 3) * 280, y = hy + 26 + Math.floor(i / 3) * 22;
    b += rich(x, y, [[what + "  ", UI.text], [t(s, s.replace(".", ",")), UI.good, 600]], { size: 12 });
  });
  return card(900, hy + 70, t("The database", "Die Datenbank"), t("One file on the disk, a few pages of it in memory.", "Eine Datei auf der Diskette, ein paar Seiten davon im Speicher."), b);
}

function browse(t) {
  let b = "";
  const s = 1.4, x0 = 50, y0 = 92;
  const d = desk(x0, y0, s, { name: "Shop", menus: ["Stock"], title: "Articles" });
  b += d.body;
  const dark = 1;
  SORTED.forEach(([name, pieces, price], r) => {
    const mid = 41 + r * 11;
    if (r === dark) b += box(d.X(13), d.Y(mid - 5), 283 * s, 10 * s, { fill: "#000" });
    const ink = r === dark ? C64.white : "#000";
    b += text(d.X(17), d.Y(mid + 3), name, { size: 8 * s, fill: ink }) + text(d.X(178), d.Y(mid + 3), pieces, { size: 8 * s, fill: ink }) + text(d.X(228), d.Y(mid + 3), price, { size: 8 * s, fill: ink });
  });
  // The labels.
  const lx = 540;
  const label = (px, py, ly, words, color = UI.warning) => line(px, py, lx - 8, ly + 4, { stroke: color, width: 1.2 }) + `<circle cx="${px}" cy="${py}" r="3" fill="${color}"/>` + text(lx, ly, words, { size: 11.5 });
  b += label(d.X(60), d.Y(41 + 3), y0 - 6, t("row.text(0, &article.name): the name at\nthe row's beginning", "row.text(0, &article.name): der Name am\nAnfang der Zeile"));
  b += label(d.X(182), d.Y(41 + 2 * 11), y0 + 40, t("row.value(170, &article.pieces):\n170 dots further", "row.value(170, &article.pieces):\n170 Punkte weiter"));
  b += label(d.X(240), d.Y(41 + 3 * 11), y0 + 86, t("row.value(220, &article.price): Money\nshows itself as 19.90", "row.value(220, &article.price): Money\nzeigt sich als 19.90"));
  b += label(d.X(290), d.Y(41 + dark * 11), y0 + 132, t("the dark row: cursor up and down, or a\nclick. Its Id comes back with the action.", "die dunkle Zeile: Cursor hoch und runter\noder ein Klick. Ihre Id kommt mit der Aktion."), UI.good);
  b += label(d.X(150), d.Y(41 + 13 * 11 + 4), y0 + 178, t("14 rows. Cursor down at the last one: the\nrows move up, one more record is read.", "14 Zeilen. Cursor runter in der letzten: Die\nZeilen rücken hoch, ein Datensatz mehr wird gelesen."), UI.note);
  b += text(lx, y0 + 234, t("The picture keeps the rows. In memory there\nare only their Ids and two places in the list,\nat the top row and at the bottom one.", "Das Bild bewahrt die Zeilen auf. Im Speicher\nsind nur ihre Ids und zwei Stellen in der\nListe, an der obersten und der untersten Zeile."), { size: 11.5, fill: UI.quiet });
  // The loop.
  const cy = y0 + 200 * s + 40;
  b += text(40, cy, t("The program's loop", "Die Schleife des Programms"), { size: 12.5, weight: 600 });
  const steps = [
    [UI.accent, "shop.all(Article::name)", t("all articles, sorted by\nname. Nothing is read yet.", "alle Artikel, nach Namen\nsortiert. Noch nichts gelesen.")],
    [UI.note, 'desk.browse("Articles", ...)', t("shows them and waits for\nthe menus: RETURN, ← or F1.", "zeigt sie und wartet auf die\nMenüs: RETURN, ← oder F1.")],
    [UI.good, "(Action::Sell, Some(id))", t("what was chosen, and the\nId of the dark row", "was gewählt wurde, und die\nId der dunklen Zeile")],
    [UI.warning, "shop.update(id, &article)", t("does it. Then a new list,\nwhich shows the change.", "tut es. Dann eine neue Liste,\ndie die Änderung zeigt.")],
  ];
  const w = 196, gap = 12;
  steps.forEach(([color, call, what], i) => {
    const x = 40 + i * (w + gap);
    b += box(x, cy + 14, w, 66, { fill: UI.raised, stroke: color, rx: 5 });
    b += text(x + 8, cy + 32, call, { size: 10.5, mono: true, fill: color });
    b += text(x + 8, cy + 50, what, { size: 11.5 });
    if (i) b += arrow(x - gap, cy + 47, x - 1, cy + 47, { stroke: UI.quiet, head: 5 });
  });
  b += line(40 + 3 * (w + gap) + w / 2, cy + 80, 40 + 3 * (w + gap) + w / 2, cy + 98, { stroke: UI.quiet, width: 1.5 }) + line(40 + 3 * (w + gap) + w / 2, cy + 98, 40 + w / 2, cy + 98, { stroke: UI.quiet, width: 1.5 }) + arrow(40 + w / 2, cy + 98, 40 + w / 2, cy + 82, { stroke: UI.quiet });
  return card(900, cy + 118, t("A list from the database", "Eine Liste aus der Datenbank"), t("What browse shows, what it keeps, and what it gives back.", "Was browse zeigt, was es aufbewahrt und was es zurückgibt."), b);
}

export default { disk, browse };

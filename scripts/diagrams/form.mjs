// The drawings of examples/ui/form: a field for each variable, and what happens when somebody leaves one.
import { arrow, box, C64, card, code, desk, line, note, text, UI } from "../diagram-kit.mjs";

/** The form as the desk draws it: the label at dot 20, the boxes from dot 111, a field every 15 lines from line 45
 * (its middle); a box as wide as its type needs. */
const FIELDS = [
  ["Name", 136, "Disk drive 1541-II"],
  ["Kind", 112, "Disk drive"],
  ["Price", 72, "349.00"],
  ["In stock", 40, "4"],
  ["Since", 64, "1988-03-01"],
  ["Special offer", 16, "✓"],
];

/** The form on a desk, at `s` pixels a dot; `cursor`: the field with the cursor; `message`: the line below the fields.
 * terminal-form.mjs shows it beside the terminal's. */
export function form(x, y, s, { cursor = 0, values = {}, message = "" } = {}) {
  const d = desk(x, y, s, { name: "Inventory", title: "Change an article" });
  let b = d.body;
  const ink = "#000";
  FIELDS.forEach(([label, w, value], i) => {
    const mid = 45 + i * 15;
    const v = values[i] ?? value;
    b += text(d.X(20), d.Y(mid + 3), label, { size: 8 * s, fill: ink });
    const on = i === cursor;
    b += box(d.X(111), d.Y(mid - 6), w * s, 12 * s, { fill: on ? ink : C64.white, stroke: ink, width: s * 0.8 });
    b += text(d.X(w > 16 ? 114 : 115), d.Y(mid + 3), v, { size: 8 * s, fill: on ? C64.white : ink });
  });
  if (message) b += text(d.X(16), d.Y(159), message, { size: 8 * s, fill: ink });
  for (const [bx, label] of [[73, "OK"], [176, "Cancel"]]) {
    b += box(d.X(bx), d.Y(173), 72 * s, 12 * s, { fill: C64.white, stroke: ink, width: s * 0.8 }) + text(d.X(bx + 36), d.Y(182), label, { size: 8 * s, fill: ink, anchor: "middle" });
  }
  return { body: b, X: d.X, Y: d.Y };
}

function fields(t) {
  const s = 1.5, x0 = 50, y0 = 92;
  const f = form(x0, y0, s);
  let b = f.body;
  const lx = 560;
  const labels = [
    [UI.warning, 'ui::checked("Name", &mut name, ...)', t("Text<24>: up to 24 letters. Empty: \"Every\narticle needs a name.\" The cursor is here.", "Text<24>: bis zu 24 Buchstaben. Leer: „Every\narticle needs a name.“ Hier ist der Cursor.")],
    [UI.note, 'ui::choice("Kind", &mut kind, &KINDS)', t("one of 4 names; kind is its number, 1.\nThe space bar, ← and → go through them.", "einer von 4 Namen; kind ist seine Nummer, 1.\nLeertaste, ← und → gehen durch sie.")],
    [UI.good, 'ui::field("Price", &mut price)', t("Money: shown as 349.00, kept as 34900\ncents. Digits and one point.", "Money: als 349.00 gezeigt, als 34900\nCent aufbewahrt. Ziffern und ein Punkt.")],
    [UI.warning, 'ui::checked("In stock", &mut pieces, ...)', t("u16: digits only, up to 65535;\nthe rule allows up to 999.", "u16: nur Ziffern, bis 65535;\ndie Regel erlaubt bis 999.")],
    [UI.good, 'ui::field("Since", &mut since)', t("Date: a day like 1988-03-01, or nothing.", "Date: ein Tag wie 1988-03-01, oder nichts.")],
    [UI.good, 'ui::field("Special offer", &mut offer)', t("bool: a box to tick, with the space\nbar or a click.", "bool: ein Kästchen zum Ankreuzen, mit\nder Leertaste oder einem Klick.")],
  ];
  labels.forEach(([color, call, what], i) => {
    const [, w] = FIELDS[i];
    const px = f.X(111 + w + 3), py = f.Y(45 + i * 15);
    const ly = y0 - 8 + i * 51;
    b += line(px, py, lx - 8, ly + 4, { stroke: color, width: 1.2 }) + `<circle cx="${px}" cy="${py}" r="3" fill="${color}"/>`;
    b += text(lx, ly, call, { size: 11.5, mono: true, fill: color }) + text(lx, ly + 17, what, { size: 11.5 });
  });
  const by = y0 + 6 * 51;
  b += line(f.X(250), f.Y(179), lx - 8, by + 4, { stroke: UI.quiet, width: 1.2 }) + `<circle cx="${f.X(250)}" cy="${f.Y(179)}" r="3" fill="${UI.quiet}"/>`;
  b += text(lx, by, t("OK or F1: form gives true.\nCancel or RUN/STOP: false.", "OK oder F1: form gibt true.\nCancel oder RUN/STOP: false."), { size: 11.5 });
  // The type decides.
  const cy = y0 + 200 * s + 56;
  b += code(40, cy, [
    "let mut pieces = 4u16;",
    "// the field's type is the variable's: u16",
    'ui::checked("In stock", &mut pieces, |n| *n <= 999, "The shelf has room for 999."),',
  ].join("\n"), { size: 12, w: 820 });
  b += note(40, cy + 82, 820, t(
    "The type of the variable decides how its field looks and what can be typed: no letters in a number, no 6th\ndigit in a u16. Up to 8 fields fit in the form; it needs the whole window.",
    "Der Typ der Variablen entscheidet, wie ihr Feld aussieht und was man tippen kann: keine Buchstaben in einer\nZahl, keine 6. Ziffer in einem u16. Bis zu 8 Felder passen in das Formular; es braucht das ganze Fenster.",
  ), { size: 12 });
  return card(900, cy + 140, t("A field for each variable", "Ein Feld für jede Variable"), t("What the form shows of each type, and what the program gets back.", "Was das Formular von jedem Typ zeigt und was das Programm zurückbekommt."), b);
}

function check(t) {
  let b = "";
  const y0 = 96;
  // The steps when somebody leaves a field.
  const steps = [
    [UI.quiet, t("Somebody types", "Jemand tippt"), t("1200 into \"In stock\"\nand presses RETURN", "1200 in „In stock“\nund drückt RETURN")],
    [UI.note, t("1. Can it be read?", "1. Lässt es sich lesen?"), t("the type's parse: a u16\nhas up to 65535", "parse des Typs: ein u16\nhat bis zu 65535")],
    [UI.warning, t("2. Is it allowed?", "2. Ist es erlaubt?"), t("your rule:\n|n| *n <= 999", "deine Regel:\n|n| *n <= 999")],
    [UI.good, t("3. Into the variable", "3. In die Variable"), t("pieces = 1200, and the\ncursor goes on", "pieces = 1200, und der\nCursor geht weiter")],
  ];
  const w = 190, gap = 20;
  steps.forEach(([color, title, what], i) => {
    const x = 40 + i * (w + gap);
    b += box(x, y0, w, 74, { fill: UI.raised, stroke: color, rx: 5 });
    b += text(x + 10, y0 + 21, title, { size: 12.5, weight: 600, fill: color });
    b += text(x + 10, y0 + 41, what, { size: 11.5 });
    if (i) b += arrow(x - gap + 2, y0 + 37, x - 2, y0 + 37, { stroke: UI.quiet });
  });
  // The ways back.
  const no = (i, words) => {
    const x = 40 + i * (w + gap) + w / 2;
    return arrow(x, y0 + 76, x, y0 + 112, { stroke: UI.bad }) + text(x + 8, y0 + 98, t("no", "nein"), { size: 11.5, fill: UI.bad }) + text(x - w / 2, y0 + 130, words, { size: 11.5, fill: UI.bad });
  };
  b += no(1, t('"A number from 0 to 65535,\nplease." The SDK says it.', "„A number from 0 to 65535,\nplease.“ Das sagt das SDK."));
  b += no(2, t('"The shelf has room for\n999." Your message.', "„The shelf has room for\n999.“ Deine Meldung."));
  b += text(40 + 2 * (w + gap) + w + 10, y0 + 130, t("Either way: the message stands\nbelow the fields, the cursor\nstays, and the field can be\ncorrected.", "So oder so: Die Meldung steht\nunter den Feldern, der Cursor\nbleibt, und das Feld lässt sich\nkorrigieren."), { size: 11.5, fill: UI.quiet });
  // The form with the message.
  const fy = y0 + 200;
  const f = form(50, fy, 1.15, { cursor: 3, values: { 3: "1200" }, message: "The shelf has room for 999." });
  b += f.body;
  b += box(f.X(12), f.Y(151), 160 * 1.15, 12 * 1.15, { fill: "none", stroke: UI.bad, width: 2, rx: 3 });
  const nx = 460;
  b += note(nx, fy - 10, 400, t(
    "OK and F1 ask every field's rule again, also\nthose nobody has touched: an empty name from\nthe beginning is caught too. The cursor goes to\nthe first field whose rule says no.",
    "OK und F1 fragen die Regel jedes Feldes noch\neinmal, auch die, die niemand angefasst hat: Ein\nleerer Name von Anfang an fällt auch auf. Der\nCursor geht zum ersten Feld, dessen Regel nein sagt.",
  ), { size: 12, color: UI.good });
  b += note(nx, fy + 92, 400, t(
    "Cancel and RUN/STOP give false, but the form\nwrites into the variables while people type:\nsome may be new already. For a record, let\npeople change a copy, and keep it after true.",
    "Cancel und RUN/STOP geben false, aber das\nFormular schreibt schon beim Tippen in die\nVariablen: Manche können schon neu sein. Lass\nbei einem Datensatz eine Kopie ändern und\nbehalte sie nach true.",
  ), { size: 12, color: UI.bad });
  b += note(nx, fy + 204, 400, t(
    "A rule is a fn, or a closure that uses nothing\nfrom around it: |n| *n <= 999 is fine, a\ncomparison with a variable of start isn't.",
    "Eine Regel ist eine fn oder eine Closure, die\nnichts von außen benutzt: |n| *n <= 999 geht,\nein Vergleich mit einer Variablen von start nicht.",
  ), { size: 12, color: UI.warning });
  return card(900, fy + 290, t("When somebody leaves a field", "Wenn jemand ein Feld verlässt"), t("Two checks before a value gets into the variable.", "Zwei Prüfungen, bevor ein Wert in die Variable kommt."), b);
}

export default { fields, check };

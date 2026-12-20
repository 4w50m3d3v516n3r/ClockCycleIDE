// The drawings of examples/basics/input.
import { arrow, bits, box, C64, card, note, path, screen, text, UI } from "../diagram-kit.mjs";

const [LEFT, RIGHT, TOP, BOTTOM, TYPED_ROW] = [1, 38, 5, 18, 21];

/** The screen: the field with its frame, the square, and where the typed letters go. */
function field(t) {
  const marks = [
    { c: 0, r: 1, text: " Joystick in port 2 or the cursor keys:", color: C64.lightGray },
    { c: 0, r: 2, text: " the square moves. Fire or the space", color: C64.lightGray },
    { c: 0, r: 3, text: " bar: another colour.", color: C64.lightGray },
    { c: LEFT - 1, r: TOP - 1, w: RIGHT - LEFT + 3, fill: C64.darkGray },
    { c: LEFT - 1, r: BOTTOM + 1, w: RIGHT - LEFT + 3, fill: C64.darkGray },
    { c: LEFT - 1, r: TOP, h: BOTTOM - TOP + 1, fill: C64.darkGray },
    { c: RIGHT + 1, r: TOP, h: BOTTOM - TOP + 1, fill: C64.darkGray },
    { c: LEFT, r: TOP, w: RIGHT - LEFT + 1, h: BOTTOM - TOP + 1, fill: "#ffffff0c" },
    { c: 20, r: 11, fill: C64.yellow },
    { c: 1, r: TYPED_ROW, text: "You typed: rust", color: C64.lightGray },
  ];
  const x0 = 60, y0 = 104, cell = 11;
  let b = screen(x0, y0, { cell, marks, border: C64.darkGray, background: C64.black });
  const cx = (c) => x0 + c * cell, cy = (r) => y0 + r * cell;
  // The field's edges, by their constants.
  b += text(cx(LEFT) + 2, cy(TOP) + 9, "TOP = 5", { size: 11, mono: true, fill: UI.note });
  b += text(cx(LEFT) + 2, cy(BOTTOM) + 9, "BOTTOM = 18", { size: 11, mono: true, fill: UI.note });
  b += text(cx(LEFT) + 2, cy(9) + 6, "LEFT = 1", { size: 11, mono: true, fill: UI.note });
  b += text(cx(RIGHT + 1) - 4, cy(9) + 6, "RIGHT = 38", { size: 11, mono: true, fill: UI.note, anchor: "end" });
  b += text(cx(20) + cell + 6, cy(11) + 9, "(x, y) = (20, 11)", { size: 11, mono: true, fill: C64.yellow });
  b += text(cx(12) + 2, cy(TYPED_ROW) + cell + 14, "TYPED_ROW = 21, " + t("from column 12", "ab Spalte 12"), { size: 11, mono: true, fill: UI.note });
  const nx = x0 + 40 * cell + 36;
  b += note(nx, 104, 270, t(
    "The frame is outside the field:\ncolumns LEFT - 1 and RIGHT + 1,\nrows TOP - 1 and BOTTOM + 1.\n\nThe square stays inside: x from\nLEFT to RIGHT, y from TOP to\nBOTTOM. A step that would leave\nthe field isn't taken.",
    "Der Rahmen liegt außerhalb des\nFeldes: die Spalten LEFT - 1 und\nRIGHT + 1, die Zeilen TOP - 1 und\nBOTTOM + 1.\n\nDas Quadrat bleibt drinnen: x von\nLEFT bis RIGHT, y von TOP bis\nBOTTOM. Ein Schritt, der das Feld\nverlassen würde, findet nicht statt.",
  ), { color: UI.note });
  b += note(nx, 300, 270, t("27 letters fit after \"You typed:\":\ncolumns 12 to 38.", "27 Buchstaben passen hinter\n„You typed:“: die Spalten 12 bis 38."), { color: UI.accent });
  return card(nx + 300, 440, t("The field", "Das Feld"), t("Columns and rows, as the constants of the program name them.", "Spalten und Zeilen, wie die Konstanten des Programms sie nennen."), b);
}

/** A round of the loop, the joystick's switches, and fire that counts once. */
function round(t) {
  let b = "";
  const steps = [
    ["vic::wait_frames(1)", t("wait for the next picture", "auf das nächste Bild warten")],
    ["joystick::port2()", t("the five switches, now", "die fünf Schalter, jetzt")],
    ["keyboard::key()", t("a key, if one was pressed", "eine Taste, falls eine gedrückt wurde")],
    ["put(x, y, EMPTY, …)", t("rub the square out", "das Quadrat löschen")],
    ["x -= 1 …", t("a step, inside the field", "ein Schritt, innerhalb des Feldes")],
    ["put(x, y, SQUARE, …)", t("draw it at its new place", "es am neuen Platz zeichnen")],
  ];
  steps.forEach(([c, words], i) => {
    const y = 84 + i * 40;
    b += box(40, y, 300, 32, { fill: UI.raised, rx: 6, stroke: UI.line });
    b += text(52, y + 14, c, { size: 12, mono: true, fill: UI.note });
    b += text(52, y + 27, words, { size: 11, fill: UI.quiet });
    if (i < steps.length - 1) b += arrow(190, y + 32, 190, y + 40, { stroke: UI.quiet, head: 5 });
  });
  b += path(`M340,${84 + 5 * 40 + 16} h22 V100 h-18`, { stroke: UI.accent, width: 1.5 });
  b += arrow(352, 100, 342, 100, { stroke: UI.accent, head: 6 });
  b += text(368, 220, t("50 times\na second", "50-mal in\nder Sekunde"), { size: 11.5, fill: UI.accent });
  // The joystick's switches: CIA 1, port A, $DC00. A pressed switch reads 0.
  b += bits(470, 110, t("$DC00: joystick in port 2", "$DC00: Joystick in Port 2"), [
    { from: 4, to: 4, label: t("fire", "Feuer"), color: UI.bad },
    { from: 3, to: 3, label: t("right", "rechts"), color: UI.note },
    { from: 2, to: 2, label: t("left", "links"), color: UI.note },
    { from: 1, to: 1, label: t("down", "unten"), color: UI.note },
    { from: 0, to: 0, label: t("up", "oben"), color: UI.note },
  ]);
  b += text(470, 186, t("0 = pressed: a switch connects its line to 0 volts.", "0 = gedrückt: Ein Schalter verbindet seine Leitung mit 0 Volt."), { size: 11.5, fill: UI.quiet });
  b += text(470, 202, t("port2() turns that round: true = pressed.", "port2() dreht das um: true = gedrückt."), { size: 11.5, fill: UI.quiet });
  // Fire held for four pictures: a new colour only in the first.
  const fx = 470, fy = 262, w = 36;
  b += text(fx, fy - 14, t("Fire, held for 4 pictures:", "Feuer, 4 Bilder lang gehalten:"), { size: 12.5, weight: 600 });
  const fire = [0, 1, 1, 1, 1, 0, 0, 1];
  const rows = [
    ["stick.fire()", fire],
    ["fire_before", [0, ...fire.slice(0, -1)]],
    ["next_color", fire.map((f, i) => (f && !(i ? fire[i - 1] : 0) ? 1 : 0))],
  ];
  rows.forEach(([name, values], r) => {
    const y = fy + r * 30;
    b += text(fx + 98, y + 15, name, { size: 11.5, mono: true, fill: r === 2 ? UI.good : UI.text, anchor: "end" });
    values.forEach((v, i) => {
      b += box(fx + 108 + i * w, y, w - 4, 22, { fill: v ? (r === 2 ? UI.good : UI.bad) : UI.raised, rx: 3 });
      b += text(fx + 108 + i * w + (w - 4) / 2, y + 15, v ? "true" : "false", { size: 9.5, mono: true, anchor: "middle", fill: v ? "#000" : UI.quiet });
    });
  });
  b += text(fx + 108, fy + 106, t("one box = one picture →", "ein Kästchen = ein Bild →"), { size: 11, fill: UI.quiet });
  return card(890, 400, t("Once per picture", "Einmal je Bild"), t("The loop asks the joystick and the keyboard 50 times a second, and moves the square at most one place.", "Die Schleife fragt Joystick und Tastatur 50-mal in der Sekunde und bewegt das Quadrat höchstens um einen Platz."), b);
}

export default { field, round };

// The drawings of examples/basics/game, from its assets: the cave, the sprites, and the program's own rules.
import { readFileSync } from "node:fs";
import { arrow, box, C64, card, charDefs, flagsAt, line, mapPart, note, path, rich, text, tilesFile, UI } from "../diagram-kit.mjs";

const read = (name) => readFileSync(new URL(`../../examples/basics/game/assets/${name}`, import.meta.url), "utf8");
const FILE = tilesFile(read("cave.tiles.ron"));
const CAVE = FILE.maps[0];
const WIDTH = CAVE.rows[0].length * 16;
const SPRITES = read("game.sprites.ron");
const SHIP = /name: "SHIP"[\s\S]*?dots: \[([\s\S]*?)\]/.exec(SPRITES)[1].match(/"([.#]{24})"/g).map((r) => r.slice(1, -1));
const [SHIP_X, LOWEST] = [48, 192 - 21];
const END = WIDTH - 320;
const solid = (x, y) => flagsAt(FILE, CAVE, x, y).includes("SOLID");

/** Where the autopilot wants to be, as the program's `autopilot` finds it. */
function autopilot(x) {
  const ahead = x + 56;
  let top = 0;
  while (top < LOWEST && solid(ahead, top)) top += 16;
  let bottom = 191;
  while (bottom > top && solid(ahead, bottom)) bottom -= 16;
  return { top, bottom, goal: Math.min(Math.max(Math.floor((top + bottom) / 2) - 10, 0), LOWEST) };
}

/** The flight as the program flies it without a joystick: the ship's place in each frame. */
function flight() {
  let [x, y, goal] = [0, 80, 80];
  const points = [];
  for (;;) {
    if (x % 8 === 4) goal = autopilot(x + SHIP_X).goal;
    y = Math.max(0, Math.min(LOWEST, y + Math.max(-2, Math.min(2, goal - y))));
    x++;
    points.push([x + SHIP_X, y]);
    if (x >= END) return points;
  }
}

/** The four files, the names the program gets from them, and the program's three parts. */
function parts(t) {
  let b = "";
  const files = [
    ["title.picture.ron", t("image editor", "Bildeditor"), "assets::title::PICTURE", C64.lightBlue],
    ["cave.tiles.ron", t("map editor", "Karteneditor"), "CAVE, CAVE_COIN, flags::SOLID", C64.lightRed],
    ["game.sprites.ron", t("sprite editor", "Sprite-Editor"), "SHIP, COIN, BANG", UI.good],
    ["music.song.ron", t("tracker", "Tracker"), "music::TITLE, BOOM, COIN", UI.warning],
  ];
  const y0 = 104;
  files.forEach(([file, editor, names, color], i) => {
    const y = y0 + i * 58;
    b += box(40, y, 220, 44, { fill: UI.raised, stroke: color, rx: 4 });
    b += text(52, y + 19, file, { size: 12.5, mono: true, weight: 600 });
    b += text(52, y + 36, editor, { size: 11, fill: UI.quiet });
    b += arrow(264, y + 22, 300, y + 22, { stroke: UI.quiet });
    b += text(308, y + 26, names, { size: 12.5, mono: true, fill: color });
  });
  b += text(40, y0 + 244, t("The IDE writes src/assets.rs from them at each build: one module per file, a constant per thing.", "Die IDE schreibt bei jedem Build src/assets.rs daraus: ein Modul je Datei, eine Konstante je Ding."), { size: 11.5, fill: UI.quiet });
  // The program's loop.
  const lx = 600, ly = y0;
  b += text(lx, ly + 4, t("start(): the tune once, then for ever", "start(): die Melodie einmal, dann für immer"), { size: 12.5, weight: 600 });
  const steps = [
    ["title()", t("the picture, 3 seconds or fire", "das Bild, 3 Sekunden oder Feuer")],
    ["play()", t("one flight: points, through or not", "ein Flug: Punkte, durch oder nicht")],
    ["result()", t("the points, 3 seconds", "die Punkte, 3 Sekunden")],
  ];
  steps.forEach(([name, what], i) => {
    const y = ly + 22 + i * 64;
    b += box(lx, y, 240, 44, { fill: UI.raised, stroke: UI.note, rx: 4 });
    b += text(lx + 12, y + 19, name, { size: 13, mono: true, weight: 700, fill: UI.note });
    b += text(lx + 12, y + 36, what, { size: 11.5, fill: UI.text });
    if (i < 2) b += arrow(lx + 120, y + 46, lx + 120, y + 62, { stroke: UI.quiet });
  });
  b += path(`M${lx + 242},${ly + 22 + 2 * 64 + 22} h24 V${ly + 44} h-22`, { stroke: UI.quiet, width: 1.5 });
  b += `<path d="M${lx + 244},${ly + 44} l7,-4 v8z" fill="${UI.quiet}"/>`;
  return card(900, y0 + 272, t("A game from every editor", "Ein Spiel aus jedem Editor"), t("Four files of the IDE's editors, and a program of four functions.", "Vier Dateien aus den Editoren der IDE, und ein Programm aus vier Funktionen."), b);
}

/** The whole cave, the coins, the flight of the autopilot, and how it looks ahead. */
function cave(t) {
  let b = charDefs(FILE.chars);
  const s = 0.44, x0 = 40, y0 = 96;
  b += mapPart(FILE, CAVE, x0, y0, 0, 0, CAVE.rows[0].length, CAVE.rows.length, s);
  const pts = flight();
  b += path(pts.map(([x, y], i) => `${i ? "L" : "M"}${(x0 + (x + 12) * s).toFixed(1)},${(y0 + (y + 10) * s).toFixed(1)}`).join(""), { stroke: UI.good, width: 1.5 });
  for (const c of CAVE.objects) {
    b += `<circle cx="${x0 + (c.x + 12) * s}" cy="${y0 + (c.y + 10) * s}" r="4.5" fill="${C64.yellow}" stroke="#000"/>`;
    b += text(x0 + (c.x + 12) * s, y0 + (c.y + 10) * s - 8, c.values.value, { size: 10, anchor: "middle", fill: C64.yellow, weight: 700 });
  }
  b += line(x0 + (END + SHIP_X) * s, y0 - 6, x0 + (END + SHIP_X) * s, y0 + 192 * s + 6, { stroke: UI.warning, dash: "3 2" });
  b += text(x0 + (END + SHIP_X) * s + 4, y0 - 8, t("through", "durch"), { size: 11, fill: UI.warning });
  b += rich(x0, y0 + 192 * s + 22, [["—— ", UI.good], [t("the ship without a joystick, as the program's autopilot flies it", "das Schiff ohne Joystick, wie der Autopilot des Programms es fliegt"), UI.text], ["    ● ", C64.yellow], [t("a coin and its points", "eine Münze und ihre Punkte"), UI.text]], { size: 12 });
  // Looking ahead, larger.
  const c0 = 18, cols = 12, z = 1.5, zx = 40, zy = y0 + 192 * s + 50;
  const shipX = c0 * 16 + 24;
  b += text(zx, zy - 8, t(`Columns ${c0} to ${c0 + cols - 1} of the cave: where the rock is, and how the autopilot looks 56 dots ahead`, `Spalten ${c0} bis ${c0 + cols - 1} der Höhle: wo der Fels ist, und wie der Autopilot 56 Punkte vorausschaut`), { size: 12.5, weight: 600 });
  b += mapPart(FILE, CAVE, zx, zy, c0, 0, cols, CAVE.rows.length, z);
  const X = (x) => zx + (x - c0 * 16) * z;
  const Y = (y) => zy + y * z;
  // The rock's characters: SOLID.
  for (let r = 0; r < 24; r++) for (let c = 0; c < cols * 2; c++) if (solid(c0 * 16 + c * 8, r * 8)) b += box(X(c0 * 16 + c * 8) + 0.5, Y(r * 8) + 0.5, 8 * z - 1, 8 * z - 1, { fill: "#ff6b6b30", stroke: "#ff6b6bcc", width: 1 });
  const a = autopilot(shipX);
  const ahead = shipX + 56;
  b += line(X(ahead), Y(0), X(ahead), Y(192), { stroke: UI.note, dash: "4 3", width: 1.5 });
  b += box(X(ahead) - 4, Y(a.top) - 1, 8, 2, { fill: UI.note }) + box(X(ahead) - 4, Y(a.bottom) - 1, 8, 2, { fill: UI.note });
  b += box(X(shipX), Y(a.goal), 24 * z, 21 * z, { fill: "none", stroke: UI.good, dash: "3 2", width: 1.5 });
  b += arrow(X(shipX + 24) + 2, Y(a.goal + 10), X(ahead) - 4, Y(a.goal + 10), { stroke: UI.good });
  const nx = zx + cols * 16 * z + 24;
  b += text(nx, zy + 14, t(
    `• SOLID: characters with this flag in the map\n  editor (outlined in red here): the rock.\n• autopilot(x) looks at the column 56 dots ahead,\n  from the top down and from the bottom up, 16 dots\n  at a time, to the first place that isn't rock: ${a.top}, ${a.bottom}.\n• The goal is the middle, 10 dots higher for the\n  ship's middle: (${a.top} + ${a.bottom}) / 2 - 10 = ${a.goal}.\n• The ship moves towards it, 2 dots a frame at most.\n• It asks every 16 dots: the rock is made of tiles.`,
    `• SOLID: Zeichen mit diesem Flag im Karteneditor\n  (hier rot umrandet): der Fels.\n• autopilot(x) sieht die Spalte 56 Punkte voraus an,\n  von oben nach unten und von unten nach oben, je 16\n  Punkte, bis zum ersten Platz ohne Fels: ${a.top}, ${a.bottom}.\n• Das Ziel ist die Mitte, 10 Punkte höher für die Mitte\n  des Schiffs: (${a.top} + ${a.bottom}) / 2 - 10 = ${a.goal}.\n• Das Schiff fliegt darauf zu, höchstens 2 Punkte je Bild.\n• Es fragt alle 16 Punkte: Der Fels besteht aus Kacheln.`,
  ), { size: 12, gap: 1.45 });
  return card(900, zy + 192 * z + 30, t("The cave", "Die Höhle"), t(`${CAVE.rows[0].length} × ${CAVE.rows.length} tiles, ${WIDTH} × 192 dots, ${CAVE.objects.length} coins. Drawn from assets/cave.tiles.ron.`, `${CAVE.rows[0].length} × ${CAVE.rows.length} Kacheln, ${WIDTH} × 192 Punkte, ${CAVE.objects.length} Münzen. Gezeichnet aus assets/cave.tiles.ron.`), b);
}

/** What the program does in which frame: not everything fits into one. */
function frames(t) {
  let b = "";
  const x0 = 130, y0 = 120, cw = 44, n = 16;
  const lanes = [
    [t("scroll_to", "scroll_to"), (x) => (x % 8 === 0 ? [t("step", "Schritt"), UI.bad] : [t("1 dot", "1 Punkt"), UI.line])],
    [t("ship", "Schiff"), (x) => (x % 8 === 0 ? null : ["place", UI.note])],
    [t("coins", "Münzen"), (x) => (x % 8 !== 0 && x % 2 === 1 ? ["coins_near", UI.warning] : null)],
    [t("rock", "Fels"), (x) => (x % 8 !== 0 && x % 2 === 0 ? ["solid", C64.lightRed] : null)],
    [t("autopilot", "Autopilot"), (x) => ((x - 1) % 8 === 4 ? ["autopilot", UI.good] : null)],
  ];
  for (let i = 0; i < n; i++) b += text(x0 + i * cw + cw / 2, y0 - 8, i + 1, { size: 11, anchor: "middle", mono: true, fill: (i + 1) % 8 === 0 ? UI.bad : UI.quiet });
  b += text(x0 - 12, y0 - 8, "x", { size: 11, anchor: "end", mono: true, fill: UI.quiet });
  lanes.forEach(([name, what], r) => {
    const y = y0 + r * 34;
    b += text(x0 - 12, y + 19, name, { size: 12, anchor: "end" });
    for (let i = 0; i < n; i++) {
      const w = what(i + 1);
      b += box(x0 + i * cw, y, cw - 3, 28, { fill: w ? w[1] : "#ffffff08", rx: 3, opacity: w ? 0.85 : 1 });
      if (w && r === 0) b += text(x0 + i * cw + (cw - 3) / 2, y + 18, w[0], { size: 9.5, anchor: "middle", fill: "#000", weight: 600 });
    }
  });
  b += note(40, y0 + 186, 820, t(
    "A frame has 19,656 cycles, and scroll_to needs many of them: it prepares the next character step while it waits. When x reaches\na multiple of 8, the map moves by a whole character, and that takes most of the frame: the program does nothing else then (continue).\nIn the other frames it places the ship, and then looks at the coins in the odd ones and at the rock in the even ones. The autopilot asks\nonce in 8 frames. A coin or the rock is a frame late now and then: nobody sees that.",
    "Ein Bild hat 19.656 Takte, und scroll_to braucht viele davon: Es bereitet den nächsten Zeichenschritt vor, während es wartet. Wenn x\nein Vielfaches von 8 erreicht, rückt die Karte um ein ganzes Zeichen, und das braucht den größten Teil des Bildes: Dann tut das\nProgramm nichts anderes (continue). In den anderen Bildern setzt es das Schiff und sieht dann in den ungeraden nach den Münzen und in\nden geraden nach dem Fels. Der Autopilot fragt einmal in 8 Bildern. Eine Münze oder der Fels kommt ab und zu ein Bild später: Das sieht niemand.",
  ), { color: UI.note, size: 12 });
  return card(900, y0 + 290, t("Sixteen frames of a flight", "Sechzehn Bilder eines Flugs"), t("What the program's loop does in each, by x, the map's place.", "Was die Schleife des Programms in jedem tut, nach x, dem Platz der Karte."), b);
}

/** The ship, and the three dots that are tested against the rock. */
function ship(t) {
  let b = "";
  const z = 12, x0 = 60, y0 = 100;
  SHIP.forEach((row, y) =>
    [...row].forEach((c, x) => (b += box(x0 + x * z, y0 + y * z, z - 1, z - 1, { fill: c === "#" ? C64.lightGray : "#ffffff0a" }))),
  );
  const pts = [
    [23, 10, t("nose", "Nase")],
    [8, 3, t("above", "oben")],
    [8, 17, t("below", "unten")],
  ];
  for (const [x, y, name] of pts) {
    b += `<circle cx="${x0 + x * z + z / 2}" cy="${y0 + y * z + z / 2}" r="${z / 2 + 2}" fill="none" stroke="${UI.bad}" stroke-width="2.5"/>`;
    b += text(x0 + x * z + z / 2 + 14, y0 + y * z + z / 2 + 4, `${name} (${x}, ${y})`, { size: 12, fill: UI.bad, mono: true });
  }
  b += text(x0, y0 + 21 * z + 20, t("SHIP: 24 × 21 dots, hires, one frame", "SHIP: 24 × 21 Punkte, Hires, ein Bild"), { size: 11.5, fill: UI.quiet });
  const nx = x0 + 24 * z + 120;
  b += text(nx, y0 + 10, t(
    "The rock: three questions to the map.\n\nflags_at(ship_x + 23, y + 10): the nose\nflags_at(ship_x + 8, y + 3): above the wings\nflags_at(ship_x + 8, y + 17): below them\n\nIf one of the three is a SOLID character,\nthe ship has hit the rock: BOOM, the bang,\ntwo seconds, and play() ends.\n\nThe coins: touches() compares the dots of\nthe ship and the coin, but only when the two\nare nearer than a sprite's size: it costs time.",
    "Der Fels: drei Fragen an die Karte.\n\nflags_at(ship_x + 23, y + 10): die Nase\nflags_at(ship_x + 8, y + 3): über den Flügeln\nflags_at(ship_x + 8, y + 17): darunter\n\nIst eines der drei ein SOLID-Zeichen, hat das\nSchiff den Fels getroffen: BOOM, der Knall,\nzwei Sekunden, und play() endet.\n\nDie Münzen: touches() vergleicht die Punkte\nvon Schiff und Münze, aber nur, wenn beide\nnäher sind als ein Sprite groß ist: Es kostet Zeit.",
  ), { size: 12.5, gap: 1.45 });
  return card(900, y0 + 21 * z + 46, t("When the ship hits the rock", "Wann das Schiff den Fels trifft"), t("Three dots instead of all of them: each question to the map costs time.", "Drei Punkte statt aller: Jede Frage an die Karte kostet Zeit."), b);
}

export default { parts, cave, frames, ship };

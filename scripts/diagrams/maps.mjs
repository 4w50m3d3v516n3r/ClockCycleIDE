// The drawings of examples/basics/maps, from its map: assets/world.tiles.ron.
import { readFileSync } from "node:fs";
import { arrow, box, card, charDefs, line, mapPart as drawMap, note, rich, text, tileAt, tilesFile, UI } from "../diagram-kit.mjs";

const source = readFileSync(new URL("../../examples/basics/maps/assets/world.tiles.ron", import.meta.url), "utf8");
const FILE = tilesFile(source);
const CHARS = FILE.chars.map((c) => c.rows);
const TILES = FILE.tiles;
const MAP = FILE.maps[0].rows;
const BACKGROUND = FILE.background;
const [COLUMNS, ROWS] = [MAP[0].length, MAP.length];
const LAST = COLUMNS * 16 - 304;

const defs = () => charDefs(FILE.chars);
const tile = (n, x, y) => tileAt(FILE, n, x, y);
const mapPart = (x, y, c0, r0, columns, rows, scale) => drawMap(FILE, FILE.maps[0], x, y, c0, r0, columns, rows, scale);

/** Characters, tiles, map: what each is and how big. */
function layers(t) {
  let b = defs();
  const top = 102;
  // The characters.
  b += text(40, top - 12, t(`${CHARS.length} characters: 8 × 8 dots, 8 bytes`, `${CHARS.length} Zeichen: 8 × 8 Punkte, 8 Bytes`), { size: 12.5, weight: 600 });
  CHARS.forEach((_, n) => {
    const x = 40 + (n % 3) * 52, y = top + Math.floor(n / 3) * 62;
    b += box(x, y, 40, 40, { fill: BACKGROUND, stroke: UI.line });
    b += `<g transform="translate(${x},${y}) scale(5)"><use href="#c${n}" fill="#fff"/></g>`;
    b += text(x + 20, y + 54, n, { size: 11, fill: UI.quiet, anchor: "middle", mono: true });
  });
  // The tiles.
  const tx = 260;
  b += text(tx, top - 12, t(`${TILES.length} tiles: 2 × 2 characters, one colour`, `${TILES.length} Kacheln: 2 × 2 Zeichen, eine Farbe`), { size: 12.5, weight: 600 });
  TILES.forEach((tl, n) => {
    const x = tx + (n % 2) * 140, y = top + Math.floor(n / 2) * 62;
    b += `<g transform="translate(${x},${y}) scale(2.5)">${box(0, 0, 16, 16, { fill: BACKGROUND })}${tile(n, 0, 0)}</g>`;
    b += text(x + 50, y + 14, `${n} ${tl.name}`, { size: 11.5, weight: 600, mono: true });
    b += text(x + 50, y + 30, `[${tl.chars.join(", ")}]`, { size: 11, fill: UI.quiet, mono: true });
  });
  b += arrow(214, top + 80, tx - 12, top + 80, { stroke: UI.quiet });
  // The map: numbers, and what they look like.
  const [c0, r0, cw, rh] = [12, 7, 12, 5];
  const mx = 560, my = top;
  b += text(mx, my - 12, t(`The map: ${COLUMNS} × ${ROWS} tiles, one byte each`, `Die Karte: ${COLUMNS} × ${ROWS} Kacheln, je ein Byte`), { size: 12.5, weight: 600 });
  for (let r = 0; r < rh; r++) for (let c = 0; c < cw; c++) b += text(mx + c * 22, my + 14 + r * 18, MAP[r0 + r][c0 + c], { size: 11.5, mono: true, fill: MAP[r0 + r][c0 + c] ? UI.warning : UI.quiet });
  b += text(mx, my + 14 + rh * 18 + 6, t(`columns ${c0} to ${c0 + cw - 1}, rows ${r0} to ${r0 + rh - 1}`, `Spalten ${c0} bis ${c0 + cw - 1}, Zeilen ${r0} bis ${r0 + rh - 1}`), { size: 11, fill: UI.quiet });
  b += arrow(mx + 120, my + 128, mx + 120, my + 146, { stroke: UI.quiet });
  b += mapPart(mx, my + 152, c0, r0, cw, rh, 1.375);
  // The sizes.
  const sy = 330;
  b += note(40, sy, 480, t(
    `The landscape is ${COLUMNS * 16} × ${ROWS * 16} dots. As a picture it would be ${COLUMNS * 16 * ROWS * 16 / 8} bytes,\nas characters on screens ${COLUMNS * 2 * ROWS * 2} bytes and as many colours.\nAs tiles it is ${CHARS.length * 8} + ${TILES.length * 5} + ${COLUMNS * ROWS} = ${CHARS.length * 8 + TILES.length * 5 + COLUMNS * ROWS} bytes.`,
    `Die Landschaft ist ${COLUMNS * 16} × ${ROWS * 16} Punkte groß. Als Bild wären das ${COLUMNS * 16 * ROWS * 16 / 8} Bytes,\nals Zeichen auf Bildschirmen ${COLUMNS * 2 * ROWS * 2} Bytes und ebenso viele Farben.\nAls Kacheln sind es ${CHARS.length * 8} + ${TILES.length * 5} + ${COLUMNS * ROWS} = ${CHARS.length * 8 + TILES.length * 5 + COLUMNS * ROWS} Bytes.`,
  ), { color: UI.good, size: 12 });
  return card(860, sy + 86, t("Characters, tiles and a map", "Zeichen, Kacheln und eine Karte"), t("Each level is made of the one before: small pieces, used many times.", "Jede Stufe ist aus der vorigen gemacht: kleine Teile, oft benutzt."), b);
}

/** The whole map, and the part of it that the screen shows, moving as in the program. */
function whole(t) {
  let b = defs();
  const s = 0.5, x0 = 40, y0 = 100;
  b += mapPart(x0, y0, 0, 0, COLUMNS, ROWS, s);
  // The screen's window: 304 × 192 dots.
  b += `<g class="moving view">${box(x0, y0 - 2, 304 * s, ROWS * 16 * s + 4, { fill: "#ffffff22", stroke: "#fff", width: 2 })}</g>\n`;
  b += text(x0, y0 - 10, t("the screen: 304 × 192 dots of the map", "der Bildschirm: 304 × 192 Punkte der Karte"), { size: 12, fill: UI.text });
  const yr = y0 + ROWS * 16 * s + 14;
  for (const x of [0, 400, 800, 1200, COLUMNS * 16]) b += line(x0 + x * s, yr - 6, x0 + x * s, yr, { stroke: UI.quiet }) + text(x0 + x * s, yr + 12, x, { size: 10.5, fill: UI.quiet, anchor: "middle", mono: true });
  b += line(x0 + LAST * s, yr - 6, x0 + LAST * s, yr + 26, { stroke: UI.warning, dash: "3 2" });
  b += rich(x0 + LAST * s - 6, yr + 38, [["x = ", UI.quiet], [`${COLUMNS * 16} - 304 = ${LAST}`, UI.warning]], { size: 11.5, mono: true, anchor: "end" });
  b += note(x0, yr + 52, 800, t(
    "The program shows the map at x = 0, waits two seconds, and then moves it one dot per picture to the right until\nx = width - 304, where the map's right edge is the screen's, and back. The screen shows 38 columns, not 40: the VIC\nhides one, where new characters appear. (Here faster than in the program, which takes 26 seconds for one way.)",
    "Das Programm zeigt die Karte bei x = 0, wartet zwei Sekunden und schiebt sie dann um einen Punkt je Bild nach rechts,\nbis x = Breite - 304, wo der rechte Rand der Karte der des Bildschirms ist, und zurück. Der Bildschirm zeigt 38 Spalten,\nnicht 40: Der VIC versteckt eine, wo neue Zeichen erscheinen. (Hier schneller als im Programm, das 26 Sekunden für einen Weg braucht.)",
  ), { color: UI.note, size: 12 });
  const css = `.view{animation:view 10s linear infinite}@keyframes view{0%,8%{transform:translateX(0)}46%,54%{transform:translateX(${LAST * s}px)}92%,100%{transform:translateX(0)}}`;
  return card(880, yr + 138, t(`The whole map: ${COLUMNS} × ${ROWS} tiles`, `Die ganze Karte: ${COLUMNS} × ${ROWS} Kacheln`), t(`${COLUMNS * 16} × ${ROWS * 16} dots, five screens wide. Drawn from assets/world.tiles.ron.`, `${COLUMNS * 16} × ${ROWS * 16} Punkte, fünf Bildschirme breit. Gezeichnet aus assets/world.tiles.ron.`), b, css);
}

/** How the screen moves by one dot: 7 with the VIC's register, the eighth with the other screen. */
function scroll(t) {
  let b = defs();
  const x0 = 40, y0 = 112, cw = 86;
  b += text(x0, y0 - 18, t("Ten pictures, one dot further each: x = 5 to 14", "Zehn Bilder, jedes einen Punkt weiter: x = 5 bis 14"), { size: 12.5, weight: 600 });
  for (let i = 0; i < 10; i++) {
    const x = 5 + i, fine = 7 - (x & 7), column = x >> 3;
    const fx = x0 + i * (cw - 4);
    const switched = (x & 7) === 0;
    // The screen's left edge in this picture: the map's dots from x on, the top of the grass.
    b += `<svg x="${fx}" y="${y0}" width="${cw - 12}" height="34" viewBox="${x} 158 24 11">` + box(0, 150, 64, 30, { fill: BACKGROUND });
    for (let c = 0; c < 4; c++) b += tile(MAP[10][c], c * 16, 160);
    // Where the characters begin: every 8 dots of the map.
    for (let d = Math.ceil(x / 8) * 8; d < x + 24; d += 8) b += line(d, 158, d, 169, { stroke: "#ffffffcc", width: 0.25 });
    b += "</svg>";
    b += box(fx, y0, cw - 12, 34, { fill: "none", stroke: switched ? UI.warning : UI.line, width: switched ? 2 : 1 });
    b += text(fx + (cw - 12) / 2, y0 + 52, `x = ${x}`, { size: 11.5, anchor: "middle", mono: true });
    b += text(fx + (cw - 12) / 2, y0 + 70, `${t("fine", "fein")} ${fine}`, { size: 11, anchor: "middle", mono: true, fill: UI.note });
    b += text(fx + (cw - 12) / 2, y0 + 88, `${t("column", "Spalte")} ${column}`, { size: 11, anchor: "middle", mono: true, fill: switched ? UI.warning : UI.quiet });
  }
  b += text(x0, y0 - 2, t("the left edge of the screen, at the top of the grass; the lines are where characters begin", "der linke Rand des Bildschirms, oben am Gras; die Linien sind, wo Zeichen beginnen"), { size: 11, fill: UI.quiet });
  b += rich(x0, y0 + 118, [["fine = 7 - x % 8", UI.note], [t(": the VIC's register $D016 moves the picture by 0 to 7 dots, for nothing", ": das Register $D016 des VIC schiebt das Bild um 0 bis 7 Punkte, umsonst"), UI.text]], { size: 12.5 });
  b += rich(x0, y0 + 140, [["column = x / 8", UI.warning], [t(": the first column of characters on the screen; when it changes, the other screen", ": die erste Spalte Zeichen auf dem Bildschirm; wenn sie wechselt, der andere Bildschirm"), UI.text]], { size: 12.5 });
  // The two screens.
  const sy = y0 + 184;
  b += text(x0, sy, t("Two screens", "Zwei Bildschirme"), { size: 12.5, weight: 600 });
  const scr = (x, y, label, sub, color) =>
    box(x, y, 200, 70, { fill: UI.raised, stroke: color, width: 2, rx: 4 }) + text(x + 100, y + 30, label, { size: 13, anchor: "middle", weight: 600, mono: true }) + text(x + 100, y + 52, sub, { size: 11.5, anchor: "middle", fill: UI.quiet });
  b += scr(x0, sy + 14, "$C000", t("seen now", "jetzt zu sehen"), UI.good);
  b += scr(x0 + 260, sy + 14, "$C400", t("prepared, one column on", "vorbereitet, eine Spalte weiter"), UI.warning);
  b += arrow(x0 + 202, sy + 49, x0 + 258, sy + 49, { stroke: UI.warning });
  b += text(x0 + 230, sy + 40, "$D018", { size: 10.5, anchor: "middle", mono: true, fill: UI.warning });
  b += text(x0 + 500, sy + 26, t(
    "• While one screen is seen, the SDK writes the other one\n  already a column further, a part in each picture.\n• At the eighth dot the VIC is told to show the other one:\n  one register, $D018, between two pictures.\n• The colours can't do this: there is only one colour RAM.\n  A tile has one colour, so only every second column\n  changes, right after the beam has left the map.",
    "• Während ein Bildschirm zu sehen ist, schreibt das SDK den\n  anderen schon eine Spalte weiter, in jedem Bild ein Stück.\n• Beim achten Punkt soll der VIC den anderen zeigen:\n  ein Register, $D018, zwischen zwei Bildern.\n• Die Farben können das nicht: Es gibt nur ein Farb-RAM.\n  Eine Kachel hat eine Farbe, also ändert sich nur jede\n  zweite Spalte, gleich nachdem der Strahl die Karte verlassen hat.",
  ), { size: 12, gap: 1.45 });
  return card(880, sy + 160, t("Smooth scrolling", "Weiches Scrollen"), t("Seven dots with a register, the eighth with a second screen.", "Sieben Punkte mit einem Register, der achte mit einem zweiten Bildschirm."), b);
}

export default { layers, whole, scroll };

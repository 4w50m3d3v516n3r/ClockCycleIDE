// The drawings of examples/effects/fli. The bytes of a field are those of the IDE's encoding
// (crates/cc-vic/src/fli.rs, `encode`), done again here for one field of the example's picture.
import { readFileSync } from "node:fs";
import { box, C64, card, hex, line, memory, note, PALETTE, rich, text, UI } from "../diagram-kit.mjs";

const NAMES = ["Black", "White", "Red", "Cyan", "Purple", "Green", "Blue", "Yellow", "Orange", "Brown", "LightRed", "DarkGray", "Gray", "LightGreen", "LightBlue", "LightGray"];

function sunset() {
  const src = readFileSync(new URL("../../examples/effects/fli/assets/sunset.picture.ron", import.meta.url), "utf8");
  const bg = /backgrounds: "([0-9A-F]+)"/.exec(src)[1].split("").map((h) => parseInt(h, 16));
  const rows = [...src.matchAll(/"([0-9A-F]{160})"/g)].map((m) => m[1].split("").map((h) => parseInt(h, 16)));
  return { bg, rows };
}

/** One field (4 dots of 2 pixels, 8 lines) as `encode` makes it: the colour RAM's colour, and for each line
 * its screen byte and the dots' bit pairs. Not for the last row of fields, whose lines 196 to 199 go together. */
function field({ bg, rows }, fx, fy) {
  const inBug = (x, y) => y >= 1 && x < 12;
  const counts = Array.from({ length: 8 }, (_, r) => {
    const y = fy * 8 + r, n = Array(16).fill(0);
    for (let x = fx * 4; x < fx * 4 + 4; x++) if (!inBug(x, y) && rows[y][x] !== bg[y]) n[rows[y][x]]++;
    return n;
  });
  const own = (lines, shared) => {
    const n = Array(16).fill(0);
    lines.forEach((l) => counts[l].forEach((v, c) => (n[c] += v)));
    return [...Array(16).keys()].filter((c) => n[c] > 0 && c !== shared).sort((a, b) => n[b] - n[a] || a - b);
  };
  const all = [...Array(8).keys()];
  const shared = own(all).find((c) => all.every((r) => own([r], c).length <= 2) && all.some((r) => own([r]).length > 2));
  const lines = all.map((r) => {
    const y = fy * 8 + r, pair = own([r], shared).sort((a, b) => a - b);
    const dots = rows[y].slice(fx * 4, fx * 4 + 4);
    return { y, bg: bg[y], pair, screen: ((pair[0] ?? 0) << 4) | (pair[1] ?? 0), dots, bits: dots.map((c) => (c === bg[y] ? 0 : c === shared ? 3 : pair.indexOf(c) + 1)) };
  });
  return { shared: shared ?? 0, lines };
}

/** A real field of the picture: 8 lines, 8 screens, the colour RAM for all of them. */
function block(t) {
  const pic = sunset();
  const [fx, fy] = [24, 17];
  const f = field(pic, fx, fy);
  let b = "";
  // The picture around the field: 12 x 7 fields, a multicolour dot 2 pixels wide.
  const [cx0, cy0, cw, ch, s] = [20, 14, 12, 7, 2.6];
  const px = 40, py = 96;
  b += text(px, py - 12, t(`the picture around field (${fx}, ${fy})`, `das Bild um Feld (${fx}, ${fy})`), { size: 12, fill: UI.quiet });
  for (let y = cy0 * 8; y < (cy0 + ch) * 8; y++)
    for (let x = cx0 * 4; x < (cx0 + cw) * 4; x++) b += box(px + (x - cx0 * 4) * 2 * s, py + (y - cy0 * 8) * s, 2 * s + 0.2, s + 0.2, { fill: PALETTE[pic.rows[y][x]] });
  const [ox, oy] = [px + (fx - cx0) * 8 * s, py + (fy - cy0) * 8 * s];
  b += box(ox, oy, 8 * s, 8 * s, { fill: "none", stroke: "#fff", width: 2 });
  // The field large, with its bytes.
  const zx = px + cw * 8 * s + 70, zy = py + 22, dw = 30, dh = 30;
  b += line(ox + 8 * s, oy, zx, zy, { stroke: UI.quiet, dash: "3 3" }) + line(ox + 8 * s, oy + 8 * s, zx, zy + 8 * dh, { stroke: UI.quiet, dash: "3 3" });
  const cols = { line: zx - 50, bits: zx + 4 * dw + 16, bg: zx + 4 * dw + 140, screen: zx + 4 * dw + 220, ram: zx + 4 * dw + 410 };
  const head = [[cols.line, t("line", "Zeile")], [cols.bits, t("bit pairs", "Bitpaare")], [cols.bg, "$D021 (00)"], [cols.screen, t("screen n: 01 | 10", "Bildschirm n: 01 | 10")], [cols.ram, t("colour RAM (11)", "Farb-RAM (11)")]];
  for (const [x, h] of head) b += text(x, zy - 12, h, { size: 11.5, fill: UI.quiet });
  const chip = (x, y, c, label) => box(x, y + 4, 22, dh - 8, { fill: PALETTE[c], stroke: UI.line, rx: 3 }) + (label ? text(x + 28, y + dh / 2 + 4, label, { size: 11, fill: UI.quiet }) : "");
  f.lines.forEach((l, r) => {
    const y = zy + r * dh;
    l.dots.forEach((c, k) => (b += box(zx + k * dw, y, dw - 1, dh - 1, { fill: PALETTE[c] })));
    b += text(cols.line, y + dh / 2 + 4, l.y + 51, { size: 12, mono: true });
    b += text(cols.bits, y + dh / 2 + 4, l.bits.map((v) => v.toString(2).padStart(2, "0")).join(" "), { size: 12, mono: true });
    b += chip(cols.bg, y, l.bg, NAMES[l.bg]);
    b += text(cols.screen, y + dh / 2 + 4, `${r}: ${hex(l.screen, 2)}`, { size: 12, mono: true, fill: UI.note });
    // A half the line doesn't use: no colour, whatever its bits are.
    const none = (x) => box(x, y + 4, 22, dh - 8, { fill: "none", stroke: UI.line, rx: 3, dash: "3 2" });
    b += (l.pair.length > 0 ? chip(cols.screen + 60, y, l.screen >> 4) : none(cols.screen + 60)) + (l.pair.length > 1 ? chip(cols.screen + 86, y, l.screen & 15) : none(cols.screen + 86));
    b += chip(cols.ram, y, f.shared, r === 0 ? NAMES[f.shared] : "");
  });
  b += line(cols.ram + 11, zy + dh, cols.ram + 11, zy + 8 * dh - 4, { stroke: UI.quiet, dash: "2 3" });
  const ny = Math.max(py + ch * 8 * s, zy + 8 * dh) + 24;
  b += note(40, ny, 1000, t(
    `Each line of the field has its own two colours, from its own screen: line ${f.lines[0].y + 51} from screen 0 at $C000, the next from screen 1 at $C400, and so on to screen 7 at $DC00.\nThe colour RAM has one colour for the whole field, ${NAMES[f.shared]} here: it is there for the lines that need a third colour. And the background, $D021, can change from line\nto line, as here. Bit pairs as in any multicolour picture: 00 the background, 01 the screen byte's upper half, 10 its lower half, 11 the colour RAM.`,
    `Jede Zeile des Felds hat ihre eigenen zwei Farben, aus ihrem eigenen Bildschirm: Zeile ${f.lines[0].y + 51} aus Bildschirm 0 bei $C000, die nächste aus Bildschirm 1 bei $C400 und\nso weiter bis Bildschirm 7 bei $DC00. Das Farb-RAM hat eine Farbe für das ganze Feld, hier ${NAMES[f.shared]}: Sie ist für die Zeilen da, die eine dritte Farbe brauchen.\nUnd der Hintergrund, $D021, kann sich von Zeile zu Zeile ändern, wie hier. Bitpaare wie in jedem Multicolor-Bild: 00 der Hintergrund, 01 die obere Hälfte\ndes Bildschirm-Bytes, 10 die untere, 11 das Farb-RAM.`,
  ), { color: UI.note, size: 12 });
  return card(1080, ny + 96, t("One field of the sunset", "Ein Feld des Sonnenuntergangs"), t(`Field (${fx}, ${fy}): 4 dots and 8 lines, lines ${f.lines[0].y + 51} to ${f.lines[7].y + 51} of the picture, with the bytes the IDE writes for it.`, `Feld (${fx}, ${fy}): 4 Punkte und 8 Zeilen, Zeilen ${f.lines[0].y + 51} bis ${f.lines[7].y + 51} des Bildes, mit den Bytes, die die IDE dafür schreibt.`), b);
}

/** The trick line by line, one line in cycles, and the memory it needs. */
function trick(t) {
  let b = "";
  const x0 = 40, y0 = 112, rh = 22;
  const cols = [0, 80, 260, 440];
  b += text(x0, y0 - 34, t("1. Every line a bad line", "1. Jede Zeile eine Bad Line"), { size: 13.5, weight: 600 });
  [t("line", "Zeile"), t("$D011: YSCROLL = line & 7", "$D011: YSCROLL = Zeile & 7"), t("$D018: the screen", "$D018: der Bildschirm"), t("the VIC", "der VIC")].forEach((h, i) => (b += text(x0 + cols[i], y0 - 10, h, { size: 11.5, fill: UI.quiet })));
  const rows = [];
  for (let l = 51; l <= 59; l++) rows.push(l);
  rows.push("…", 247, 248, 249, 250);
  rows.forEach((l, i) => {
    const y = y0 + i * rh;
    if (l === "…") return (b += text(x0, y + 14, "…", { size: 12, fill: UI.quiet }));
    const own = l <= 247;
    const n = (l - 51) & 7;
    b += text(x0 + cols[0], y + 14, l, { size: 12, mono: true });
    b += text(x0 + cols[1], y + 14, own ? `${hex(0x38 | (l & 7), 2)}   (${l & 7})` : "—", { size: 12, mono: true, fill: UI.note });
    b += text(x0 + cols[2], y + 14, own ? `${hex((n << 4) | 8, 2)}   ${n}: ${hex(0xc000 + n * 0x400)}` : "—", { size: 12, mono: true, fill: UI.note });
    b += text(x0 + cols[3], y + 14, own ? t(l === 51 ? "a row begins, as always" : "a bad line: 40 new colours", l === 51 ? "eine Textzeile beginnt, wie immer" : "eine Bad Line: 40 neue Farben") : t("no bad line possible: the colours of 247", "keine Bad Line möglich: die Farben von 247"), { size: 12, fill: own ? UI.good : UI.warning });
  });
  // One line in cycles.
  const y1 = y0 + rows.length * rh + 50, w = 880, cx = (c) => x0 + (c / 63) * w;
  b += text(x0, y1 - 26, t("2. One of these lines, 63 cycles", "2. Eine dieser Zeilen, 63 Zyklen"), { size: 13.5, weight: 600 });
  b += box(x0, y1, w, 30, { fill: UI.raised, stroke: UI.line, rx: 3 });
  b += box(cx(11), y1, cx(54) - cx(11), 30, { fill: UI.bad, opacity: 0.25 });
  b += box(cx(14), y1 + 4, cx(54) - cx(14), 22, { fill: UI.accent, opacity: 0.8, rx: 2 });
  b += box(cx(14), y1 + 4, cx(17) - cx(14), 22, { fill: UI.bad, rx: 2 });
  b += box(cx(13), y1 - 6, cx(14) - cx(13), 42, { fill: UI.warning });
  for (let c = 0; c <= 63; c += 9) b += line(cx(c), y1 + 30, cx(c), y1 + 34, { stroke: UI.quiet }) + text(cx(c), y1 + 46, c, { size: 10.5, anchor: "middle", mono: true, fill: UI.quiet });
  b += text(cx(13), y1 - 12, t("cycle 13: the write to $D011", "Zyklus 13: das Schreiben nach $D011"), { size: 11.5, anchor: "middle", fill: UI.warning });
  b += text((cx(17) + cx(54)) / 2, y1 + 19, t("the VIC reads 37 colours of the new screen", "der VIC liest 37 Farben des neuen Bildschirms"), { size: 11.5, anchor: "middle", fill: "#000", weight: 600 });
  b += text(cx(15.5), y1 + 66, t("3 reads come too early: $FF", "3 Lesezugriffe kommen zu früh: $FF"), { size: 11.5, anchor: "middle", fill: UI.bad });
  b += line(cx(15.5), y1 + 28, cx(15.5), y1 + 54, { stroke: UI.bad });
  b += text(cx(39), y1 + 66, t("cycles 11 to 53: the VIC has the bus, the processor waits", "Zyklen 11 bis 53: Der VIC hat den Bus, der Prozessor wartet"), { size: 11.5, anchor: "middle", fill: UI.quiet });
  b += note(x0, y1 + 82, w, t(
    "The VIC begins a row where a line's lowest 3 bits equal YSCROLL. In cycle 13 of each line the SDK's interrupt writes YSCROLL = line & 7: the VIC finds a bad line\nand reads 40 colours from the screen that $D018 points at now. The first 3 of them come while the processor still has the bus, and read $FF: in the 24 dots at the left\nof lines 52 to 247 only the line's background comes out right, other colours become light gray or something else. That is the FLI bug; the image editor gives those dots the background.",
    "Der VIC beginnt eine Textzeile, wo die untersten 3 Bits einer Rasterzeile gleich YSCROLL sind. In Zyklus 13 jeder Zeile schreibt der Interrupt\ndes SDK YSCROLL = Zeile & 7: Der VIC findet eine Bad Line und liest 40 Farben aus dem Bildschirm, auf den $D018 jetzt zeigt. Die ersten 3 kommen,\nwährend der Prozessor noch den Bus hat, und lesen $FF: In den 24 Punkten links in den Zeilen 52 bis 247 kommt nur der Hintergrund der Zeile\nrichtig heraus, andere Farben werden hellgrau oder etwas anderes. Das ist der FLI-Bug; der Bildeditor gibt diesen Punkten den Hintergrund.",
  ), { color: UI.note, size: 12 });
  // The memory.
  const y2 = y1 + 222;
  b += text(x0, y2 - 26, t("3. The last 16 KB: all of them", "3. Die letzten 16 KB: alle"), { size: 13.5, weight: 600 });
  const screens = Array.from({ length: 8 }, (_, n) => ({ from: 0xc000 + n * 0x400, to: 0xc000 + n * 0x400 + 0x3f8, color: n % 2 ? UI.note : UI.accent, text: String(n) }));
  b += memory(x0, y2, w, [...screens, { from: 0xe000, to: 0xff40, color: UI.pink, text: t("the dots, 8000 bytes", "die Punkte, 8000 Bytes") }], { from: 0xc000, to: 0x10000, ticks: [0xc000, 0xd000, 0xe000, 0xff40] });
  b += rich(x0, y2 + 72, [[t("0 to 7: ", "0 bis 7: "), UI.text], [t("the 8 screens, one for each line of a row; ", "die 8 Bildschirme, einer für jede Zeile einer Textzeile; "), UI.quiet], ["c64::main!(start, stack_top = 0xC000)", UI.note], [t(": the program's stack below", ": der Stack des Programms darunter"), UI.quiet]], { size: 12 });
  b += rich(x0, y2 + 92, [[t("The colour RAM at $D800 is no memory of the bank: the VIC reads it beside the screens. Behind $D000 to $DFFF the RAM is there for the VIC all the same.", "Das Farb-RAM bei $D800 ist kein Speicher der Bank: Der VIC liest es neben den Bildschirmen. Hinter $D000 bis $DFFF ist das RAM für den VIC trotzdem da."), UI.quiet]], { size: 12 });
  return card(960, y2 + 114, t("How the VIC is tricked", "Wie der VIC überlistet wird"), t("Two registers in each of the picture's lines, in one exact cycle.", "Zwei Register in jeder Zeile des Bildes, in einem genauen Zyklus."), b);
}

export default { block, trick };

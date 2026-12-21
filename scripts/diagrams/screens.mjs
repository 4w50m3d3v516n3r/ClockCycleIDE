// The drawing of examples/basics/screens: the C64's memory, the expansion's, and what stash and fetch copy.
import { arrow, box, C64, card, code, hex, memory, note, rich, text, UI } from "../diagram-kit.mjs";

const SCREEN = 2048;
const COLORS = [[C64.blue, C64.lightBlue], [C64.brown, C64.yellow], [C64.green, C64.lightGreen], [C64.red, C64.lightRed]];
// The catalogue has page 0; the first claim gets the pages behind it.
const START = 0x100;

/** A screen in small: diagonal stripes of its two colours, as draw() paints them. */
function stripes(x, y, n, cell) {
  let b = "";
  const [dark, light] = COLORS[n];
  for (let row = 0; row < 25; row += 1) for (let c = 0; c < 40; c += 1) b += box(x + c * cell, y + row * cell, cell, cell, { fill: (c + row + 2 * n) % 8 < 4 ? light : dark });
  b += box(x + 6 * cell, y + 9 * cell, 28 * cell, 7 * cell, { fill: C64.black });
  return b;
}

function expansion(t) {
  let b = "";
  // The C64's 64 KB.
  const x0 = 40, y0 = 124;
  b += text(x0, y0 - 34, t("The C64: 64 KB that the processor sees", "Der C64: 64 KB, die der Prozessor sieht"), { size: 12.5, weight: 600 });
  b += memory(x0, y0, 820, [
    { from: 0x0400, to: 0x07e8, color: UI.note, text: "" },
    { from: 0x0801, to: 0x7000, color: UI.accent, text: t("program", "Programm") },
    { from: 0xd800, to: 0xdbe8, color: UI.warning, text: "" },
    { from: 0xdf00, to: 0xdf0b, color: UI.bad, text: "" },
  ], { ticks: [0x0000, 0x4000, 0x8000, 0xc000, 0xffff] });
  const sx = (a) => x0 + (a / 0x10000) * 820;
  b += text(sx(0x0400), y0 - 10, t("screen $0400: 1,000 characters", "Bildschirm $0400: 1.000 Zeichen"), { size: 11.5, fill: UI.note });
  b += text(sx(0xd800) - 8, y0 - 10, t("colour RAM $D800", "Farb-RAM $D800"), { size: 11.5, fill: UI.warning, anchor: "end" });
  b += text(sx(0xdf00) + 4, y0 - 10, t("REU $DF00", "REU $DF00"), { size: 11.5, fill: UI.bad });
  // The expansion's 512 KB.
  const y1 = 250;
  b += text(x0, y1 - 12, t("The REU: 512 KB that only stash and fetch reach", "Die REU: 512 KB, die nur stash und fetch erreichen"), { size: 12.5, weight: 600 });
  b += memory(x0, y1, 820, [
    { from: 0, to: 0x400, color: UI.pink },
    { from: START, to: START + 4 * SCREEN, color: UI.good },
  ], { to: 0x80000, ticks: [0, 0x20000, 0x40000, 0x60000, 0x7ffff].map((a) => a) });
  b += text(x0 + 820, y1 - 12, t("page 0, the first 256 bytes: the catalogue, who has which part", "Seite 0, die ersten 256 Bytes: der Katalog, wer welchen Teil hat"), { size: 11.5, fill: UI.pink, anchor: "end" });
  // "screens", magnified.
  const zx = 40, zy = 352, zw = 820;
  b += text(zx, zy - 12, t(`"screens": claim("screens", 4 * SCREEN), 8 KB from ${hex(START, 5)}`, `„screens“: claim("screens", 4 * SCREEN), 8 KB ab ${hex(START, 5)}`), { size: 12.5, weight: 600, fill: UI.good });
  b += arrow(x0 + 6, y1 + 36, zx + 4, zy - 26, { stroke: UI.good });
  const part = zw / 4;
  for (let n = 0; n < 4; n += 1) {
    const px = zx + n * part;
    b += box(px, zy, part / 2 - 2, 40, { fill: UI.note, rx: 3 }) + text(px + part / 4, zy + 25, t("characters", "Zeichen"), { size: 11, anchor: "middle", fill: "#000", weight: 600 });
    b += box(px + part / 2, zy, part / 2 - 4, 40, { fill: UI.warning, rx: 3 }) + text(px + part * 0.75 - 2, zy + 25, t("colours", "Farben"), { size: 11, anchor: "middle", fill: "#000", weight: 600 });
    b += text(px, zy + 56, hex(n * SCREEN, 4), { size: 11, mono: true, fill: UI.quiet }) + text(px + part / 2, zy + 56, hex(n * SCREEN + 1024, 4), { size: 11, mono: true, fill: UI.quiet });
    b += stripes(px + 24, zy + 76, n, 3.6);
    b += text(px + 24, zy + 76 + 25 * 3.6 + 16, t(`screen ${n + 1}`, `Bildschirm ${n + 1}`), { size: 11.5, fill: UI.quiet });
  }
  // The copies.
  const cy = zy + 210;
  b += code(40, cy, [
    "// once for each screen: into the expansion",
    "screens.stash(n as u32 * SCREEN, 0x0400, 1000);",
    "screens.stash_io(n as u32 * SCREEN + 1024, color_ram::BASE, 1000);",
    "// then, every second: back",
    "screens.fetch(n * SCREEN, 0x0400, 1000);",
    "screens.fetch_io(n * SCREEN + 1024, color_ram::BASE, 1000);",
  ].join("\n"), { size: 12 });
  b += note(560, cy, 300, t(
    "A region's places count from its\nbeginning: 0 is the first byte of\n\"screens\", wherever the catalogue\nput it. stash reads the RAM, also\nbelow the chips; stash_io reads\nwhat the processor sees, so the\ncolour RAM.",
    "Die Plätze einer Region zählen ab\nihrem Anfang: 0 ist das erste Byte\nvon „screens“, wo auch immer der\nKatalog es hinlegte. stash liest das\nRAM, auch unter den Chips; stash_io\nliest, was der Prozessor sieht, also\ndas Farb-RAM.",
  ), { size: 12 });
  // How long.
  const ty = cy + 150;
  b += rich(40, ty, [[t("A screen back: ", "Ein Bildschirm zurück: "), UI.quiet], ["REU ", UI.good, 600], [t("720 + 1.1 × 1,000 ≈ 2,000 cycles", "720 + 1,1 × 1.000 ≈ 2.000 Takte"), UI.text], ["    GeoRAM ", UI.warning, 600], [t("1,460 + 16 × 1,000 ≈ 17,000 cycles", "1.460 + 16 × 1.000 ≈ 17.000 Takte"), UI.text], [t("   (a picture: 19,656)", "   (ein Bild: 19.656)"), UI.quiet]], { size: 12.5 });
  return card(900, ty + 30, t("Four screens in the expansion", "Vier Bildschirme in der Erweiterung"), t("What the program keeps where, and how it gets there.", "Was das Programm wo aufbewahrt und wie es dorthin kommt."), b);
}

export default { expansion };

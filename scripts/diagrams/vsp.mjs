// The drawings of examples/effects/vsp, after the SDK's docs/effects/vsp.md: the VSP line in cycles (the write
// of $D011 in cycle 53 − chars), which bytes each row shows, the screen moving, and the fragile bytes. The
// letters are a PC font: the C64's are not ours to show.
import { box, C64, card, cycles, line, note, rich, text, UI } from "../diagram-kit.mjs";

const RAINBOW = ["red", "orange", "yellow", "lightGreen", "cyan", "lightBlue", "purple", "lightRed"].map((c) => C64[c]);
const FRIEZE = " Not a byte moves * VSP * DMA delay *   ";

/** A usual bad line and the VSP line, and the bytes the rows show then. */
function delay(t) {
  let b = "";
  const x0 = 220, w = 63 * 11, cx = (c) => x0 + (c / 63) * w, y0 = 120, chars = 13;
  const at = (c, y, label, color) => line(cx(c + 0.5), y - 6, cx(c + 0.5), y + 32, { stroke: color, width: 2 }) + text(cx(c + 0.5), y - 10, label, { size: 11, anchor: "middle", fill: color });
  b += text(40, y0 + 12, t("A bad line", "Eine Bad Line"), { size: 12.5, weight: 600 });
  b += text(40, y0 + 28, t("as always", "wie immer"), { size: 11, fill: UI.quiet });
  b += cycles(x0, y0, w, { marks: [{ from: 11, to: 14, color: UI.bad }, { from: 14, to: 54, color: UI.good, text: t("40 characters read, VC counts 40", "40 Zeichen gelesen, VC zählt 40") }] });
  b += at(13, y0, t("RC = 0", "RC = 0"), UI.quiet);
  const y1 = y0 + 92, write = 53 - chars;
  b += text(40, y1 + 12, t("The VSP line", "Die VSP-Zeile"), { size: 12.5, weight: 600 });
  b += text(40, y1 + 28, t(`line 50, fx::vsp(${chars})`, `Zeile 50, fx::vsp(${chars})`), { size: 11, fill: UI.quiet });
  b += cycles(x0, y1, w, { marks: [{ from: 14, to: write + 1, color: UI.raised }, { from: write + 1, to: 54, color: UI.good, text: `${chars}` }] });
  b += at(write, y1, t(`$D011 in cycle ${write}`, `$D011 in Zyklus ${write}`), UI.warning);
  b += text(cx(14) + 4, y1 + 17, t("idle: YSCROLL doesn't fit", "untätig: YSCROLL passt nicht"), { size: 10.5, fill: UI.quiet });
  b += rich(x0, y1 + 64, [[t(`From cycle ${write + 1} the line is a bad line: the VIC reads only ${chars} characters, and `, `Ab Zyklus ${write + 1} ist die Zeile eine Bad Line: Der VIC liest nur ${chars} Zeichen, und `), UI.text], [t(`the next row begins at ${chars}`, `die nächste Zeile beginnt bei ${chars}`), UI.warning]], { size: 12 });
  // The 1,024 bytes of the screen, 40 a line, and the rows that show them.
  const my = y1 + 112, cw = 14, ch = 9, mx = 220;
  b += text(40, my + 12, t("The screen's 1,024 bytes", "Die 1.024 Bytes des Bildschirms"), { size: 12.5, weight: 600 });
  b += text(40, my + 28, t("40 to a line, as in memory", "40 pro Zeile, wie im Speicher"), { size: 11, fill: UI.quiet });
  for (let j = 0; j < 1024; j++) {
    const r = Math.floor((j - chars) / 40), shown = j >= chars && j < chars + 1000;
    const fill = shown ? (r % 2 ? UI.accent : UI.note) : UI.raised;
    b += box(mx + (j % 40) * cw, my + Math.floor(j / 40) * ch, cw - 1, ch - 1, { fill, opacity: shown ? (r % 2 ? 0.75 : 0.6) : 1 });
  }
  for (const r of [0, 24]) {
    const y = my + (r + 0.5) * ch + 3, j = chars + 40 * r;
    b += text(mx + 40 * cw + 10, y + (r === 24 ? ch : 0), t(`row ${r}: bytes ${j} to ${j + 39}`, `Zeile ${r}: Bytes ${j} bis ${j + 39}`), { size: 10.5, fill: UI.text });
  }
  b += text(mx + 40 * cw + 10, my + 12 * ch, t("blue and purple:\nthe rows in turn", "Blau und Lila:\ndie Zeilen im Wechsel"), { size: 10.5, fill: UI.quiet, gap: 1.4 });
  b += rich(40, my + 26 * ch + 26, [[t("Each row begins where the one before ended: its first 27 characters are the end of a line of memory, its last 13 the beginning of the next.", "Jede Zeile beginnt, wo die vorige endete: ihre ersten 27 Zeichen sind das Ende einer Speicherzeile, ihre letzten 13 der Anfang der nächsten."), UI.quiet]], { size: 11.5 });
  b += note(40, my + 26 * ch + 40, 920, t(
    "The VIC begins a row of text where a line's lowest 3 bits equal the vertical scrolling: in cycle 11 it takes the bus, and from 14 to 53 it reads the row's 40\ncharacters, counting them. fx::vsp makes line 50 such a line only in its middle: the VIC begins late and counts fewer. Its row counter is still 7 from before,\nso the row ends at once, and the next one, the first on the screen, begins at what it counted. Not a byte is copied: copying would take 20,000 cycles.",
    "Der VIC beginnt eine Textzeile, wo die untersten 3 Bits einer Rasterzeile gleich dem senkrechten Scrollen sind: In Zyklus 11 nimmt er den Bus, und von 14\nbis 53 liest er die 40 Zeichen der Zeile und zählt sie. fx::vsp macht Zeile 50 erst in ihrer Mitte zu so einer Zeile: Der VIC beginnt spät und zählt weniger.\nSein Zeilenzähler steht noch auf 7 von vorher, also endet die Zeile sofort, und die nächste, die erste auf dem Bildschirm, beginnt bei dem, was er gezählt\nhat. Kein Byte wird kopiert: Kopieren würde 20.000 Zyklen brauchen.",
  ), { color: UI.note, size: 12 });
  return card(1000, my + 26 * ch + 130, t("DMA delay", "DMA-Verzögerung"), t("A line of 63 cycles, cycle 0 where $D012 shows the line, as the SDK counts; measured in VICE by the SDK.", "Eine Zeile aus 63 Zyklen, Zyklus 0, wo $D012 die Zeile zeigt, wie das SDK zählt; vom SDK in VICE gemessen."), b);
}

/** The screen sliding, a picture's lines, and the bytes VSP can hurt. */
function motion(t) {
  let b = "", css = "";
  const s = 2, x0 = 40, y0 = 104, rows = 4;
  // Three rows of the screen, the frieze moving one dot a picture; 38 columns hide the edges.
  b += text(x0, y0 - 12, t("Rows 0 to 3, sliding one dot a picture", "Zeilen 0 bis 3, ein Punkt pro Bild nach links"), { size: 12.5, weight: 600 });
  b += `<clipPath id="cols38"><rect x="${x0 + 8 * s}" y="${y0}" width="${304 * s}" height="${rows * 8 * s}"/></clipPath>`;
  b += box(x0, y0, 320 * s, rows * 8 * s, { fill: C64.black });
  b += `<g clip-path="url(#cols38)"><g class="moving slide">`;
  for (let r = 0; r < rows; r++)
    for (let copy = 0; copy < 2; copy++)
      [...FRIEZE].forEach((ch, c) => {
        if (ch !== " ") b += text(x0 + (copy * 40 + c) * 8 * s + 4 * s, y0 + r * 8 * s + 7 * s, ch, { size: 8 * s * 1.05, anchor: "middle", mono: true, fill: RAINBOW[Math.floor(c / 5)] });
      });
  b += `</g></g>\n`;
  b += box(x0, y0, 8 * s, rows * 8 * s, { fill: C64.black }) + box(x0 + 312 * s, y0, 8 * s, rows * 8 * s, { fill: C64.black });
  css += `.slide{animation:slide 6.4s linear infinite}@keyframes slide{from{transform:translateX(0)}to{transform:translateX(${-320 * s}px)}}`;
  b += rich(x0, y0 + rows * 8 * s + 20, [[t("Picture n: ", "Bild n: "), UI.quiet], ["chars = n / 8 % 40", UI.note], [", ", UI.quiet], ["fine = 7 − n % 8", UI.note], [t(": one dot to the left each picture, 320 dots in 6.4 seconds", ": ein Punkt nach links pro Bild, 320 Punkte in 6,4 Sekunden"), UI.quiet]], { size: 12 });
  b += text(x0, y0 + rows * 8 * s + 38, t("All rows hold the same 40 characters and colours: a step from 39 back to 0 looks like one more step.", "Alle Zeilen haben dieselben 40 Zeichen und Farben: Ein Schritt von 39 zurück auf 0 sieht aus wie ein Schritt mehr."), { size: 11.5, fill: UI.quiet });
  // A picture's lines.
  const ty = y0 + rows * 8 * s + 76;
  b += text(x0, ty, t("A picture", "Ein Bild"), { size: 12.5, weight: 600 });
  const steps = [
    ["40", t("the interrupt: the routine waits for its cycle with the timer; no sprites from here to 50", "der Interrupt: Die Routine wartet mit dem Timer auf ihren Zyklus; keine Sprites von hier bis 50"), UI.text],
    ["50", t("the VSP line: $D011 in cycle 53 − chars; it shows black (ECM and bitmap at once)", "die VSP-Zeile: $D011 in Zyklus 53 − chars; sie zeigt Schwarz (ECM und Bitmap zugleich)"), UI.warning],
    ["51", t("the rows, beginning chars characters further on", "die Zeilen, chars Zeichen weiter beginnend"), UI.good],
    ["251", t("main program: chars and the fine scrolling for the next picture, together", "Hauptprogramm: chars und das feine Scrollen für das nächste Bild, zusammen"), UI.note],
  ];
  steps.forEach(([l, what, color], i) => {
    b += text(x0 + 60, ty + 26 + i * 22, `${t("line", "Zeile")} ${l}`, { size: 12, anchor: "end", mono: true, fill: color });
    b += text(x0 + 74, ty + 26 + i * 22, what, { size: 12, fill: UI.text });
  });
  // The fragile bytes of a page.
  const fy = ty + 136, fs = 15;
  b += text(x0, fy, t("The fragile bytes of a page", "Die zerbrechlichen Bytes einer Seite"), { size: 12.5, weight: 600 });
  for (let i = 0; i < 256; i++) {
    const fragile = (i & 7) === 7;
    b += box(x0 + (i % 32) * fs, fy + 12 + Math.floor(i / 32) * fs, fs - 2, fs - 2, { fill: fragile ? UI.bad : UI.raised, rx: 2 });
  }
  b += text(x0, fy + 12 + 8 * fs + 16, t("$xx00 to $xxFF, 32 to a line: red are $xx07, $xx0F, ... $xxFF", "$xx00 bis $xxFF, 32 pro Zeile: Rot sind $xx07, $xx0F, ... $xxFF"), { size: 11.5, fill: UI.quiet });
  b += note(x0 + 32 * fs + 24, fy + 8, 960 - (x0 + 32 * fs + 24), t(
    "On some C64s the VIC's change of address in\nthe VSP line opens several rows of the RAM at\nonce: in every page, these 32 bytes can take\nbits from each other (Linus Åkesson, 2013).\nIt depends on the machine and its power-on.\nHere only the screen would suffer: VSP is for\ndemos. VICE shows it with -VICIIvspbug.",
    "Auf manchen C64 öffnet der Adresswechsel des\nVIC in der VSP-Zeile mehrere Zeilen des RAMs\nzugleich: In jeder Seite können diese 32 Bytes\nBits voneinander nehmen (Linus Åkesson, 2013).\nEs hängt von der Maschine und ihrem Einschalten\nab. Hier litte nur der Bildschirm: VSP ist für\nDemos. VICE zeigt es mit -VICIIvspbug.",
  ), { color: UI.bad, size: 12 });
  return card(1000, fy + 12 + 8 * fs + 40, t("The screen slides", "Der Bildschirm gleitet"), t("The program's frieze as it moves (a PC font stands for the C64's letters), its picture, and the price of VSP.", "Der Fries des Programms, wie er wandert (ein PC-Font steht für die Buchstaben des C64), sein Bild, und der Preis von VSP."), b, css);
}

export default { delay, motion };

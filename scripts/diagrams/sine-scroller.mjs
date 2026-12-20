// The drawings of examples/effects/sine-scroller. The letters are of our own design: the C64's font, which
// the program copies from the ROM, is not ours to show. The letters' code has the shape that the SDK's
// docs/effects/sine.md shows.
import { box, C64, card, code, line, memory, note, rich, sine, text, UI } from "../diagram-kit.mjs";

const RAINBOW = ["red", "orange", "yellow", "lightGreen", "cyan", "lightBlue", "purple", "lightRed"].map((c) => C64[c]);
const SINE = sine(20, 20);
// Two waves over the 256 dots of the table, as the program's WAVE.
const WAVE = Array.from({ length: 256 }, (_, i) => SINE[(2 * i) % 256]);
const FONT = {
  R: [".#####..", ".##..##.", ".##..##.", ".#####..", ".##.##..", ".##..##.", ".##..##.", "........"],
  U: [".##..##.", ".##..##.", ".##..##.", ".##..##.", ".##..##.", ".##..##.", "..####..", "........"],
  S: ["..####..", ".##..##.", ".##.....", "..####..", ".....##.", ".##..##.", "..####..", "........"],
  T: [".######.", "...##...", "...##...", "...##...", "...##...", "...##...", "...##...", "........"],
};
const MESSAGE = "    HELLO FROM RUST! THIS IS A SINE SCROLLER: EVERY COLUMN OF DOTS HAS ITS OWN HEIGHT, AND THE LETTERS BEND ALONG THE WAVE...        ";

/** The same four letters as a DYCP draws them and as the sine scroller does; and the code of one letter. */
function bend(t) {
  let b = "";
  const word = "RUST", phase = 112, s = 5.2, y0 = 110;
  const panel = (x, title, height) => {
    let p = text(x, y0 - 14, title, { size: 12.5, weight: 600 });
    p += box(x, y0, 32 * s, 48 * s, { fill: C64.black, stroke: UI.line });
    [...word].forEach((ch, c) =>
      FONT[ch].forEach((row, r) =>
        [...row].forEach((d, k) => {
          if (d === "#") p += box(x + (c * 8 + k) * s, y0 + (height(c, k) + r) * s, s - 0.4, s - 0.4, { fill: RAINBOW[c] });
        }),
      ),
    );
    for (let r = 1; r < 6; r++) p += line(x, y0 + r * 8 * s, x + 32 * s, y0 + r * 8 * s, { stroke: "#ffffff22", dash: "2 3" });
    return p;
  };
  b += panel(40, t("DYCP: a letter at one height", "DYCP: ein Buchstabe in einer Höhe"), (c) => WAVE[(phase + 8 * c) & 255]);
  b += panel(260, t("Sine scroller: dot column by dot column", "Sinus-Scroller: Punktspalte für Punktspalte"), (c, k) => WAVE[(phase + 8 * c + k) & 255]);
  b += rich(40, y0 + 48 * s + 24, [[t("DYCP: ", "DYCP: "), UI.quiet], ["wave[phase + 8c]", UI.note], ["      ", UI.text], [t("sine: ", "Sinus: "), UI.quiet], ["wave[phase + 8c + k]", UI.note], [t(", k the dot column 0 to 7", ", k die Punktspalte 0 bis 7"), UI.text]], { size: 12 });
  // The code of the letter T.
  const cx = 520;
  b += text(cx, y0 - 14, t("The code SineScroller::new writes for a T", "Der Code, den SineScroller::new für ein T schreibt"), { size: 12.5, weight: 600 });
  const lines = [
    t("; dot column 1: one dot, at the top", "; Punktspalte 1: ein Punkt, oben"),
    "ldy wave+1,x      ; " + t("its height", "ihre Höhe"),
    "lda (strip),y",
    "ora #%01000000    ; " + t("bit 7 - 1", "Bit 7 - 1"),
    "sta (strip),y",
    t("; dot column 2 the same, bit 7 - 2", "; Punktspalte 2 ebenso, Bit 7 - 2"),
    t("; dot column 3: 7 dots, rows 0 to 6", "; Punktspalte 3: 7 Punkte, Zeilen 0 bis 6"),
    "ldy wave+3,x",
    "lda (strip),y",
    "ora #%00010000",
    "sta (strip),y",
    "iny               ; " + t("the next row", "die nächste Zeile"),
    "lda (strip),y",
    "ora #%00010000",
    "sta (strip),y",
    "...               ; " + t("5 times more", "noch 5-mal"),
    t("; dot columns 4 to 6 the same", "; Punktspalten 4 bis 6 ebenso"),
    "rts",
  ].join("\n");
  b += code(cx, y0, lines, { size: 12, asm: true });
  const ny = Math.max(y0 + 48 * s + 44, y0 + 18 * 12 * 1.45 + 44);
  b += note(40, ny, 900, t(
    "A DYCP lifts each letter as a whole; here each of the 320 dot columns has its own height, and the letters bend with the wave. Copying bytes with masks for\nthat was too slow. So at the start the SDK writes a little program for each letter of the message: for each of its dots one lda, ora, sta, 13 cycles. A T has\n18 dots, a capital about 26: about 420 cycles a letter, however steep the wave. X holds phase + 8c, so wave+k,x is the height of dot column k.",
    "Ein DYCP hebt jeden Buchstaben als Ganzes; hier hat jede der 320 Punktspalten ihre eigene Höhe, und die Buchstaben biegen sich mit der Welle. Bytes mit\nMasken zu kopieren war dafür zu langsam. Also schreibt das SDK am Anfang ein kleines Programm für jeden Buchstaben des Texts: für jeden seiner Punkte ein lda,\nora, sta, 13 Zyklen. Ein T hat 18 Punkte, ein Großbuchstabe etwa 26: etwa 420 Zyklen pro Buchstabe, wie steil die Welle auch ist. X hält phase + 8c, also ist\nwave+k,x die Höhe von Punktspalte k.",
  ), { color: UI.note, size: 12 });
  return card(960, ny + 106, t("Letters that bend", "Buchstaben, die sich biegen"), t("The same four letters on the same wave, two ways; the letters here are drawn in a font of our own.", "Dieselben vier Buchstaben auf derselben Welle, auf zwei Arten; die Buchstaben hier sind in einem eigenen Font gezeichnet."), b);
}

/** Two character sets: one is drawn while the VIC shows the other; and the work area under the KERNAL. */
function sets(t) {
  let b = "";
  const x0 = 120, y0 = 104, w = 800, P = 19656, pw = w / 6, L252 = 252 * 63;
  const px = (cycles) => x0 + (cycles / P) * pw;
  // Six pictures; the draws take 24,000, 18,000 and 26,000 cycles.
  for (let p = 0; p < 6; p++) {
    b += box(x0 + p * pw, y0, pw - 2, 26, { fill: p % 4 < 2 ? C64.blue : C64.purple, rx: 2 });
    b += text(x0 + p * pw + pw / 2, y0 + 17, `${t("set", "Satz")} ${p % 4 < 2 ? "A $A000" : "B $A800"}`, { size: 11.5, anchor: "middle", fill: "#fff" });
    b += text(x0 + p * pw + 4, y0 - 8, `${t("picture", "Bild")} ${p + 1}`, { size: 11, fill: UI.quiet });
  }
  b += text(x0 - 10, y0 + 17, t("the VIC shows", "der VIC zeigt"), { size: 11.5, anchor: "end", fill: UI.quiet });
  b += text(x0 - 10, y0 + 53, t("the program", "das Programm"), { size: 11.5, anchor: "end", fill: UI.quiet });
  b += text(x0 - 10, y0 + 89, t("line 252", "Zeile 252"), { size: 11.5, anchor: "end", fill: UI.quiet });
  const draws = [24000, 18000, 26000];
  let start = L252 - P; // the swap before picture 1's
  draws.forEach((d, i) => {
    const s = Math.max(start, 0), e = start + d, into = i % 2 ? "A" : "B";
    b += box(px(s), y0 + 36, px(e) - px(s), 26, { fill: UI.accent, rx: 2 });
    b += text((px(s) + px(e)) / 2, y0 + 53, `${t("draw into", "zeichnen in")} ${into}: ${d.toLocaleString("en").replace(/,/g, t(",", "."))}`, { size: 11, anchor: "middle", fill: "#000", weight: 600 });
    const swap = start + 2 * P;
    b += box(px(e), y0 + 36, px(swap) - px(e), 26, { fill: UI.raised, stroke: UI.line, rx: 2 });
    b += text((px(e) + px(swap)) / 2, y0 + 53, t("waits", "wartet"), { size: 11, anchor: "middle", fill: UI.quiet });
    start = swap;
  });
  for (let p = 0; p < 6; p++) {
    const x = px(p * P + L252), swaps = p % 2 === 1;
    b += line(x, y0 - 2, x, y0 + 100, { stroke: swaps ? UI.warning : UI.line, width: swaps ? 2 : 1, dash: swaps ? undefined : "3 3" });
    b += text(x, y0 + 94, swaps ? t("swap", "tauschen") : t("count", "zählen"), { size: 11, anchor: "middle", fill: swaps ? UI.warning : UI.quiet });
  }
  b += note(40, y0 + 112, 880, t(
    "A picture takes 16,000 to 27,000 cycles to draw; a PAL picture has 19,656. So the program draws into the set the VIC doesn't show, and the interrupt at\nline 252, below the band, swaps them: $D018 for the set and $D016 for the fine scrolling, when a picture is ready and two pictures have passed. 25 pictures\na second, evenly, however long each one took. The program waits in `while READY.get() != 0 {}` until the swap has happened.",
    "Ein Bild zu zeichnen dauert 16.000 bis 27.000 Zyklen; ein PAL-Bild hat 19.656. Also zeichnet das Programm in den Satz, den der VIC nicht zeigt, und der\nInterrupt bei Zeile 252, unter dem Band, tauscht sie: $D018 für den Satz und $D016 für das feine Scrollen, wenn ein Bild fertig ist und zwei Bilder vergangen\nsind. 25 Bilder pro Sekunde, gleichmäßig, wie lange jedes auch gedauert hat. Das Programm wartet in `while READY.get() != 0 {}`, bis getauscht ist.",
  ).replace(/`/g, ""), { color: UI.note, size: 12 });
  // The work area under the KERNAL.
  const my = y0 + 230, letters = new Set(MESSAGE).size;
  b += text(40, my - 26, t("The work area: the 8 KB under the KERNAL", "Der Arbeitsbereich: die 8 KB unter dem KERNAL"), { size: 13, weight: 600 });
  let at = 0xe000;
  const part = (len, color, label, ink) => {
    const r = { from: at, to: at + len, color, text: label, ink };
    at += len;
    return r;
  };
  b += memory(40, my, 880, [
    part(512, UI.note, t("heights", "Höhen")),
    part(512, UI.accent, t("routines", "Routinen")),
    part(264, UI.pink, t("wave", "Welle")),
    part(letters * 200, UI.good, t(`the letters' code: ${letters} letters, about 200 bytes each`, `der Code der Buchstaben: ${letters} Buchstaben, je etwa 200 Bytes`)),
  ], { from: 0xe000, to: 0x10000, ticks: [0xe000, 0xe500, 0x10000 - 1] });
  b += rich(40, my + 74, [[t(`${letters} different signs in the message, the space too. 512 + 512 + 264 bytes of tables, and about 200 for each letter: about 34 fit.`, `${letters} verschiedene Zeichen im Text, das Leerzeichen auch. 512 + 512 + 264 Bytes Tabellen, und etwa 200 für jeden Buchstaben: etwa 34 passen.`), UI.text]], { size: 12 });
  b += rich(40, my + 94, [["mem::prepare!(mem::Config::Io)", UI.note], [t(": the KERNAL off, so the RAM under it is free; ", ": der KERNAL aus, also ist das RAM darunter frei; "), UI.quiet], ["mem::claim_under_kernal()", UI.note], [t(": the area", ": der Bereich"), UI.quiet]], { size: 12 });
  return card(960, my + 118, t("Two character sets", "Zwei Zeichensätze"), t("Six pictures: what the VIC shows, what the program draws, and what the interrupt at line 252 does.", "Sechs Bilder: was der VIC zeigt, was das Programm zeichnet, und was der Interrupt bei Zeile 252 tut."), b);
}

export default { bend, sets };

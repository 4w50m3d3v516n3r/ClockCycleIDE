// The drawings of examples/basics/two-sids.
import { box, C64, card, hex, line, note, rich, text, UI } from "../diagram-kit.mjs";

const GROUPS = [
  { n: 7, color: UI.note, voice: 1 },
  { n: 7, color: C64.lightGreen, voice: 2 },
  { n: 7, color: UI.warning, voice: 3 },
  { n: 4, color: C64.lightGray, en: "filter, volume", de: "Filter, Lautstärke" },
  { n: 4, color: C64.cyan, en: "read only", de: "nur lesen" },
];
const VOICE = ["freq lo", "freq hi", "pulse lo", "pulse hi", "control", "attack decay", "sustain release"];
const READ = ["POT X", "POT Y", "OSC 3", "ENV 3"];

/** A SID's 29 registers from `base`, in a row of boxes. */
function registers(x, y, base, t, o = {}) {
  const { w = 22, highlight = 0x1c, name, first = 1 } = o;
  let b = "";
  let r = 0;
  for (const g of GROUPS) {
    b += box(x + r * w, y - 18, g.n * w - 2, 14, { fill: g.color, opacity: 0.25, rx: 2 });
    const label = g.voice ? t(`voice ${g.voice + first - 1}`, `Stimme ${g.voice + first - 1}`) : t(g.en, g.de);
    b += text(x + r * w + 4, y - 7, label, { size: 10.5, fill: g.color });
    for (let i = 0; i < g.n; i++, r++) {
      const at = r === highlight;
      b += box(x + r * w, y, w - 2, 30, { fill: at ? UI.warning : UI.raised, stroke: g.color, rx: 2 });
      b += text(x + r * w + (w - 2) / 2, y + 19, (r & 0x1f).toString(16).toUpperCase().padStart(2, "0"), { size: 10.5, anchor: "middle", mono: true, fill: at ? "#000" : UI.text });
    }
  }
  b += text(x - 10, y + 19, name ?? hex(base), { size: 12, anchor: "end", mono: true, weight: 600 });
  return b;
}

/** The SID's registers, the second SID's, and what is at $D420 without one. */
function sids(t) {
  let b = "";
  const x0 = 90, y0 = 120;
  b += registers(x0, y0, 0xd400, t);
  b += text(x0 + 29 * 22 + 8, y0 + 19, t("← $D41C: ENV3", "← $D41C: ENV3"), { size: 11.5, fill: UI.warning, mono: true });
  b += text(x0, y0 + 50, t(`Each voice: ${VOICE.join(", ")}. The last four only for reading.`, `Jede Stimme: ${VOICE.join(", ")}. Die letzten vier nur zum Lesen.`), { size: 11.5, fill: UI.quiet });
  b += text(x0, y0 + 66, t(`Read only: ${READ.join(", ")}: the paddles, voice 3's wave and its envelope.`, `Nur lesen: ${READ.join(", ")}: die Paddles, die Welle der Stimme 3 und ihre Hüllkurve.`), { size: 11.5, fill: UI.quiet });
  const y1 = y0 + 116;
  b += registers(x0, y1, 0xd420, t, { first: 4 });
  b += text(x0 + 29 * 22 + 8, y1 + 19, t("← $D43C: ENV6", "← $D43C: ENV6"), { size: 11.5, fill: UI.warning, mono: true });
  b += text(x0, y1 + 50, t("The second SID: the same 29 registers, $20 higher. Voices 4, 5 and 6 of the tune.", "Der zweite SID: dieselben 29 Register, $20 höher. Die Stimmen 4, 5 und 6 des Stücks."), { size: 11.5, fill: UI.quiet });
  // The I/O page: the SID and its copies.
  const py = y1 + 104, pw = 760, px = 40;
  b += text(px, py - 10, t("$D400 to $D7FF: room for 32 SIDs of 32 bytes", "$D400 bis $D7FF: Platz für 32 SIDs zu 32 Bytes"), { size: 12.5, weight: 600 });
  for (let i = 0; i < 32; i++) {
    const at = 0xd400 + i * 0x20;
    const fill = i === 0 ? UI.warning : i === 1 ? UI.good : "#3b3a48";
    b += box(px + i * (pw / 32), py, pw / 32 - 2, 26, { fill, rx: 2 });
    if (i % 8 === 0) b += text(px + i * (pw / 32), py + 42, hex(at), { size: 10.5, fill: UI.quiet, mono: true });
  }
  b += text(px + pw, py + 42, "$D7FF", { size: 10.5, fill: UI.quiet, mono: true, anchor: "end" });
  b += rich(px, py + 66, [["■ ", UI.warning], [t("the C64's SID", "der SID des C64"), UI.text], ["    ■ ", UI.good], [t("$D420: the second SID, if there is one", "$D420: der zweite SID, wenn es ihn gibt"), UI.text], ["    ■ ", "#5a586a"], [t("copies of the first", "Kopien des ersten"), UI.text]], { size: 12 });
  b += note(px, py + 82, pw, t(
    "The C64's SID only looks at the lowest 5 bits of the address: at $D420, $D440 … $D7E0 it answers again, the same chip.\nA second SID on a board such as SIDFX or ARM2SID, in an Ultimate or in VICE takes one of these places, or one at $DE00.\nWithout it the program reads the first SID at $D43C, and both bars show voice 3.",
    "Der SID des C64 sieht nur die untersten 5 Bits der Adresse: Bei $D420, $D440 … $D7E0 antwortet er wieder, derselbe Chip.\nEin zweiter SID auf einer Platine wie SIDFX oder ARM2SID, in einem Ultimate oder in VICE nimmt einen dieser Plätze ein, oder einen bei $DE00.\nOhne ihn liest das Programm bei $D43C den ersten SID, und beide Balken zeigen Stimme 3.",
  ), { color: UI.note, size: 12 });
  return card(900, py + 160, t("Two SIDs in the memory", "Zwei SIDs im Speicher"), t("Each SID has 29 registers; the second has the same, 32 bytes higher.", "Jeder SID hat 29 Register; der zweite dieselben, 32 Bytes höher."), b);
}

/** Three frames: the raster interrupt once, the timer twice in each. */
function speed(t) {
  let b = "";
  const x0 = 140, w = 690, y0 = 120, frames = 3, frame = 19656, call = 9828;
  const X = (c) => x0 + (c / (frames * frame)) * w;
  const lane = (y, label, sub) => box(x0, y, w, 34, { fill: UI.raised, rx: 3 }) + text(x0 - 12, y + 16, label, { size: 12, anchor: "end" }) + text(x0 - 12, y + 30, sub, { size: 10.5, anchor: "end", fill: UI.quiet, mono: true });
  b += lane(y0, t("frames", "Bilder"), t("raster line 251", "Rasterzeile 251"));
  b += lane(y0 + 54, t("player calls", "Player-Aufrufe"), t("CIA 1 timer A", "CIA 1 Timer A"));
  b += lane(y0 + 108, t("effects", "Effekte"), t("1 step a frame", "1 Schritt je Bild"));
  for (let f = 0; f <= frames; f++) b += line(X(f * frame), y0 - 8, X(f * frame), y0 + 150, { stroke: UI.line, dash: "3 3" });
  for (let f = 0; f < frames; f++) {
    b += text(X(f * frame) + 6, y0 - 12, `${t("picture", "Bild")} ${f + 1}`, { size: 11, fill: UI.quiet });
    const tick = f * frame + (251 * 63);
    b += box(X(tick) - 2, y0 + 4, 4, 26, { fill: C64.lightBlue });
    b += text(X(tick) - 6, y0 + 22, "irq::frames + 1", { size: 10.5, mono: true, fill: UI.text, anchor: "end" });
  }
  for (let c = 0; c < frames * frame; c += call) {
    b += box(X(c + 400) - 2, y0 + 58, 4, 26, { fill: UI.warning });
    b += text(X(c + 400) + 6, y0 + 76, "play", { size: 10.5, mono: true });
  }
  for (let f = 0; f < frames; f++) {
    b += box(X(f * frame + 400) - 2, y0 + 112, 4, 26, { fill: UI.good });
    b += text(X(f * frame + 400) + 6, y0 + 130, t("step", "Schritt"), { size: 10.5, mono: true });
  }
  b += text(X(call + 400), y0 + 98, t("9828 cycles later", "9828 Takte später"), { size: 10.5, fill: UI.warning, anchor: "middle" });
  b += note(40, y0 + 168, 790, t(
    "The player's init sets CIA 1's timer A to 9827: an interrupt every 9828 cycles, half of the 19656 cycles of a PAL frame. The SDK\ncalls the player in each one and counts them: sound::music_time() runs twice as fast as irq::frames(). Everything the player does\nin a call (rows, vibrato, slides, tables) happens twice as often; the song's tempo is 12 instead of 6, so the rows still last as long.\nThe sound effects take a step in only one call of each frame.",
    "Das init des Players stellt Timer A der CIA 1 auf 9827: ein Interrupt alle 9828 Takte, die Hälfte der 19656 Takte eines PAL-Bildes.\nDas SDK ruft den Player in jedem auf und zählt sie: sound::music_time() läuft doppelt so schnell wie irq::frames(). Alles, was der Player\nin einem Aufruf tut (Zeilen, Vibrato, Slides, Tabellen), geschieht doppelt so oft; das Tempo des Stücks ist 12 statt 6, also dauern die\nZeilen gleich lang. Die Soundeffekte machen nur in einem Aufruf jedes Bildes einen Schritt.",
  ), { color: UI.warning, size: 12 });
  return card(870, y0 + 270, t("Twice a frame", "Zweimal je Bild"), t("Three pictures of the program: who calls what, and how often.", "Drei Bilder des Programms: wer was aufruft, und wie oft."), b);
}

export default { sids, speed };

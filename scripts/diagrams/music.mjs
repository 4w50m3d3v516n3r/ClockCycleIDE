// The drawings of examples/basics/music, from its song: assets/music.song.ron.
import { readFileSync } from "node:fs";
import { box, C64, card, line, note, path, rich, text, UI } from "../diagram-kit.mjs";

const source = readFileSync(new URL("../../examples/basics/music/assets/music.song.ron", import.meta.url), "utf8");
const TEMPO = Number(/tempo: (\d+)/.exec(source)[1]);
const PATTERNS = [...source.matchAll(/\[ \/\/ (\d\d)\n([\s\S]*?)\n\s*\],/g)].map((m) => [...m[2].matchAll(/"(\S{3}) /g)].map((r) => r[1]));
const EFFECTS = [...source.matchAll(/name: "(\w+)",\s*attack_decay: 0x(\w\w),\s*sustain_release: 0x(\w\w),\s*voice: (\d),\s*priority: (\d),\s*steps: \[([\s\S]*?)\]/g)].map((m) => ({
  name: m[1],
  ad: parseInt(m[2], 16),
  sr: parseInt(m[3], 16),
  priority: Number(m[5]),
  steps: [...m[6].matchAll(/"(\w\w) /g)].map((s) => parseInt(s[1], 16)),
}));
const ORDERS = /voices: \[\s*([\s\S]*?)\]/.exec(source)[1].match(/"([^"]*)"/g).map((s) => s.slice(1, -1).split(" "));
const NOTES = ["C-", "C#", "D-", "D#", "E-", "F-", "F#", "G-", "G#", "A-", "A#", "B-"];
/** A note moved by `by` half tones: E-4 and -2 is D-4. */
const transpose = (n, by) => {
  const i = NOTES.indexOf(n.slice(0, 2)) + 12 * Number(n[2]) + by;
  return NOTES[i % 12] + Math.floor(i / 12);
};
/** A voice's rows in the order it plays them: its orderlist's patterns, transposed. */
function rowsOf(voice, count) {
  const out = [];
  let by = 0;
  const order = ORDERS[voice].slice(0, ORDERS[voice].indexOf("loop"));
  for (let i = 0; out.length < count; i = (i + 1) % order.length) {
    const o = order[i];
    if (/^[+-]/.test(o)) by = Number(o);
    else out.push(...PATTERNS[parseInt(o, 16)].map((n) => (/^[A-G]/.test(n) ? transpose(n, by) : n)));
  }
  return out;
}
const DRUM = (() => {
  const m = /name: "DRUM",\s*attack_decay: 0x(\w\w),\s*sustain_release: 0x(\w\w)/.exec(source);
  return { ad: parseInt(m[1], 16), sr: parseInt(m[2], 16) };
})();

// The SID's envelope, as reSID computes it: cycles between steps for each rate, and slower steps when it is low.
const RATE = [9, 32, 63, 95, 149, 220, 267, 313, 392, 977, 1954, 3126, 3907, 11720, 19532, 31251];
const FRAME = 19656;
const slower = (level) => (level <= 6 ? 30 : level <= 14 ? 16 : level <= 26 ? 8 : level <= 54 ? 4 : level <= 93 ? 2 : 1);

/** ENV3 at the end of each frame: `gates[i]` says whether the gate is on in frame i. */
function envelope(ad, sr, gates) {
  let [level, state, wait] = [0, "release", 0];
  const out = [];
  let was = false;
  for (const gate of gates) {
    if (gate && !was) state = "attack";
    if (!gate && was) state = "release";
    was = gate;
    for (let c = 0; c < FRAME; ) {
      const sustain = (sr >> 4) * 17;
      const rate = state === "attack" ? RATE[ad >> 4] : state === "decay" ? RATE[ad & 15] : RATE[sr & 15];
      const period = state === "attack" ? rate : rate * slower(level);
      const step = Math.min(period - wait, FRAME - c);
      wait += step;
      c += step;
      if (wait < period) continue;
      wait = 0;
      if (state === "attack") {
        level = Math.min(level + 1, 255);
        if (level === 255) state = "decay";
      } else if (state === "decay") {
        if (level > sustain) level--;
      } else if (level > 0) level--;
    }
    out.push(level);
  }
  return out;
}

/** The three voices for four seconds, and the effects that take voice 3. */
function voices(t) {
  const frames = 216, x0 = 110, w = 720, y0 = 104, lane = 46;
  const X = (f) => x0 + (f / frames) * w;
  let b = "";
  const names = [t("voice 1: LEAD", "Stimme 1: LEAD"), t("voice 2: BASS", "Stimme 2: BASS"), t("voice 3: DRUM", "Stimme 3: DRUM")];
  const colours = [UI.note, C64.lightGreen, C64.lightGray];
  // The orderlists: voice 1 plays pattern 0 (also transposed), voice 2 pattern 1, voice 3 pattern 2.
  const effects = [
    { at: 40, e: "JUMP" },
    { at: 100, e: "BOOM" },
    { at: 118, e: "COIN", refused: true },
    { at: 170, e: "COIN" },
  ];
  const busy = [];
  for (const k of effects) {
    const e = EFFECTS.find((x) => x.name === k.e);
    const playing = busy.find((p) => k.at >= p.from && k.at < p.to);
    k.refused = playing && e.priority < playing.priority;
    if (!k.refused) busy.push({ from: k.at, to: k.at + e.steps.length, priority: e.priority, name: e.name });
  }
  for (let v = 0; v < 3; v++) {
    const y = y0 + v * lane;
    b += text(x0 - 10, y + 20, names[v], { size: 12, anchor: "end", fill: UI.text });
    b += box(x0, y, w, lane - 10, { fill: UI.raised, rx: 3 });
    const rows = rowsOf(v, frames / TEMPO + 16);
    for (let f = 0, r = 0; f < frames; f += TEMPO, r++) {
      const n = rows[r];
      if (n === "..." || n === "===" || n === "+++") continue;
      // To the next row with a note or a stop.
      let len = 1;
      while (rows[r + len] === "...") len++;
      const end = Math.min(f + len * TEMPO, frames);
      const covered = v === 2 && busy.some((p) => f < p.to && end > p.from);
      b += box(X(f) + 1, y + 6, X(end) - X(f) - 2, lane - 22, { fill: colours[v], rx: 2, opacity: covered ? 0.25 : 0.85 });
      if (v < 2 && X(end) - X(f) > 22) b += text(X(f) + 4, y + 23, n, { size: 10, fill: "#000", mono: true });
    }
  }
  // The effects on voice 3.
  const y3 = y0 + 2 * lane;
  for (const p of busy) {
    b += box(X(p.from), y3 + 2, X(p.to) - X(p.from), lane - 14, { fill: p.name === "BOOM" ? UI.bad : UI.warning, rx: 3 });
    b += text(X(p.from) + 4, y3 + 22, p.name, { size: 11, fill: "#000", weight: 700, mono: true });
  }
  const ky = y0 + 3 * lane + 8;
  for (const k of effects) {
    const key = { JUMP: "2", BOOM: "3", COIN: "1" }[k.e];
    b += line(X(k.at), y3 + lane - 10, X(k.at), ky + 4, { stroke: k.refused ? UI.bad : UI.quiet, dash: "2 2" });
    b += box(X(k.at) - 11, ky + 4, 22, 22, { fill: UI.raised, stroke: k.refused ? UI.bad : UI.line, rx: 4 });
    b += text(X(k.at), ky + 19.5, key, { size: 12, anchor: "middle", mono: true, weight: 700 });
    if (k.refused) b += text(X(k.at), ky + 42, t("COIN: priority 1 < 2, not played", "COIN: Priorität 1 < 2, nicht gespielt"), { size: 11, fill: UI.bad, anchor: "middle" });
  }
  b += text(x0 - 10, ky + 20, t("keys", "Tasten"), { size: 12, anchor: "end", fill: UI.quiet });
  for (let s = 0; s <= 4; s++) b += line(X(s * 50), y0 - 6, X(s * 50), y0 - 2, { stroke: UI.quiet }) + text(X(s * 50), y0 - 10, `${s} s`, { size: 10.5, fill: UI.quiet, anchor: "middle", mono: true });
  b += note(40, ky + 58, 790, t(
    `The tune plays all three voices. An effect takes voice 3 for as many pictures as it has steps (JUMP ${EFFECTS[1].steps.length}, BOOM ${EFFECTS[2].steps.length}, COIN ${EFFECTS[0].steps.length}),\nand the drum's notes under it are not heard; then the tune has the voice back. One effect cuts off another only with the same or a\nhigher priority: COIN (1) can't cut off BOOM (2). A row of the tune lasts ${TEMPO} pictures (tempo ${TEMPO}).`,
    `Die Melodie spielt alle drei Stimmen. Ein Effekt nimmt Stimme 3 für so viele Bilder, wie er Schritte hat (JUMP ${EFFECTS[1].steps.length}, BOOM ${EFFECTS[2].steps.length}, COIN ${EFFECTS[0].steps.length}),\nund die Noten der Trommel darunter hört man nicht; dann hat die Melodie die Stimme zurück. Ein Effekt bricht einen anderen nur mit\ngleicher oder höherer Priorität ab: COIN (1) kann BOOM (2) nicht abbrechen. Eine Zeile der Melodie dauert ${TEMPO} Bilder (Tempo ${TEMPO}).`,
  ), { color: UI.note, size: 12 });
  return card(870, ky + 144, t("Three voices, and effects on the third", "Drei Stimmen, und Effekte auf der dritten"), t("Four seconds of the program, as the player plays them, with keys pressed now and then.", "Vier Sekunden des Programms, wie der Player sie spielt, mit ab und zu gedrückten Tasten."), b);
}

/** How loud voice 3 is in each picture: what sid::ENV3 gives the program, and the bar. */
function loudness(t) {
  let b = "";
  const frames = 40, cw = 250, ch = 150, y0 = 110;
  const ad = (v) => ({ a: v >> 4, d: v & 15 });
  EFFECTS.forEach((e, i) => {
    const x0 = 60 + i * (cw + 30);
    const gates = Array.from({ length: frames }, (_, f) => f < e.steps.length && (e.steps[f] & 1) === 1);
    const env = envelope(e.ad, e.sr, gates);
    const X = (f) => x0 + (f / frames) * cw;
    const Y = (v) => y0 + ch - (v / 255) * ch;
    b += text(x0, y0 - 26, e.name, { size: 13, weight: 700, mono: true });
    b += text(x0 + 52, y0 - 26, `AD ${e.ad.toString(16).toUpperCase().padStart(2, "0")}  SR ${e.sr.toString(16).toUpperCase().padStart(2, "0")}`, { size: 11.5, fill: UI.quiet, mono: true });
    b += text(x0, y0 - 10, t(`attack ${ad(e.ad).a}, decay ${ad(e.ad).d}, sustain ${e.sr >> 4}, release ${e.sr & 15}`, `Attack ${ad(e.ad).a}, Decay ${ad(e.ad).d}, Sustain ${e.sr >> 4}, Release ${e.sr & 15}`), { size: 11, fill: UI.quiet });
    b += box(x0, y0, cw, ch, { fill: UI.raised });
    // The bar's colours: 20 squares from 160, 28 from 224.
    b += box(x0, Y(255), cw, Y(224) - Y(255), { fill: UI.bad, opacity: 0.12 });
    b += box(x0, Y(224), cw, Y(160) - Y(224), { fill: UI.warning, opacity: 0.12 });
    b += box(x0, Y(e.steps.length ? 255 : 0), X(e.steps.length) - x0, 4, { fill: UI.good, opacity: 0.8 });
    b += text(x0 + 4, Y(255) + 16, t("gate on", "Gate an"), { size: 10, fill: UI.good });
    b += path(env.map((v, f) => `${f ? "L" : "M"}${X(f + 1)},${Y(v)}`).join(""), { stroke: UI.warning, width: 2 });
    for (let f = 0; f < frames; f++) b += `<circle cx="${X(f + 1)}" cy="${Y(env[f])}" r="2" fill="${UI.warning}"/>`;
    b += "\n";
    for (const v of [0, 128, 255]) b += text(x0 - 6, Y(v) + 4, v, { size: 10, fill: UI.quiet, anchor: "end", mono: true });
    for (const f of [0, 20, 40]) b += text(X(f), y0 + ch + 14, f, { size: 10, fill: UI.quiet, anchor: "middle", mono: true });
    // The bar for the first picture.
    const loud = env[0] >> 3;
    const by = y0 + ch + 34;
    b += text(x0, by - 4, t(`picture 1: ENV3 = ${env[0]}, ${env[0]} / 8 = ${loud} squares`, `Bild 1: ENV3 = ${env[0]}, ${env[0]} / 8 = ${loud} Kästchen`), { size: 11, fill: UI.text });
    for (let q = 0; q < 32; q++) b += box(x0 + q * (cw / 32), by + 2, cw / 32 - 1.5, 10, { fill: q < loud ? (q < 20 ? C64.green : q < 28 ? C64.yellow : C64.red) : "#ffffff10" });
  });
  b += text(60 + (3 * (cw + 30) - 30) / 2, y0 + ch + 30 + 46, t("pictures since the key, 50 a second", "Bilder seit der Taste, 50 in der Sekunde"), { size: 11, fill: UI.quiet, anchor: "middle" });
  b += note(60, y0 + ch + 92, 3 * cw + 60, t(
    "The SID's envelope: when the gate goes on, the voice gets loud (attack), falls to the sustain level (decay) and stays there; when the\ngate goes off, it fades (release). sid::ENV3 reads voice 3's level, 0 to 255: the only one the processor can read. The program\ndivides it by 8 for 0 to 31 squares, green, then yellow from 20, red from 28. Computed here as the SID does it, one point per picture.",
    "Die Hüllkurve des SID: Wenn das Gate angeht, wird die Stimme laut (Attack), fällt auf die Haltestufe (Decay) und bleibt dort; wenn das\nGate ausgeht, klingt sie aus (Release). sid::ENV3 liest die Stufe der Stimme 3, 0 bis 255: die einzige, die der Prozessor lesen kann.\nDas Programm teilt sie durch 8 für 0 bis 31 Kästchen, grün, ab 20 gelb, ab 28 rot. Hier so berechnet wie im SID, ein Punkt je Bild.",
  ), { color: UI.warning, size: 12 });
  return card(900, y0 + ch + 172, t("How loud voice 3 is", "Wie laut Stimme 3 ist"), t("The three effects' envelopes, picture by picture, and the bar the program draws.", "Die Hüllkurven der drei Effekte, Bild für Bild, und der Balken, den das Programm zeichnet."), b);
}

export default { voices, loudness };
// The drum's envelope isn't drawn: its notes are short, and the effects show the parts of an envelope better.
void DRUM;
void rich;

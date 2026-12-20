// The drawings of examples/basics/sprites: its own sprites, read from its file.
import { readFileSync } from "node:fs";
import { arrow, box, C64, card, code, hex, line, memory, note, path, rich, text, UI } from "../diagram-kit.mjs";

const RON = readFileSync(new URL("../../examples/basics/sprites/assets/game.sprites.ron", import.meta.url), "utf8");
const colour = (name) => C64[name[0].toLowerCase() + name.slice(1)];
const [MC0, MC1] = [/multicolor0: (\w+)/.exec(RON)[1], /multicolor1: (\w+)/.exec(RON)[1]].map(colour);
/** Each sprite of the file: its name, colour, kind and frames of dots. */
const SPRITES = RON.split(/\n\s*\(\n\s*name: /).slice(1).map((part) => ({
  name: /^"(\w+)"/.exec(part)[1],
  color: colour(/color: (\w+)/.exec(part)[1]),
  multi: /multicolor: true/.test(part),
  hold: +/hold: (\d+)/.exec(part)[1],
  play: /play: (\w+)/.exec(part)[1],
  frames: [...part.matchAll(/dots: \[([^\]]*)\]/g)].map((m) => [...m[1].matchAll(/"([^"]*)"/g)].map((r) => r[1])),
}));

/** A frame's dots, `d` screen dots each; a multicolour dot is two wide. */
function shape(x, y, s, frame, d) {
  let b = "";
  frame.forEach((row, r) => {
    [...row].forEach((ch, c) => {
      const fill = s.multi ? { "+": MC0, o: s.color, "#": MC1 }[ch] : ch === "#" ? s.color : null;
      if (fill) b += box(x + c * d * (s.multi ? 2 : 1), y + r * d, d * (s.multi ? 2 : 1), d, { fill });
    });
  });
  return b;
}

/** The screen in dots, the four figures, and the edges the program uses. */
function places(t) {
  const x0 = 70, y0 = 96, k = 1.45;
  const X = (x) => x0 + x * k, Y = (y) => y0 + y * k;
  const [bird, ball] = SPRITES;
  let b = box(X(-34), Y(-26), 388 * k, 252 * k, { fill: C64.blue, rx: 3 }) + box(X(0), Y(0), 320 * k, 200 * k, { fill: C64.lightBlue });
  b += shape(X(60), Y(70), bird, bird.frames[0], k);
  b += shape(X(200), Y(130), bird, bird.frames[2], k);
  b += shape(X(150), Y(30), ball, ball.frames[0], k);
  // The box of a sprite, and its corner.
  for (const [x, y, name] of [[60, 70, "first"], [200, 130, "second"], [150, 30, "ball"]]) {
    b += box(X(x), Y(y), 24 * k, 21 * k, { fill: "none", stroke: UI.ground, dash: "2 2", width: 1 });
    b += `<circle cx="${X(x)}" cy="${Y(y)}" r="2.6" fill="${UI.bad}"/>\n`;
    b += text(X(x) + 2, Y(y) - 4, `${name} (${x}, ${y})`, { size: 10.5, mono: true, fill: "#1b1a24", weight: 600 });
  }
  // The ball's edges: FLOOR and WALL are where its corner may go.
  b += line(X(0), Y(179), X(320), Y(179), { stroke: UI.bad, dash: "5 3", width: 1.5 });
  b += text(X(4), Y(179) - 4, "FLOOR = 200 - 21 = 179", { size: 11, mono: true, fill: "#5a1010", weight: 600 });
  b += line(X(296), Y(0), X(296), Y(200), { stroke: UI.bad, dash: "5 3", width: 1.5 });
  b += text(X(292), Y(100), "WALL = 320 - 24 = 296", { size: 11, mono: true, fill: "#5a1010", weight: 600, anchor: "end" });
  b += text(X(0), Y(0) - 8, "0, 0", { size: 11, mono: true, fill: UI.text });
  b += text(X(320), Y(200) + 16, "320, 200", { size: 11, mono: true, fill: UI.text, anchor: "end" });
  // A bird that leaves on the right comes back on the left, outside the screen.
  b += arrow(X(250), Y(60), X(345), Y(60), { stroke: UI.warning });
  b += text(X(250), Y(56), t("x > 330: back to -24", "x > 330: zurück auf -24"), { size: 11, fill: UI.warning, weight: 600 });
  const nx = X(388) - 10;
  b += note(nx, 96, 300, t(
    "A place is the sprite's top left corner\n(the red dot), in dots from the screen's\ntop left corner: x 0 to 319, y 0 to 199.\nA sprite is 24 × 21 dots.\n\nSo the ball touches the floor when its\ncorner is at y = 200 - 21, the right wall\nat x = 320 - 24. Outside the screen,\nunder the border, a sprite can't be seen:\nthat's how the birds fly in and out.",
    "Ein Platz ist die linke obere Ecke des\nSprites (der rote Punkt), in Punkten von\nder linken oberen Ecke des Bildschirms:\nx 0 bis 319, y 0 bis 199. Ein Sprite ist\n24 × 21 Punkte groß.\n\nAlso berührt der Ball den Boden, wenn\nseine Ecke bei y = 200 - 21 ist, die rechte\nWand bei x = 320 - 24. Außerhalb, unter\ndem Rahmen, sieht man ein Sprite nicht:\nso fliegen die Vögel herein und hinaus.",
  ), { color: UI.bad });
  return card(nx + 320, 470, t("Places in dots", "Plätze in Punkten"), t("The screen is 320 × 200 dots; each figure is one of the VIC's eight sprites.", "Der Bildschirm ist 320 × 200 Punkte groß; jede Figur ist eins der acht Sprites des VIC."), b);
}

/** The ball's height over 6 seconds, as the program computes it. */
function bounce(t) {
  // The same arithmetic as the program, in quarters of a dot.
  const FLOOR = 179;
  let ball = { y: 30 * 4, dy: 0 };
  const ys = [];
  for (let i = 0; i < 300; i++) {
    ball.dy += 1;
    ball.y += ball.dy;
    if (ball.y > FLOOR * 4) {
      ball.y = FLOOR * 4;
      ball.dy = Math.trunc((-ball.dy * 9) / 10);
      if (ball.dy > -20) ball.dy = -44;
    }
    ys.push(Math.trunc(ball.y / 4));
  }
  const x0 = 70, y0 = 90, w = 600, h = 220;
  const X = (i) => x0 + (i / 300) * w, Y = (y) => y0 + ((y + 80) / 280) * h;
  let b = box(x0, y0, w, h, { fill: UI.raised, rx: 4 });
  b += line(x0, Y(FLOOR), x0 + w, Y(FLOOR), { stroke: UI.bad, dash: "5 3" });
  b += text(x0 + w + 8, Y(FLOOR) + 4, "FLOOR", { size: 11, mono: true, fill: UI.bad });
  b += box(x0, y0, w, Y(0) - y0, { fill: C64.blue, opacity: 0.55 });
  b += text(x0 + w - 8, y0 + 16, t("above the screen: under the border, unseen", "über dem Bildschirm: unter dem Rahmen, unsichtbar"), { size: 11, fill: UI.quiet, anchor: "end" });
  for (const y of [-50, 0, 50, 100, 150, 200]) b += text(x0 - 8, Y(y) + 4, y, { size: 10.5, mono: true, fill: UI.quiet, anchor: "end" });
  for (let s = 0; s <= 6; s++) b += text(X(s * 50), y0 + h + 16, `${s} s`, { size: 10.5, fill: UI.quiet, anchor: "middle" });
  b += path(`M${ys.map((y, i) => `${X(i).toFixed(1)},${Y(y).toFixed(1)}`).join(" L")}`, { stroke: UI.warning, width: 2, join: "round" });
  // Where it was kicked up again.
  const kicks = [];
  ys.forEach((y, i) => i > 0 && y === FLOOR && ys[i - 1] !== FLOOR && kicks.push(i));
  b += text(x0 + 8, Y(0) + 16, t("y of the ball, one point per picture", "y des Balls, ein Punkt je Bild"), { size: 11.5, fill: UI.quiet });
  b += code(x0, y0 + h + 34, "b.dy += 1;\nb.y += b.dy;\nif b.y > FLOOR * 4 {\n    b.y = FLOOR * 4;\n    b.dy = -b.dy * 9 / 10;\n    if b.dy > -20 {\n        b.dy = -44;", { size: 12 });
  b += note(x0 + 250, y0 + h + 34, 350, t(
    "Each picture the ball falls a little faster (dy + 1)\nand moves by dy. On the floor it turns round with\n9/10 of its speed. Once that is less than 20, a kick\nof 44 sends it up again, even over the screen.\n\nAll in quarters of a dot: dy = 1 is a quarter dot\nper picture, so the fall looks smooth. b.y / 4 is\nthe place in dots for the sprite.",
    "Jedes Bild fällt der Ball etwas schneller (dy + 1)\nund bewegt sich um dy. Am Boden kehrt er mit 9/10\nseiner Geschwindigkeit um. Ist das weniger als 20,\nschickt ihn ein Stoß von 44 wieder hoch, sogar über\nden Bildschirm.\n\nAlles in Vierteln eines Punkts: dy = 1 ist ein\nViertelpunkt je Bild, so sieht der Fall weich aus.\nb.y / 4 ist der Platz in Punkten für das Sprite.",
  ), { color: UI.warning });
  return card(760, y0 + h + 214, t("How the ball falls and bounces", "Wie der Ball fällt und springt"), t(`${kicks.length} bounces in 6 seconds, computed as the program does it.`, `${kicks.length} Sprünge in 6 Sekunden, so berechnet wie im Programm.`), b);
}

/** The animations: frames, how long each is held, and in which order. */
function frames(t) {
  let b = "";
  const d = 3.2;
  let y = 84;
  for (const s of SPRITES) {
    b += rich(40, y + 4, [[s.name, UI.note, 600], [`  hold: ${s.hold}, play: ${s.play}`, UI.quiet]], { size: 12.5, mono: true });
    s.frames.forEach((f, i) => {
      const x = 40 + i * (24 * d + 22);
      b += box(x, y + 14, 24 * d, 21 * d, { fill: C64.lightBlue, rx: 2 });
      b += shape(x, y + 14, s, f, d);
      b += text(x + 12 * d, y + 14 + 21 * d + 14, `${t("frame", "Bild")} ${i}`, { size: 10.5, fill: UI.quiet, anchor: "middle" });
    });
    const words = {
      PingPong: t(`0, 1, 2, 1, 0, 1 …: forwards and back.\nEach frame for ${s.hold} pictures.`, `0, 1, 2, 1, 0, 1 …: vorwärts und zurück.\nJedes Bild ${s.hold} Bilder des Schirms lang.`),
      Loop: t(`One frame: animate() changes nothing.`, `Ein Bild: animate() ändert nichts.`),
      Once: t(`0, 1, 2, 3, then animate() gives false:\nthe program hides the bang. ${s.hold} pictures each.`, `0, 1, 2, 3, dann gibt animate() false:\ndas Programm versteckt den Knall. Je ${s.hold} Bilder.`),
    }[s.play];
    b += text(40 + 4 * (24 * d + 22) + 10, y + 40, words, { size: 12, fill: UI.text });
    y += 21 * d + 56;
  }
  return card(800, y + 4, t("Animations from the sprite editor", "Animationen aus dem Sprite-Editor"), t("game.sprites.ron: each sprite's frames, how long each is shown, and the order. figure.animate() plays them.", "game.sprites.ron: die Bilder jedes Sprites, wie lange jedes gezeigt wird, und die Reihenfolge. figure.animate() spielt sie."), b);
}

/** Where the SDK puts the screen and the shapes: the VIC's last 16 KB. */
function banks(t) {
  const x0 = 50, w = 700;
  let b = text(x0, 92, t("All 64 KB of memory", "Alle 64 KB Speicher"), { size: 12.5, weight: 600 });
  b += memory(x0, 100, w, [
    { from: 0x0000, to: 0x0800, color: UI.line, text: "" },
    { from: 0x0800, to: 0xc000, color: "#3d5f99", text: t("the program's", "für das Programm"), ink: UI.text },
    { from: 0xc000, to: 0x10000, color: UI.warning, text: t("the VIC sees this", "das sieht der VIC") },
  ], { ticks: [0x0000, 0x4000, 0x8000, 0xc000, 0xffff] });
  // The last 16 KB, larger.
  const zx = x0, zy = 196, zw = w;
  b += path(`M${x0 + w * 0.75},134 L${zx},${zy} M${x0 + w},134 L${zx + zw},${zy}`, { stroke: UI.warning, dash: "3 3" });
  b += memory(zx, zy, zw, [
    { from: 0xc000, to: 0xc3e8, color: C64.lightBlue, text: t("screen", "Schirm") },
    { from: 0xd000, to: 0xd800, color: UI.good, text: t("shapes", "Formen") },
    { from: 0xd800, to: 0xe000, color: C64.lightGray, text: t("characters", "Zeichen") },
  ], { from: 0xc000, to: 0x10000, h: 40, ticks: [0xc000, 0xc400, 0xd000, 0xd800, 0xe000, 0xffff] });
  b += note(x0, 270, w, t(
    "The VIC sees 16 KB at a time, a bank. For sprites the SDK takes the last one, $C000 to $FFFF, so the program keeps\nthe memory below. It moves the screen to $C000 and puts the shapes at $D000, under the chips, where the processor\nsees the chips' registers but the VIC sees the RAM. A copy of the characters goes beside them: the VIC needs them\nin its bank, too.",
    "Der VIC sieht 16 KB auf einmal, eine Bank. Für Sprites nimmt das SDK die letzte, $C000 bis $FFFF, damit das Programm\nden Speicher darunter behält. Es verlegt den Bildschirm nach $C000 und legt die Formen nach $D000, unter die Chips:\nDort sieht der Prozessor die Register der Chips, der VIC aber das RAM. Eine Kopie der Zeichen kommt daneben: Auch\nsie braucht der VIC in seiner Bank.",
  ), { color: UI.warning, size: 12 });
  return card(800, 360, t("Where the sprites are in memory", "Wo die Sprites im Speicher sind"), t("A shape is 63 bytes (3 per row, 21 rows) plus one spare: 64. 32 shapes fit into $D000 to $D7FF.", "Eine Form sind 63 Bytes (3 je Zeile, 21 Zeilen) und eins frei: 64. 32 Formen passen in $D000 bis $D7FF."), b);
}

export default { places, bounce, frames, banks };

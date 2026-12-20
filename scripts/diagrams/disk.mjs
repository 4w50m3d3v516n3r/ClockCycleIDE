// The drawings of examples/basics/disk, from its levels: levels/level*.txt.
import { readFileSync } from "node:fs";
import { arrow, box, C64, card, code, hex, note, rich, text, UI } from "../diagram-kit.mjs";

const LEVELS = [1, 2, 3].map((n) => readFileSync(new URL(`../../examples/basics/disk/levels/level${n}.txt`, import.meta.url), "utf8").replace(/\r/g, ""));
const COINS = LEVELS.map((l) => [...l].filter((c) => c === "*").length);
const SCORE = COINS.reduce((a, b) => a + b, 0) * 10;
const LOOK = { "#": [160, C64.brown], "*": [42, C64.yellow], "@": [0, C64.white] };

/** A level as the program draws it: one square per character. */
function level(x, y, s, cell) {
  let b = "";
  s.split("\n").forEach((row, r) =>
    [...row].forEach((c, k) => {
      const [, color] = LOOK[c] ?? [32, C64.black];
      const [cx, cy] = [x + k * cell, y + r * cell];
      if (c === "#") b += box(cx, cy, cell - 1, cell - 1, { fill: color });
      else {
        b += box(cx, cy, cell - 1, cell - 1, { fill: C64.black });
        if (c !== ".") b += text(cx + cell / 2, cy + cell * 0.78, c, { size: cell * 0.8, fill: color, anchor: "middle", weight: 700 });
      }
    }),
  );
  return b;
}

/** From a text file on the PC to the screen of the C64. */
function journey(t) {
  let b = "";
  const y0 = 118;
  // 1: the file on the PC.
  b += text(40, y0 - 18, t("1  levels/level1.txt on the PC", "1  levels/level1.txt auf dem PC"), { size: 12.5, weight: 600 });
  b += box(40, y0, 170, 132, { fill: "#11111a", stroke: UI.line, rx: 4 });
  b += text(52, y0 + 20, LEVELS[0].trimEnd(), { size: 12.5, mono: true, fill: UI.text, gap: 1.35 });
  b += text(40, y0 + 150, t(`${LEVELS[0].length} bytes: 6 rows of 12, each with \\n`, `${LEVELS[0].length} Bytes: 6 Zeilen zu 12, jede mit \\n`), { size: 11, fill: UI.quiet });
  b += arrow(220, y0 + 66, 268, y0 + 66, { stroke: UI.quiet });
  // 2: the disk.
  const dx = 280;
  b += text(dx, y0 - 18, t("2  the build makes a disk", "2  der Build macht eine Diskette"), { size: 12.5, weight: 600 });
  b += `<g transform="translate(${dx},${y0})">${box(0, 0, 132, 132, { fill: "#222", rx: 4 })}<circle cx="66" cy="66" r="18" fill="#444"/><circle cx="66" cy="66" r="7" fill="#111"/>${box(56, 96, 20, 30, { fill: "#555", rx: 3 })}${box(8, 8, 116, 30, { fill: "#e8e0c8", rx: 2 })}</g>`;
  b += text(dx + 66, y0 + 28, '"LEVELS"', { size: 12, anchor: "middle", mono: true, fill: "#222", weight: 700 });
  const dir = [["PRG", t("(the program)", "(das Programm)")], ["PRG", "level1"], ["PRG", "level2"], ["PRG", "level3"]];
  b += text(dx + 146, y0 + 14, t("its directory", "sein Inhaltsverzeichnis"), { size: 11, fill: UI.quiet });
  dir.forEach(([k, n], i) => (b += text(dx + 146, y0 + 34 + i * 18, i ? `"${n}"` : n, { size: i ? 12 : 11, mono: !!i, fill: i ? UI.warning : UI.quiet }) + text(dx + 246, y0 + 34 + i * 18, k, { size: 12, mono: true, fill: UI.quiet })));
  b += text(dx, y0 + 150, t("example.toml → Cargo.toml: the files for the disk", "example.toml → Cargo.toml: die Dateien für die Diskette"), { size: 11, fill: UI.quiet });
  b += text(dx + 146, y0 + 116, t("a data file: two bytes of\nan address, then the text", "eine Datendatei: zwei Bytes\neiner Adresse, dann der Text"), { size: 11, fill: UI.quiet });
  b += arrow(dx + 300, y0 + 66, dx + 348, y0 + 66, { stroke: UI.quiet });
  // 3: into the program.
  const px = 640;
  b += text(px, y0 - 18, t("3  file::load in the program", "3  file::load im Programm"), { size: 12.5, weight: 600 });
  b += code(px, y0, ["let mut level = [0u8; 200];", "let length = file::load(", "    name, &mut level);", `// Ok(${LEVELS[0].length})`].join("\n"), { size: 12 });
  b += text(px, y0 + 104, t(`level[..${LEVELS[0].length}]: the text again;\nthe address is left out`, `level[..${LEVELS[0].length}]: wieder der Text;\ndie Adresse bleibt weg`), { size: 11, fill: UI.quiet });
  b += arrow(px + 115, y0 + 140, px + 115, y0 + 178, { stroke: UI.quiet });
  // 4: the screen.
  const sy = y0 + 196;
  b += text(40, sy - 2, t("4  draw: each level 12 places wide, at columns 1, 14 and 27 of row 4", "4  draw: jedes Level 12 Plätze breit, bei den Spalten 1, 14 und 27 der Zeile 4"), { size: 12.5, weight: 600 });
  const cell = 17;
  b += box(40, sy + 10, 40 * cell + 16, 9 * cell + 16, { fill: C64.brown, rx: 3 });
  b += box(48, sy + 18, 40 * cell, 9 * cell, { fill: C64.black });
  LEVELS.forEach((l, n) => (b += level(48 + (1 + n * 13) * cell, sy + 18 + 1 * cell, l.trimEnd(), cell)));
  b += note(48 + 40 * cell + 34, sy + 10, 150, t(
    `Coins: ${COINS.join(" + ")} = ${COINS.reduce((a, c) => a + c, 0)}\n× 10 = ${SCORE} points`,
    `Münzen: ${COINS.join(" + ")} = ${COINS.reduce((a, c) => a + c, 0)}\n× 10 = ${SCORE} Punkte`,
  ), { color: UI.warning, size: 12 });
  return card(900, sy + 9 * cell + 50, t("A level's way from the PC to the screen", "Der Weg eines Levels vom PC auf den Bildschirm"), t("The levels are files on the disk, not part of the program.", "Die Level sind Dateien auf der Diskette, nicht Teil des Programms."), b);
}

/** The level's characters: from the text's bytes to screen codes and colours. */
function codes(t) {
  let b = "";
  const rows = [
    ["#", 35, 160, C64.brown, "Brown", t("a wall: a full square (a reversed space)", "eine Wand: ein volles Kästchen (ein invertiertes Leerzeichen)")],
    ["*", 42, 42, C64.yellow, "Yellow", t("a coin; counted", "eine Münze; wird gezählt")],
    ["@", 64, 0, C64.white, "White", t("where the player begins: screen code 0", "wo der Spieler beginnt: Bildschirmcode 0")],
    [".", 46, 32, C64.black, "Black", t("anything else: a space", "alles andere: ein Leerzeichen")],
    ["\\n", 10, "", null, "", t("the end of a row: x = 0, y + 1", "das Ende einer Zeile: x = 0, y + 1")],
  ];
  const x0 = 40, y0 = 104;
  const head = [t("in the file", "in der Datei"), t("byte", "Byte"), t("screen code", "Bildschirmcode"), t("colour", "Farbe"), ""];
  const cols = [0, 100, 170, 290, 420];
  head.forEach((h, i) => (b += text(x0 + cols[i], y0, h, { size: 11.5, fill: UI.quiet })));
  rows.forEach(([c, byte, scr, color, name, what], i) => {
    const y = y0 + 26 + i * 30;
    b += text(x0 + 10, y + 4, c, { size: 15, mono: true, weight: 700 });
    b += text(x0 + cols[1], y + 4, `${byte}  ${hex(byte, 2)}`, { size: 12, mono: true });
    b += text(x0 + cols[2], y + 4, String(scr), { size: 12, mono: true, fill: UI.warning });
    if (color) b += box(x0 + cols[3], y - 10, 18, 18, { fill: color, stroke: UI.line, rx: 2 }) + text(x0 + cols[3] + 26, y + 4, name, { size: 12, mono: true });
    b += text(x0 + cols[4], y + 4, what, { size: 12 });
  });
  b += note(x0, y0 + 186, 820, t(
    "A text file has the PC's character codes (ASCII), the screen memory has the C64's screen codes. Letters and signs such as *\nare the same in both, others are not: @ is 64 in ASCII but 0 on the screen. The program writes the screen code to $0400 + place\nand the colour to the colour RAM: mem::ram_write and color_ram::write.",
    "Eine Textdatei hat die Zeichencodes des PC (ASCII), der Bildschirmspeicher die Bildschirmcodes des C64. Buchstaben und Zeichen wie *\nsind in beiden gleich, andere nicht: @ ist 64 in ASCII, aber 0 auf dem Bildschirm. Das Programm schreibt den Bildschirmcode nach\n$0400 + Platz und die Farbe ins Farb-RAM: mem::ram_write und color_ram::write.",
  ), { color: UI.note, size: 12 });
  return card(900, y0 + 266, t("From the text's bytes to the screen", "Von den Bytes des Textes auf den Bildschirm"), t("What draw() does with each byte of a level.", "Was draw() mit jedem Byte eines Levels tut."), b);
}

/** The high score: two bytes on the disk, replaced. */
function score(t) {
  let b = "";
  const x0 = 40, y0 = 108;
  const [lo, hi] = [SCORE & 255, SCORE >> 8];
  b += text(x0, y0, t(`The score ${SCORE} as a u16: two bytes, the low one first (little endian)`, `Die Punkte ${SCORE} als u16: zwei Bytes, das niedrige zuerst (Little Endian)`), { size: 12.5, weight: 600 });
  b += rich(x0, y0 + 30, [[`${SCORE}`, UI.warning], [" = ", UI.quiet], [`${hi} × 256 + ${lo}`, UI.text], [" = ", UI.quiet], [hex(SCORE), UI.warning], ["   score.to_le_bytes() → ", UI.quiet], [`[${hex(lo, 2)}, ${hex(hi, 2)}]`, UI.good]], { size: 13, mono: true });
  // replace: three steps.
  const sy = y0 + 70;
  b += text(x0, sy, t('file::replace("best", &bytes): three steps', 'file::replace("best", &bytes): drei Schritte'), { size: 12.5, weight: 600 });
  const steps = [
    [t("1  look up", "1  nachsehen"), t("Is there a \"best\"? Is there room\nfor the new one (1 block of 254\nbytes), with the old one's blocks?", "Gibt es ein \"best\"? Ist Platz für\ndas neue (1 Block zu 254 Bytes),\nmit den Blöcken des alten?"), UI.note],
    [t("2  delete the old one", "2  das alte löschen"), t("A disk can't have two files with\nthe same name. Only if the new\none fits: else DiskFull, and the\nold one stays.", "Eine Diskette kann keine zwei\nDateien mit demselben Namen haben.\nNur wenn das neue passt: sonst\nDiskFull, und das alte bleibt."), UI.bad],
    [t("3  write the new one", "3  das neue schreiben"), t(`A PRG file: two bytes of an\naddress, then ${hex(lo, 2)} ${hex(hi, 2)}.`, `Eine PRG-Datei: zwei Bytes einer\nAdresse, dann ${hex(lo, 2)} ${hex(hi, 2)}.`), UI.good],
  ];
  steps.forEach(([title, what, color], i) => {
    const x = x0 + i * 280;
    b += box(x, sy + 14, 260, 108, { fill: UI.raised, stroke: color, rx: 4 });
    b += text(x + 12, sy + 36, title, { size: 12.5, weight: 600, fill: color });
    b += text(x + 12, sy + 58, what, { size: 11.5 });
    if (i < 2) b += arrow(x + 262, sy + 68, x + 278, sy + 68, { stroke: UI.quiet });
  });
  // The next start.
  const ny = sy + 150;
  b += text(x0, ny, t("The next start of the program", "Der nächste Start des Programms"), { size: 12.5, weight: 600 });
  b += rich(x0, ny + 28, [['file::load("best", &mut two)', UI.note], [" → ", UI.quiet], ["Ok(2)", UI.good], [", two = ", UI.quiet], [`[${hex(lo, 2)}, ${hex(hi, 2)}]`, UI.good], ["  →  u16::from_le_bytes(two) = ", UI.quiet], [`${SCORE}`, UI.warning]], { size: 12.5, mono: true });
  b += rich(x0, ny + 52, [[t("A new disk has no \"best\": ", "Eine neue Diskette hat kein \"best\": "), UI.text], ["Err(NotFound)", UI.bad], [t(", and the match takes 0.", ", und das match nimmt 0."), UI.text]], { size: 12.5 });
  b += note(x0, ny + 70, 820, t(
    "The drive's own \"save and replace\" (@:) isn't used: some 1541s destroy other files with it. Deleting first and writing then is\nsafe, but for a moment there is no high score on the disk: a program that is stopped right then loses it.",
    "Das eigene \"Speichern und Ersetzen\" des Laufwerks (@:) wird nicht benutzt: Manche 1541 zerstören damit andere Dateien. Erst\nlöschen und dann schreiben ist sicher, aber einen Moment lang gibt es keinen Highscore auf der Diskette: Ein Programm, das genau\ndann anhält, verliert ihn.",
  ), { color: UI.warning, size: 12 });
  return card(900, ny + 140, t("The high score on the disk", "Der Highscore auf der Diskette"), t("Saved as two bytes, replaced safely, read back at the next start.", "Als zwei Bytes gespeichert, sicher ersetzt, beim nächsten Start gelesen."), b);
}

export default { journey, codes, score };

// The drawings of examples/effects/rotozoomer: the program's tile, the walk through it from cell to cell, the
// screens it makes, and the two screens in turn. The cells follow docs/effects/rotozoomer.md: the texture point
// of row r, column c is the middle's (u, v) + (c - 20) × (du, dv) + (r - 9) × (-dv, du), in sixteenths of a
// texel, wrapping at 256. The routine keeps only high bytes on the way: it may differ by 2/16 of a texel.
import { arrow, box, C64, card, code, line, memory, note, rich, sine, text, UI } from "../diagram-kit.mjs";

const SINE = sine(128, 127);
const COLOURS = [C64.black, C64.blue, C64.lightBlue, C64.white];
/** The program's TILE: 1 and 2 in squares of 4 × 4 texels, 3 where the ring is. */
const TILE = Array.from({ length: 256 }, (_, i) => {
  const [u, v] = [i % 16, i >> 4];
  const [du, dv] = [2 * u - 15, 2 * v - 15];
  const d = du * du + dv * dv;
  return d >= 14 * 14 && d < 19 * 19 ? 3 : ((u >> 2) ^ (v >> 2)) & 1 ? 2 : 1;
});

/** Picture `angle` of the loop: its step, and the texture point and texel of each of the 18 × 40 cells. */
function picture(angle) {
  const step = (SINE[(2 * angle) & 255] >> 4) + 3;
  const sin = SINE[angle & 255] - 128, cos = SINE[(angle + 64) & 255] - 128;
  const du = (step * cos) / 127, dv = (step * sin) / 127;
  const at = (r, c) => {
    const u = (((angle + (c - 20) * du - (r - 9) * dv) % 256) + 256) % 256;
    const v = (((128 + (c - 20) * dv + (r - 9) * du) % 256) + 256) % 256;
    return { u, v, texel: TILE[16 * Math.floor(v / 16) + Math.floor(u / 16)] };
  };
  return { step, du, dv, at };
}

/** 18 rows of 40 cells, `s` units a cell. */
function screen(x, y, s, p) {
  let b = "";
  for (let r = 0; r < 18; r++) for (let c = 0; c < 40; c++) b += `<rect x="${x + c * s}" y="${y + r * s}" width="${s + 0.4}" height="${s + 0.4}" fill="${COLOURS[p.at(r, c).texel]}"/>`;
  return b + "\n";
}

/** The tile, the walk through it, the picture it makes; three more pictures. */
function walk(t) {
  let b = "";
  const A = 60, p = picture(A), tx = 40, ty = 112, ts = 16;
  // The tile, and the cells around the middle as points in it.
  b += text(tx, ty - 14, t("The tile: 16 × 16 texels", "Die Kachel: 16 × 16 Texel"), { size: 12.5, weight: 600 });
  TILE.forEach((v, i) => (b += box(tx + (i % 16) * ts, ty + (i >> 4) * ts, ts + 0.4, ts + 0.4, { fill: COLOURS[v] })));
  b += box(tx, ty, 16 * ts, 16 * ts, { fill: "none", stroke: UI.line });
  const pt = (r, c) => { const q = p.at(r, c); return [tx + (q.u / 16) * ts, ty + (q.v / 16) * ts]; };
  for (let r = 7; r <= 11; r++)
    for (let c = 17; c <= 23; c++) {
      const [x, y] = pt(r, c);
      b += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${r === 9 && c === 20 ? 4 : 2.4}" fill="${r === 9 && c === 20 ? UI.warning : "#000"}" stroke="#fff" stroke-width="1"/>`;
    }
  const [mx, my] = pt(9, 20), [rx, ry] = pt(9, 21), [dx, dy] = pt(10, 20);
  b += arrow(mx, my, rx, ry, { stroke: UI.warning, width: 2, head: 6 }) + arrow(mx, my, dx, dy, { stroke: UI.pink, width: 2, head: 6 });
  b += rich(tx, ty + 16 * ts + 22, [["→ ", UI.warning], [t("a cell to the right: ", "eine Zelle nach rechts: "), UI.text], ["(du, dv)", UI.warning]], { size: 12 });
  b += rich(tx, ty + 16 * ts + 40, [["→ ", UI.pink], [t("a row down: ", "eine Zeile nach unten: "), UI.text], ["(-dv, du)", UI.pink]], { size: 12 });
  b += text(tx, ty + 16 * ts + 58, t(`step ${p.step}: ${(p.step / 16).toFixed(2)} texels a cell`, `Schritt ${p.step}: ${(p.step / 16).toFixed(2).replace(".", ",")} Texel pro Zelle`), { size: 12, fill: UI.quiet });
  // The picture.
  const sx = 340, s = 15;
  b += text(sx, ty - 14, t(`Picture: angle ${A}, step ${p.step}, the middle at u ${A}, v 128`, `Bild: Winkel ${A}, Schritt ${p.step}, die Mitte bei u ${A}, v 128`), { size: 12.5, weight: 600 });
  b += screen(sx, ty, s, p);
  b += box(sx + 17 * s, ty + 7 * s, 7 * s, 5 * s, { fill: "none", stroke: "#fff", width: 1.5, dash: "4 3" });
  b += box(sx + 20 * s, ty + 9 * s, s, s, { fill: "none", stroke: UI.warning, width: 2.5 });
  b += text(sx, ty + 18 * s + 18, t("rows 3 to 20 of the screen; the dashed cells are the points in the tile", "Zeilen 3 bis 20 des Bildschirms; die gestrichelten Zellen sind die Punkte in der Kachel"), { size: 11.5, fill: UI.quiet });
  // Three more pictures: the zoom from 3 to 18.
  const ky = ty + 18 * s + 96, ks = 4.6;
  b += text(40, ky - 12, t("Three pictures of the loop", "Drei Bilder der Schleife"), { size: 12.5, weight: 600 });
  [100, 0, 30].forEach((a, i) => {
    const q = picture(a), x = 40 + i * (40 * ks + 40);
    b += screen(x, ky, ks, q);
    b += text(x, ky + 18 * ks + 16, t(`angle ${a}: step ${q.step}`, `Winkel ${a}: Schritt ${q.step}`), { size: 11.5, fill: UI.quiet });
  });
  b += rich(40, ky + 18 * ks + 46, [[t("Each cell: ", "Jede Zelle: "), UI.quiet], ["(u, v) = start(r) + c × (du, dv)", UI.note], [t(";  the texel ", ";  das Texel "), UI.quiet], ["(v & $F0) | (u >> 4)", UI.note]], { size: 12.5 });
  b += note(40, ky + 18 * ks + 62, 920, t(
    "A position is a byte: the high 4 bits the texel, the low 4 sixteenths of one. It wraps at 256 as the tile does at 16 texels: the tiles repeat without a\nsingle compare. du and dv are step × cos and step × sin of the angle (256 to a turn); small steps show the tile big, large ones small. The program makes\nthe step 3 to 18 from a sine, twice a turn, and moves the middle's u with the angle: the floor turns, swoops and slides.",
    "Eine Position ist ein Byte: die oberen 4 Bits das Texel, die unteren 4 Sechzehntel davon. Es geht bei 256 herum wie die Kachel bei 16 Texeln: Die Kacheln\nwiederholen sich ohne einen einzigen Vergleich. du und dv sind Schritt × cos und Schritt × sin des Winkels (256 für eine Drehung); kleine Schritte zeigen die\nKachel groß, große klein. Das Programm macht den Schritt 3 bis 18 aus einem Sinus, zweimal pro Drehung, und bewegt das u der Mitte mit dem Winkel: Der Boden\ndreht sich, stürzt heran und gleitet.",
  ), { color: UI.note, size: 12 });
  return card(1000, ky + 18 * ks + 152, t("A walk through the tile", "Ein Gang durch die Kachel"), t("The program's tile, the points its cells read, and the pictures they make; the routine may differ by 2/16 of a texel.", "Die Kachel des Programms, die Punkte, die seine Zellen lesen, und die Bilder daraus; die Routine kann um 2/16 Texel abweichen."), b);
}

/** The code of a cell, and the two screens in turn. */
function buffers(t) {
  let b = "";
  const y0 = 92;
  b += text(40, y0, t("A cell: 33 cycles, 23 bytes", "Eine Zelle: 33 Zyklen, 23 Bytes"), { size: 13, weight: 600 });
  b += code(40, y0 + 12, [
    "lda XU+c       ; 4  c × du",
    "adc ustart     ; 3",
    "tax            ; 2",
    "lda XV+c       ; 4  c × dv",
    "adc vstart     ; 3",
    "and #$f0       ; 2  " + t("v's texel row", "die Texelzeile von v"),
    "ora NIB,x      ; 4  u >> 4",
    "tax            ; 2",
    "lda TEX,x      ; 4  " + t("the texel", "das Texel"),
    "sta base+c,y   ; 5  " + t("the cell", "die Zelle"),
  ].join("\n"), { size: 12, asm: true });
  b += note(40, y0 + 216, 380, t(
    "Y = 40 × (row mod 6): one routine writes 6 rows,\nand a driver adds the row step, 60 cycles a row.\nThe two routines, one for each screen, live under\nthe BASIC ROM, at $A000 and $B000.",
    "Y = 40 × (Zeile mod 6): Eine Routine schreibt 6\nZeilen, und ein Treiber addiert den Zeilenschritt,\n60 Zyklen pro Zeile. Die zwei Routinen, eine für\njeden Bildschirm, wohnen unter dem BASIC-ROM, bei\n$A000 und $B000.",
  ), { color: UI.note, size: 12 });
  // Four pictures: the VIC shows one screen while the routine draws the other.
  const gx = 480, gy = y0 + 40, P = 19656, pw = 120, px = (c) => gx + (c / P) * pw, L = 251 * 63;
  b += text(gx, y0, t("Two screens in turn", "Zwei Bildschirme im Wechsel"), { size: 13, weight: 600 });
  for (let k = 0; k < 4; k++) {
    b += line(gx + k * pw, gy - 12, gx + k * pw, gy - 2, { stroke: UI.quiet });
    b += text(gx + k * pw + 4, gy - 4, `${t("picture", "Bild")} ${k + 1}`, { size: 11, fill: UI.quiet });
  }
  // What the VIC shows changes at line 251, when the program writes $D018.
  for (const [from, to, label, fill] of [[0, P + L, "A $8000", C64.blue], [P + L, 3 * P + L, "B $8400", C64.purple], [3 * P + L, 4 * P, "A", C64.blue]]) {
    b += box(px(from), gy, px(to) - px(from) - 2, 26, { fill, rx: 2 });
    b += text((px(from) + px(to)) / 2, gy + 17, label, { size: 11.5, anchor: "middle", fill: "#fff" });
  }
  b += text(gx - 8, gy + 17, t("VIC", "VIC"), { size: 11.5, anchor: "end", fill: UI.quiet });
  const draw = 29692;
  for (const [start, into] of [[L - P, "B"], [L + P, "A"]]) {
    const s = Math.max(start, 0), e = start + draw;
    b += box(px(s), gy + 36, px(e) - px(s), 26, { fill: UI.accent, rx: 2 });
    b += text((px(s) + px(e)) / 2, gy + 53, `${t("draw", "zeichnen")} ${into}`, { size: 11, anchor: "middle", fill: "#000", weight: 600 });
    b += box(px(e), gy + 36, px(start + 2 * P) - px(e), 26, { fill: UI.raised, stroke: UI.line, rx: 2 });
  }
  for (const k of [1, 3]) {
    const x = px(k * P + L);
    b += line(x, gy - 4, x, gy + 70, { stroke: UI.warning, width: 2 }) + text(x, gy + 84, "251", { size: 11, anchor: "middle", fill: UI.warning, mono: true });
  }
  b += rich(gx, gy + 110, [[t("draw: 29,692 cycles at most (PAL); ", "zeichnen: höchstens 29.692 Zyklen (PAL); "), UI.text], [t("a picture: 19,656", "ein Bild: 19.656"), UI.quiet]], { size: 12 });
  b += note(gx, gy + 124, 480, t(
    "18 × 40 cells at 33 cycles, the rows and columns, the steps: about one\npicture and a half. So the routine draws into the screen the VIC doesn't\nshow; at line 251 the program shows it with $D018 and draws into the\nother. Two pictures each, 25 a second; 30 on NTSC.",
    "18 × 40 Zellen zu 33 Zyklen, die Zeilen und Spalten, die Schritte: etwa\nanderthalb Bilder. Also zeichnet die Routine in den Bildschirm, den der VIC\nnicht zeigt; bei Zeile 251 zeigt das Programm ihn mit $D018 und zeichnet\nin den anderen. Je zwei Bilder, 25 pro Sekunde; 30 auf NTSC.",
  ), { color: UI.note, size: 12 });
  // The VIC's bank and the routines.
  const my = y0 + 366;
  b += text(40, my - 26, t("Memory: the VIC's bank 2 and the routines", "Speicher: die Bank 2 des VIC und die Routinen"), { size: 13, weight: 600 });
  b += memory(40, my, 920, [
    { from: 0x8000, to: 0x8400, color: C64.blue, text: "A", ink: "#fff" },
    { from: 0x8400, to: 0x8800, color: C64.purple, text: "B", ink: "#fff" },
    { from: 0x8800, to: 0x8820, color: UI.good, text: "" },
    { from: 0xa000, to: 0xb000, color: UI.accent, text: t("routine A", "Routine A") },
    { from: 0xb000, to: 0xc000, color: UI.pink, text: t("routine B", "Routine B") },
  ], { from: 0x8000, to: 0xc000, ticks: [0x8000, 0x8800, 0xa000, 0xb000, 0xc000 - 1] });
  b += text(40, my + 74, t("$8000 and $8400: screens A and B; $8800: the 4 characters, 32 bytes: $00, $55, $AA, $FF, solid blocks of colour 0 to 3", "$8000 und $8400: Bildschirme A und B; $8800: die 4 Zeichen, 32 Bytes: $00, $55, $AA, $FF, volle Blöcke der Farben 0 bis 3"), { size: 12, fill: UI.quiet });
  return card(1000, my + 98, t("Two screens, two routines", "Zwei Bildschirme, zwei Routinen"), t("The code of a cell after docs/effects/rotozoomer.md; four PAL pictures, from the SDK's measurements.", "Der Code einer Zelle nach docs/effects/rotozoomer.md; vier PAL-Bilder, nach den Messungen des SDK."), b);
}

export default { walk, buffers };

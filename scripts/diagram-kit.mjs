// The parts that the gallery's drawings are made of (scripts/diagrams.mjs writes them): colours, text, boxes, arrows,
// notes and code, in the IDE's look.

/** The C64's colours as VICE's PAL palette shows them, by their names in the SDK's `Color`. */
export const C64 = {
  black: "#000000", white: "#ffffff", red: "#68372b", cyan: "#70a4b2", purple: "#6f3d86", green: "#588d43", blue: "#352879", yellow: "#b8c76f",
  orange: "#6f4f25", brown: "#433900", lightRed: "#9a6759", darkGray: "#444444", gray: "#6c6c6c", lightGreen: "#9ad284", lightBlue: "#6c5eb5",
  lightGray: "#959595",
};
/** By their numbers, 0 to 15. */
export const PALETTE = Object.values(C64);
/** The IDE's own colours: the drawings look like the window around them. */
export const UI = {
  ground: "#16151f", card: "#1b1a24", raised: "#232230", hover: "#2e2c3f", line: "#3b3850", text: "#e8e6f2", quiet: "#a9a5c0",
  accent: "#9d90ee", note: "#6db3f2", good: "#4fd063", warning: "#fbb315", bad: "#f0706f", pink: "#e58bd0",
};
const SANS = "'Segoe UI', system-ui, -apple-system, Helvetica, Arial, sans-serif";
const MONO = "'Cascadia Mono', Consolas, Menlo, 'DejaVu Sans Mono', monospace";

export const esc = (s) => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const n = (v) => (Number.isInteger(v) ? String(v) : v.toFixed(2).replace(/\.?0+$/, ""));
const attrs = (o) =>
  Object.entries(o)
    .filter(([, v]) => v !== undefined && v !== null && v !== false)
    .map(([k, v]) => ` ${k}="${typeof v === "number" ? n(v) : esc(v)}"`)
    .join("");

/** A whole drawing: a dark card with a title, `body` on it. `css` may add animations; they stop for those who
 * asked their system for less motion. */
export function card(w, h, title, subtitle, body, css = "") {
  const head = (title ? text(20, 30, title, { size: 17, weight: 600 }) : "") + (subtitle ? text(20, 50, subtitle, { size: 12.5, fill: UI.quiet }) : "");
  const style = `text{font-family:${SANS};white-space:pre}.mono{font-family:${MONO}}${css}@media (prefers-reduced-motion:reduce){*{animation:none!important}.moving{display:none}}`;
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" xml:space="preserve" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}" role="img" aria-label="${esc(title)}">\n` +
    `<title>${esc(title)}</title>\n<style>${style}</style>\n` +
    `<rect width="${w}" height="${h}" rx="12" fill="${UI.card}" stroke="${UI.line}"/>\n${head}\n${body}</svg>\n`
  );
}

/** Text; `lines` with \n become lines below each other. `length`: one line stretched or squeezed to this width, as
 * the C64's characters are all as wide as their cell. */
export function text(x, y, s, o = {}) {
  const { size = 13, fill = UI.text, anchor, weight, mono, italic, cls, gap = 1.3, opacity, rotate, length } = o;
  const lines = String(s).split("\n");
  const classes = [mono && "mono", cls].filter(Boolean).join(" ") || undefined;
  const fit = length && lines.length === 1 ? { textLength: length, lengthAdjust: "spacingAndGlyphs" } : {};
  const a = attrs({ x, y, "font-size": size, fill, "text-anchor": anchor, "font-weight": weight, "font-style": italic && "italic", class: classes, opacity, transform: rotate && `rotate(${rotate} ${x} ${y})`, ...fit });
  if (lines.length === 1) return `<text${a}>${esc(s)}</text>\n`;
  return `<text${a}>${lines.map((l, i) => `<tspan${attrs({ x, dy: i ? size * gap : 0 })}>${esc(l || "\u00a0")}</tspan>`).join("")}</text>\n`;
}

/** Text with parts in other colours: [["plain "], ["blue", UI.note], ...]. */
export function rich(x, y, parts, o = {}) {
  const { size = 13, anchor, mono, weight } = o;
  const spans = parts.map(([s, fill, w]) => `<tspan${attrs({ fill: fill ?? UI.text, "font-weight": w })}>${esc(s)}</tspan>`).join("");
  return `<text${attrs({ x, y, "font-size": size, "text-anchor": anchor, class: mono ? "mono" : undefined, "font-weight": weight })}>${spans}</text>\n`;
}

export function box(x, y, w, h, o = {}) {
  const { fill = UI.raised, stroke, rx = 0, width, cls, opacity, dash } = o;
  return `<rect${attrs({ x, y, width: w, height: h, rx: rx || undefined, fill, stroke, "stroke-width": width, class: cls, opacity, "stroke-dasharray": dash })}/>\n`;
}

export function line(x1, y1, x2, y2, o = {}) {
  const { stroke = UI.line, width = 1, dash, cls, opacity } = o;
  return `<line${attrs({ x1, y1, x2, y2, stroke, "stroke-width": width, "stroke-dasharray": dash, class: cls, opacity })}/>\n`;
}

export function path(d, o = {}) {
  const { stroke = "none", fill = "none", width = 1, dash, cls, opacity, join: j } = o;
  return `<path${attrs({ d, stroke, fill, "stroke-width": width, "stroke-dasharray": dash, class: cls, opacity, "stroke-linejoin": j })}/>\n`;
}

/** A line with a head at its end. */
export function arrow(x1, y1, x2, y2, o = {}) {
  const { stroke = UI.quiet, width = 1.5, head = 7, dash } = o;
  const a = Math.atan2(y2 - y1, x2 - x1);
  const p = (d, s) => `${n(x2 - head * Math.cos(a + s * d))},${n(y2 - head * Math.sin(a + s * d))}`;
  const bx = x2 - head * 0.8 * Math.cos(a);
  const by = y2 - head * 0.8 * Math.sin(a);
  return line(x1, y1, bx, by, { stroke, width, dash }) + `<polygon points="${n(x2)},${n(y2)} ${p(0.45, 1)} ${p(0.45, -1)}" fill="${stroke}"/>\n`;
}

/** A bracket along the right side of [y1, y2] at x, its label beside it. */
export function bracket(x, y1, y2, label, o = {}) {
  const { stroke = UI.quiet, size = 12, fill = UI.quiet, left = false, mono } = o;
  const d = left ? -6 : 6;
  return path(`M${n(x)},${n(y1)} h${d} V${n(y2)} h${-d}`, { stroke, width: 1.2 }) + text(x + d + (left ? -6 : 6), (y1 + y2) / 2 + size * 0.35, label, { size, fill, anchor: left ? "end" : undefined, mono });
}

/** A rounded label with a coloured edge: a note beside a drawing. */
export function note(x, y, w, lines, o = {}) {
  const { color = UI.note, size = 12.5, h } = o;
  const rows = String(lines).split("\n");
  const height = h ?? rows.length * size * 1.35 + 14;
  return box(x, y, w, height, { fill: UI.raised, rx: 6 }) + box(x, y, 3, height, { fill: color }) + text(x + 12, y + size + 5, lines, { size, fill: UI.text });
}

/** A few lines of code, in the editor's colours as far as words go: Rust, or 6502 assembly with `asm`. */
export function code(x, y, lines, o = {}) {
  const { size = 12.5, w, pad = 10, asm = false } = o;
  const rows = lines.split("\n");
  const width = w ?? Math.max(...rows.map((r) => r.length)) * size * 0.6 + pad * 2;
  const height = rows.length * size * 1.45 + pad * 1.4;
  const colour = (row) => {
    const out = [];
    const re = asm
      ? /(;.*$)|(\.\.\.)|^\s*([a-z]{3})\b|(#?[%$][0-9A-Fa-f]+|#?\b\d+\b)|([A-Z][A-Za-z0-9_]*)|(\b[a-z_.][a-z0-9_]*(?=:))|(\$[0-9A-Fa-f]+)/g
      : /(\/\/.*$)|("[^"]*")|\b(fn|let|mut|const|static|loop|for|in|if|else|use|pub|as|return|while|match)\b|\b(\d[\d_]*|0x[0-9a-fA-F_]+)\b|([A-Z][A-Za-z0-9_]*)|([a-z_][a-z0-9_]*)(?=\s*[(!])|(\$[0-9A-Fa-f]+)/g;
    let at = 0;
    for (const m of row.matchAll(re)) {
      if (m.index > at) out.push([row.slice(at, m.index), "#d4d4d4"]);
      const c = m[1] ? "#6a9955" : m[2] ? "#ce9178" : m[3] ? "#569cd6" : m[4] || m[7] ? "#b5cea8" : m[5] ? "#4ec9b0" : "#dcdcaa";
      out.push([m[0], c]);
      at = m.index + m[0].length;
    }
    if (at < row.length) out.push([row.slice(at), "#d4d4d4"]);
    return out;
  };
  return (
    box(x, y, width, height, { fill: "#14131b", stroke: UI.line, rx: 6 }) +
    rows.map((r, i) => rich(x + pad, y + pad + size + i * size * 1.45 - 2, colour(r), { size, mono: true })).join("")
  );
}

/** A tick mark with a number on a vertical ruler. */
export function tick(x, y, label, o = {}) {
  const { size = 11.5, fill = UI.quiet, len = 6, left = true } = o;
  return line(x, y, x + (left ? -len : len), y, { stroke: fill }) + text(x + (left ? -len - 4 : len + 4), y + size * 0.35, label, { size, fill, anchor: left ? "end" : undefined, mono: true });
}

/** Keyframes that jump through `values` of one property, one step each, as CSS. */
export function steps(name, values, prop = "transform") {
  const k = values.map((v, i) => `${n((i * 100) / values.length)}%{${prop}:${v}}`).join("");
  return `@keyframes ${name}{${k}100%{${prop}:${values[0]}}}`;
}

/** The SDK's `fx::sine(middle, amplitude)`: 256 steps of middle + amplitude × sin(a × 360° / 256), rounded. */
export const sine = (middle, amplitude) => Array.from({ length: 256 }, (_, a) => Math.round(middle + amplitude * Math.sin((a * 2 * Math.PI) / 256)));

/** A number as the C64's books write it: $0400. */
export const hex = (v, digits = 4) => `$${v.toString(16).toUpperCase().padStart(digits, "0")}`;

/** The text screen: 40 columns, 25 rows, inside its border. `marks` are places to colour:
 * { c, r, w, h, fill, text, color }; `labels` numbers the columns and rows. Gives the SVG and where a place is. */
export function screen(x, y, o = {}) {
  const { cell = 10, border = C64.lightBlue, background = C64.blue, marks = [], labels = true, frame = 16, grid = true } = o;
  const at = (c, r) => [x + c * cell, y + r * cell];
  let b = box(x - frame, y - frame, 40 * cell + 2 * frame, 25 * cell + 2 * frame, { fill: border, rx: 3 }) + box(x, y, 40 * cell, 25 * cell, { fill: background });
  if (grid) {
    let d = "";
    for (let c = 1; c < 40; c++) d += `M${x + c * cell},${y}v${25 * cell}`;
    for (let r = 1; r < 25; r++) d += `M${x},${y + r * cell}h${40 * cell}`;
    b += path(d, { stroke: "#ffffff", width: 0.5, opacity: 0.09 });
  }
  for (const m of marks) {
    const [mx, my] = at(m.c, m.r);
    if (m.fill) b += box(mx, my, (m.w ?? 1) * cell, (m.h ?? 1) * cell, { fill: m.fill, stroke: m.stroke, width: m.stroke ? 2 : undefined });
    if (m.text) for (const [i, ch] of [...m.text].entries()) b += text(mx + i * cell + cell / 2, my + cell * 0.84, ch, { size: cell * 1.05, fill: m.color ?? C64.white, mono: true, anchor: "middle", weight: 600 });
  }
  if (labels) {
    for (const c of [0, 10, 20, 30, 39]) b += text(x + c * cell + cell / 2, y - frame - 6, c, { size: 10, fill: UI.quiet, anchor: "middle", mono: true });
    for (const r of [0, 5, 10, 15, 20, 24]) b += text(x - frame - 6, y + r * cell + cell * 0.8, r, { size: 10, fill: UI.quiet, anchor: "end", mono: true });
  }
  return b;
}

/** A strip of memory from `from` to `to` (exclusive), `w` wide: regions { from, to, label, color, text }, and
 * addresses below it. */
export function memory(x, y, w, regions, o = {}) {
  const { from = 0, to = 0x10000, h = 34, ticks = [], size = 11.5, labels = "below" } = o;
  const sx = (a) => x + ((a - from) / (to - from)) * w;
  let b = box(x, y, w, h, { fill: UI.raised, stroke: UI.line, rx: 3 });
  for (const r of regions) {
    const rx = sx(r.from), rw = Math.max(sx(r.to) - sx(r.from), 1.5);
    b += box(rx, y, rw, h, { fill: r.color ?? UI.accent, opacity: r.opacity });
    if (r.text) b += text(rx + rw / 2, y + h / 2 + 4, r.text, { size: 11, anchor: "middle", fill: r.ink ?? "#000", weight: 600 });
  }
  for (const a of ticks) {
    b += line(sx(a), y + h, sx(a), y + h + 5, { stroke: UI.quiet });
    b += text(sx(a), y + h + 17, hex(a), { size, fill: UI.quiet, anchor: "middle", mono: true });
  }
  return b;
}

/** A register's 8 bits, 7 on the left: fields { from, to, label, color } (bit numbers, from >= to). */
export function bits(x, y, name, fields, o = {}) {
  const { w = 34, h = 30, values } = o;
  let b = text(x, y - 10, name, { size: 12.5, mono: true, fill: UI.text, weight: 600 });
  for (let i = 0; i < 8; i++) {
    const bit = 7 - i;
    const f = fields.find((f) => f.from >= bit && f.to <= bit);
    b += box(x + i * w, y, w - 2, h, { fill: f?.color ?? UI.raised, rx: 3, opacity: f ? 0.9 : 1 });
    b += text(x + i * w + (w - 2) / 2, y + h / 2 + 5, values ? values[i] : bit, { size: 12, anchor: "middle", mono: true, fill: f ? "#000" : UI.quiet });
  }
  for (const f of fields) {
    const x1 = x + (7 - f.from) * w, x2 = x + (8 - f.to) * w - 2;
    b += path(`M${x1},${y + h + 6} v5 H${x2} v-5`, { stroke: f.color, width: 1.2 });
    b += text((x1 + x2) / 2, y + h + 26, f.label, { size: 11.5, anchor: "middle", fill: UI.text });
  }
  return b;
}

/** The picture line by line, top to bottom, beside a ruler of lines with labels: the drawing that the raster
 * effects share. `regions`: { from, to, border, background } in lines; `paint(y, sx, s)` draws more on the
 * picture (y of a line, x of a dot from the picture's left edge, the height of a line); `marks`: { line,
 * parts: [[text, colour]...] } or { line, text }; `brackets`: { from, to, label }. Gives the SVG, the CSS of the
 * beam, and the height used. */
export function picture({ top = 78, s = 1.3, x0 = 40, w = 300, from = 0, to = 312, regions = [], paint = () => "", marks = [], brackets = [], ticks = [], beam = true, labelX }) {
  const y = (l) => top + (l - from) * s;
  const sx = (dot) => x0 + (dot * w) / 384;
  let b = "";
  if (from < 16) {
    b += box(x0, y(from), w, (16 - from) * s, { fill: "#0c0b11" });
  }
  for (const r of regions) {
    const a = Math.max(r.from, from, 16), z = Math.min(r.to, to);
    if (z <= a) continue;
    b += box(x0, y(a), w, (z - a) * s, { fill: r.border });
    const sa = Math.max(a, 51), sz = Math.min(z, 251);
    if (sz > sa && r.background) b += box(sx(32), y(sa), sx(352) - sx(32), (sz - sa) * s, { fill: r.background });
  }
  b += box(sx(32), y(Math.max(51, from)), sx(352) - sx(32), (Math.min(251, to) - Math.max(51, from)) * s, { fill: "none", stroke: "#ffffff55", dash: "3 3" });
  b += paint(y, sx, s);
  if (beam) b += `<g class="moving beam">${line(x0 - 6, 0, x0 + w + 6, 0, { stroke: "#fff", width: 1.5 })}${box(x0 - 6, -6, w + 12, 6, { fill: "#ffffff", opacity: 0.14 })}</g>\n`;
  const rx = x0 + w + 46;
  b += line(rx, y(from), rx, y(to), { stroke: UI.line });
  const numbers = new Set([...ticks, ...marks.map((m) => m.line), ...brackets.flatMap((k) => [k.from, k.to])]);
  for (const l of numbers) b += tick(rx, y(l), l);
  const lx = labelX ?? rx + 16;
  for (const m of marks) {
    const ly = y(m.at ?? m.line) + 4;
    if (m.at !== undefined) b += path(`M${rx + 4},${y(m.line)} L${lx - 4},${ly - 4}`, { stroke: UI.line });
    b += m.parts ? rich(lx, ly, m.parts, { size: 12.5 }) : text(lx, ly, m.text, { size: 12.5, fill: m.color ?? UI.text });
  }
  for (const k of brackets) b += bracket(rx + 2, y(k.from), y(k.to), k.label, { size: 12 });
  const css = beam ? `.beam{animation:beam 4s linear infinite}@keyframes beam{from{transform:translateY(${y(Math.max(from, 0))}px)}to{transform:translateY(${y(to)}px)}}` : "";
  return { body: b, css, bottom: y(to), y, sx };
}

/** A line of the picture as 63 cycles of the processor, cycle 0 on the left: for drawings of timing. */
export function cycles(x, y, w, o = {}) {
  const { h = 26, marks = [], label = true, bad = false } = o;
  const cx = (c) => x + (c / 63) * w;
  let b = box(x, y, w, h, { fill: UI.raised, stroke: UI.line, rx: 3 });
  if (bad) b += box(cx(12), y, cx(55) - cx(12), h, { fill: UI.bad, opacity: 0.35 });
  for (let c = 0; c <= 63; c += 9) b += line(cx(c), y + h, cx(c), y + h + 4, { stroke: UI.quiet }) + (label ? text(cx(c), y + h + 15, c, { size: 10, fill: UI.quiet, anchor: "middle", mono: true }) : "");
  for (const m of marks) b += box(cx(m.from), y + 3, Math.max(cx(m.to) - cx(m.from), 2), h - 6, { fill: m.color ?? UI.accent, rx: 2 }) + (m.text ? text(cx(m.from) + 3, y + h / 2 + 4, m.text, { size: 10.5, fill: "#000", weight: 600 }) : "");
  return b;
}

/** A `*.tiles.ron` of the map editor: characters (rows of `.` and `#`), their flags, tiles, maps with their
 * objects, the background. Only what the drawings need, and only hires characters. */
export function tilesFile(source) {
  const lower = (s) => s[0].toLowerCase() + s.slice(1);
  const chars = [...source.matchAll(/\(dots: \[([^\]]*)\](?:, flags: \[([^\]]*)\])?/g)].map((m) => ({
    rows: [...m[1].matchAll(/"([.#]{8})"/g)].map((r) => r[1]),
    flags: m[2] ? [...m[2].matchAll(/"(\w+)"/g)].map((f) => f[1]) : [],
  }));
  const tiles = [...source.matchAll(/\(name: "(\w+)", characters: \[([\d, ]+)\], colors: \[(\w+)\]\)/g)].map((m) => ({
    name: m[1],
    chars: m[2].split(",").map(Number),
    color: C64[lower(m[3])],
  }));
  const maps = [...source.matchAll(/name: "(\w+)",\s*rows: \[([\s\S]*?)\],\s*(?:objects: \[([\s\S]*?)\],)?/g)].map((m) => ({
    name: m[1],
    rows: [...m[2].matchAll(/"([0-9A-F ]+)"/g)].map((r) => r[1].trim().split(" ").map((h) => parseInt(h, 16))),
    objects: m[3] ? [...m[3].matchAll(/kind: "(\w+)", x: (\d+), y: (\d+)(?:, values: \{([^}]*)\})?/g)].map((o) => ({ kind: o[1], x: Number(o[2]), y: Number(o[3]), values: Object.fromEntries([...(o[4] ?? "").matchAll(/"(\w+)": (\d+)/g)].map((v) => [v[1], Number(v[2])])) })) : [],
  }));
  return { chars, tiles, maps, background: C64[lower(/background: (\w+)/.exec(source)[1])] };
}

/** The characters as shapes to `<use>`: one path each, of its dots, with the id `${prefix}${n}`. */
export function charDefs(chars, prefix = "c") {
  let d = "<defs>";
  chars.forEach((c, n) => {
    let p = "";
    c.rows.forEach((r, y) => {
      for (let x = 0; x < 8; x++) {
        if (r[x] !== "#") continue;
        let e = x;
        while (e < 8 && r[e] === "#") e++;
        p += `M${x},${y}h${e - x}v1h${x - e}z`;
        x = e;
      }
    });
    d += `<path id="${prefix}${n}" d="${p || "M0,0"}"/>`;
  });
  return d + "</defs>\n";
}

/** Tile `n` at (x, y) in dots: its four characters in its colour. */
export function tileAt(file, n, x, y, prefix = "c") {
  const t = file.tiles[n];
  return t.chars.map((c, i) => (file.chars[c].rows.some((r) => r.includes("#")) ? `<use href="#${prefix}${c}" x="${x + (i % 2) * 8}" y="${y + Math.floor(i / 2) * 8}" fill="${t.color}"/>` : "")).join("");
}

/** Part of a map, `columns` × `rows` tiles from (c0, r0), drawn at (x, y) with `scale` pixels per dot. */
export function mapPart(file, map, x, y, c0, r0, columns, rows, scale, prefix = "c") {
  let b = `<g transform="translate(${x},${y}) scale(${scale})">` + box(0, 0, columns * 16, rows * 16, { fill: file.background });
  for (let r = 0; r < rows; r++) for (let c = 0; c < columns; c++) b += tileAt(file, map.rows[r0 + r][c0 + c], c * 16, r * 16, prefix);
  return b + "</g>\n";
}

/** The flags of the character at a dot of the map, as the generated `flags_at` finds them. */
export function flagsAt(file, map, x, y) {
  const [w, h] = [map.rows[0].length * 16, map.rows.length * 16];
  [x, y] = [Math.min(x, w - 1), Math.min(y, h - 1)];
  const tile = file.tiles[map.rows[y >> 4][x >> 4]];
  return file.chars[tile.chars[((x >> 3) & 1) | (((y >> 3) & 1) << 1)]].flags;
}

/** The SDK's `ui::Desk` in small, as the C64 shows it: 320 × 200 dots inside a light grey border, `s` pixels a dot.
 * `name` at the right of the bar, `menus` (titles) at its left, the window (always the same place: from dot 8, line
 * 22, 296 dots wide, 170 lines high) with `title`, and `rows`: [row, x, text] with 11 lines a row. `open`: a menu that
 * is open, { at: its title's number, entries: [[text, key]], chosen }. Gives the SVG and where a dot is. */
export function desk(x, y, s, o = {}) {
  const { name = "", menus = [], title = "", rows = [], open, frame = 10 } = o;
  const X = (d) => x + d * s, Y = (l) => y + l * s;
  let b = box(x - frame, y - frame, 320 * s + 2 * frame, 200 * s + 2 * frame, { fill: C64.lightGray, rx: 3 });
  // The desk: grey dots on white, seen from afar as light grey.
  b += box(x, y, 320 * s, 200 * s, { fill: "#d8d8d8" });
  // The bar.
  b += box(x, y, 320 * s, 12 * s, { fill: C64.white }) + line(x, Y(12), X(320), Y(12), { stroke: "#000", width: s * 0.8 });
  const size = 8.5 * s;
  let mx = 8;
  const titles = [];
  for (const m of menus) {
    titles.push(mx);
    b += text(X(mx), Y(9.5), m, { size, fill: "#000" });
    mx += m.length * 6 + 14;
  }
  b += text(X(312), Y(9.5), name, { size, fill: "#000", anchor: "end" });
  // The window, its shadow and its striped title bar.
  b += box(X(12), Y(26), 296 * s, 170 * s, { fill: "#000" }) + box(X(8), Y(22), 296 * s, 170 * s, { fill: C64.white, stroke: "#000", width: s });
  for (let l = 24; l < 32; l += 2) b += line(X(10), Y(l), X(302), Y(l), { stroke: "#000", width: s * 0.6 });
  if (title) {
    const w = title.length * 5.4 + 12;
    b += box(X(156 - w / 2), Y(23), w * s, 9 * s, { fill: C64.white }) + text(X(156), Y(30.5), title, { size: 8 * s, fill: "#000", anchor: "middle" });
  }
  b += line(X(8), Y(33), X(304), Y(33), { stroke: "#000", width: s * 0.8 });
  for (const [row, dx, t] of rows) b += text(X(8 + dx), Y(36 + row * 11 + 8.5), t, { size: 8 * s, fill: "#000" });
  if (open) {
    const ox = titles[open.at] ?? 8;
    const w = Math.max(...open.entries.map(([t, k]) => t.length * 5.6 + (k ? 30 : 10)));
    b += box(X(ox - 4), Y(1), (open.title?.length ?? 5) * 6 + 8, 11 * s, { fill: "#000" }) + text(X(ox), Y(9.5), open.title ?? menus[open.at], { size, fill: C64.white });
    b += box(X(ox - 4), Y(12), w * s, open.entries.length * 11 * s + 2 * s, { fill: C64.white, stroke: "#000", width: s });
    open.entries.forEach(([t, k], i) => {
      const ey = Y(13 + i * 11);
      if (i === open.chosen) b += box(X(ox - 3), ey, (w - 2) * s, 10 * s, { fill: "#000" });
      const ink = i === open.chosen ? C64.white : "#000";
      b += text(X(ox), ey + 8 * s, t, { size: 8 * s, fill: ink }) + (k ? text(X(ox - 8 + w), ey + 8 * s, k, { size: 8 * s, fill: ink, anchor: "end" }) : "");
    });
  }
  return { body: b, X, Y };
}

/** The SDK's `ui::Terminal` in small: 40 columns × 25 rows of 8 × 8 dots, `s` pixels a dot. `cells`: [row, column,
 * text, colour] on the whole screen; `bar` (the menus' titles), `name`, `title` of the panel, and `keys` for the key
 * bar are drawn where the terminal draws them. Gives the SVG and where a character is. */
export function terminal(x, y, s, o = {}) {
  const { bar = [], name = "", title = "", cells = [], keys = "", command = true, frame = 10, columns = 40 } = o;
  const cw = (320 / columns) * s, ch = 8 * s;
  const at = (r, c) => [x + c * cw, y + r * ch];
  let b = box(x - frame, y - frame, 320 * s + 2 * frame, 200 * s + 2 * frame, { fill: C64.black, rx: 3 }) + box(x, y, 320 * s, 200 * s, { fill: C64.black });
  const put = (r, c, t, color, o2 = {}) => {
    const [cx, cy] = at(r, c);
    return text(cx, cy + ch * 0.82, t, { size: ch * 1.02, fill: color, mono: true, length: t.length * cw, ...o2, cls: undefined });
  };
  let bx = 1;
  for (const m of bar) {
    b += put(0, bx, m, C64.white, { weight: 600 });
    bx += m.length + 2;
  }
  b += put(0, columns - name.length - 1, name, C64.white, { weight: 600 });
  b += put(1, 0, "-".repeat(columns), C64.blue);
  // Theme::TERMINAL's colours: the title light blue, text white, labels cyan, fields light red, the keys light blue.
  if (title) b += put(2, Math.floor((columns - title.length) / 2), title, C64.lightBlue);
  for (const [r, c, t, color] of cells) b += put(r, c, t, color ?? C64.white);
  if (command) b += put(23, 0, "Command ===>", C64.cyan) + box(...at(23, 13), cw, ch, { fill: C64.lightRed }) + line(at(23, 14)[0], at(24, 0)[1] - 1, x + 320 * s, at(24, 0)[1] - 1, { stroke: C64.lightRed, width: 1 });
  if (keys) b += put(24, 0, keys, C64.lightBlue);
  return { body: b, at, cw, ch };
}

// The drawings of the gallery's READMEs: each example's are described in scripts/diagrams/<example>.mjs, once for
// both languages, and written as SVG into examples/<group>/<example>/pictures/, the German ones with words into
// pictures/de/. `node scripts/diagrams.mjs` writes them; `--check` only says which differ (CI runs it).
//
// A drawing is a function of `t(english, german)` that gives the SVG; scripts/diagram-kit.mjs has the parts.
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

function examples() {
  const found = {};
  for (const group of ["basics", "effects", "ui"]) for (const name of readdirSync(join(root, "examples", group))) found[name] = join(root, "examples", group, name);
  return found;
}

async function main() {
  const check = process.argv.includes("--check");
  const only = process.argv.slice(2).filter((a) => !a.startsWith("--"));
  const specs = join(root, "scripts", "diagrams");
  const folders = examples();
  const wrong = [];
  for (const file of readdirSync(specs).filter((f) => f.endsWith(".mjs")).sort()) {
    const name = file.replace(/\.mjs$/, "");
    if (only.length && !only.includes(name)) continue;
    const folder = folders[name];
    if (!folder) throw new Error(`scripts/diagrams/${file}: there is no example ${name}`);
    const drawings = (await import(pathToFileURL(join(specs, file)).href)).default;
    const want = new Map();
    for (const [picture, draw] of Object.entries(drawings)) {
      const en = draw((e) => e);
      const de = draw((e, d) => d ?? e);
      want.set(`pictures/${picture}.svg`, en);
      if (de !== en) want.set(`pictures/de/${picture}.svg`, de);
    }
    // What is there and isn't wanted any more goes.
    const have = [];
    for (const sub of ["pictures", "pictures/de"]) {
      const dir = join(folder, sub);
      if (existsSync(dir)) for (const f of readdirSync(dir).filter((f) => f.endsWith(".svg"))) have.push(`${sub}/${f}`);
    }
    for (const [rel, svg] of want) {
      const at = join(folder, rel);
      if (existsSync(at) && readFileSync(at, "utf8") === svg) continue;
      if (check) wrong.push(`${name}/${rel}`);
      else {
        mkdirSync(dirname(at), { recursive: true });
        writeFileSync(at, svg);
        console.log(`wrote ${name}/${rel}`);
      }
    }
    for (const rel of have.filter((h) => !want.has(h))) {
      if (check) wrong.push(`${name}/${rel} (not drawn any more)`);
      else {
        rmSync(join(folder, rel));
        console.log(`removed ${name}/${rel}`);
      }
    }
  }
  if (wrong.length) {
    console.log(`These drawings aren't as scripts/diagrams draws them; run node scripts/diagrams.mjs:\n${wrong.join("\n")}`);
    process.exit(1);
  }
}

await main();

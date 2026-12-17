// The window's texts in English and German, so that the end-to-end test can run in either (CC_LANGUAGE=de).
// From the window's own tables (lib/strings.ts and strings.de.ts) and the Rust side's (each de.toml):
// an English text gives the German one at the same place.
//
// `node e2e/words.mjs` checks run.mjs: each tr("…") must have exactly one German text.
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import ts from "typescript";

const app = resolve(import.meta.dirname, "..");
const root = resolve(app, "..");

/** `&` before a menu's underlined letter isn't shown. */
const shown = (s) => s.replace(/&(?=\S)/g, "");

/** The window's tables, `{ en, de }`: TypeScript without types, in a folder of its own. */
export async function windowTexts() {
  const dir = mkdtempSync(join(tmpdir(), "ccwords-"));
  try {
    for (const name of ["strings", "strings.de"]) {
      const source = readFileSync(join(app, "src/lib", `${name}.ts`), "utf8");
      const js = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } }).outputText;
      writeFileSync(join(dir, `${name}.mjs`), js.replace(/from "\.\/strings(\.de)?"/g, (_, de) => `from "./strings${de ?? ""}.mjs"`));
    }
    const strings = await import(pathToFileURL(join(dir, "strings.mjs")).href);
    const en = { ...strings.t };
    strings.chooseLanguage("de", "de");
    const de = { ...strings.t };
    strings.chooseLanguage("en", "en");
    return { en, de };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

/** English → each German text that it stands for. */
async function table() {
  const words = new Map();
  const add = (en, de) => {
    if (typeof en !== "string" || typeof de !== "string") return;
    en = shown(en);
    de = shown(de);
    if (!words.has(en)) words.set(en, new Set());
    words.get(en).add(de);
    // A menu's entry is named without its "…".
    if (en.endsWith("…") && de.endsWith("…")) add(en.slice(0, -1), de.slice(0, -1));
  };
  const walk = (en, de) => {
    if (typeof en === "string") add(en, de);
    else if (Array.isArray(en)) en.forEach((e, i) => walk(e, de?.[i]));
    else if (en && typeof en === "object") for (const k of Object.keys(en)) walk(en[k], de?.[k]);
  };
  const { en, de } = await windowTexts();
  walk(en, de);
  // The Rust side's: `"English" = "German"`, a line each.
  const tables = [join(app, "src-tauri/de.toml"), join(root, "toolhost/de.toml")];
  for (const c of readdirSync(join(root, "crates"))) if (existsSync(join(root, "crates", c, "de.toml"))) tables.push(join(root, "crates", c, "de.toml"));
  for (const file of tables)
    for (const line of readFileSync(file, "utf8").split("\n")) {
      const m = /^("(?:[^"\\]|\\.)*")\s*=\s*("(?:[^"\\]|\\.)*")\s*$/.exec(line.trim());
      if (m) add(JSON.parse(m[1]), JSON.parse(m[2]));
    }
  return words;
}

/** `tr(english)`: the text in the test's language. A text that stands for more than one German text names its
 *  German itself: `tr("Stop", "Anhalten")`. `S` is the window's table in the test's language, for the texts
 *  that functions make: `S.toStage("SHIP")`. */
export async function language(german) {
  const words = german ? await table() : new Map();
  const { en, de } = await windowTexts();
  const S = german ? de : en;
  const tr = (en, de) => {
    if (!german) return en;
    if (de !== undefined) return de;
    const all = [...(words.get(en) ?? [])];
    if (all.length !== 1) throw new Error(all.length ? `"${en}" is in German ${all.map((d) => `"${d}"`).join(" or ")}: name it` : `"${en}" has no German`);
    return all[0];
  };
  return { tr, S };
}

// Checks every tr("…") of run.mjs without starting anything.
if (process.argv[1] && resolve(process.argv[1]) === resolve(import.meta.filename)) {
  const words = await table();
  const run = readFileSync(join(import.meta.dirname, "run.mjs"), "utf8");
  const wrong = [];
  for (const m of run.matchAll(/\btr\(("(?:[^"\\]|\\.)*")\)/g)) {
    const en = JSON.parse(m[1]);
    const all = [...(words.get(en) ?? [])];
    if (all.length !== 1) wrong.push(all.length ? `${en} → ${all.join(" | ")}` : `${en}: no German`);
  }
  // Only a text written out can be checked here.
  for (const m of run.matchAll(/\btr\((?!")[^)]*\)/g)) wrong.push(`${m[0]}: write the text itself`);
  console.log(wrong.length ? [...new Set(wrong)].join("\n") : `every tr() has its German (${words.size} texts known)`);
  process.exitCode = wrong.length ? 1 : 0;
}

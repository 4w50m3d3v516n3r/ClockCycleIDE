// Drives the real IDE: the real window, compiler and VICE. Needs what a user needs, so it
// runs only on request: scripts/check.ps1 -All
//
// CC_APP: the program. CC_MCP: the MCP server. CC_SDK: the SDK. CC_VICE: VICE 3.10. CC_SHOTS: a folder for pictures.
// CC_LANGUAGE=de: in German.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync, existsSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";
import { language } from "./words.mjs";

const root = resolve(import.meta.dirname, "../..");
const APP = process.env.CC_APP ?? join(root, "target/release/clockcycle-ide.exe");
const MCP = process.env.CC_MCP ?? join(root, "target/release/cc-mcp.exe");
const SDK = process.env.CC_SDK ?? resolve(root, "../c64power/c64-rs");
// People choose the whole folder of VICE, not `bin` in it.
const VICE = process.env.CC_VICE && (basename(process.env.CC_VICE) === "bin" ? dirname(process.env.CC_VICE) : process.env.CC_VICE);
const SHOTS = process.env.CC_SHOTS;
// CC_LANGUAGE=de: the whole test in German, the window and the Rust side. Its pictures are the German manual's.
const GERMAN = process.env.CC_LANGUAGE === "de";
const { tr, S } = await language(GERMAN);
/** A pattern in the test's language. */
const re = (en, de) => (GERMAN ? de : en);
/** The settings' language: German in a German test, else as Windows. */
const LANGUAGE = GERMAN ? "de" : undefined;
/** The underlined letter of a menu or its entry: the one after `&`. */
const letter = (label) => /&(\S)/.exec(label)[1].toLowerCase();
const dir = mkdtempSync(join(tmpdir(), "ccide-"));
const config = join(dir, "config");
const projects = join(dir, "projects");
// The lessons' own copy: a proposal is accepted there.
const courses = join(dir, "courses");
mkdirSync(config);
mkdirSync(projects);
cpSync(join(root, "courses"), courses, { recursive: true, filter: (f) => !f.includes(".proposals") });

const port = await new Promise((done) => {
  const s = createServer().listen(0, "127.0.0.1", () => {
    const { port } = s.address();
    s.close(() => done(port));
  });
});

/** The variables that a program gets from Windows when a person starts it. Those of the shell that
 *  runs this test once hid that VICE 3.10 wasn't found. And where the compiler (`VICEBOOT_CACHE`) and the tool
 *  host's cache (`CLOCKCYCLE_CACHE`) are, if the test was told. */
function variables() {
  if (process.platform !== "win32") return process.env;
  const session = /^(appdata|localappdata|userprofile|username|userdomain|homedrive|homepath|computername|systemroot|systemdrive|programdata|programfiles.*|commonprogram.*|public|allusersprofile|viceboot_cache|clockcycle_cache)$/i;
  const script = `$v = @{}; foreach ($s in 'Machine', 'User') { $e = [Environment]::GetEnvironmentVariables($s); foreach ($k in $e.Keys) { if ($k -eq 'Path' -and $v.Path) { $v.Path += ';' + $e[$k] } else { $v[[string]$k] = [string]$e[$k] } } }; $v | ConvertTo-Json -Compress`;
  const own = JSON.parse(execFileSync("powershell.exe", ["-NoProfile", "-Command", script], { encoding: "utf8" }));
  return { ...own, ...Object.fromEntries(Object.entries(process.env).filter(([k]) => session.test(k))) };
}
const environment = variables();

/** How long each start took until the menu bar could be used, in ms. */
const startups = [];

async function start() {
  const began = Date.now();
  const app = spawn(APP, [], {
    env: {
      ...environment,
      CLOCKCYCLE_TEST: config,
      CLOCKCYCLE_VICE_OPTIONS: "-minimized -sounddev dummy",
      CLOCKCYCLE_SILENT: "1",
      // File Explorer would open on somebody's screen: the IDE writes what it would show into this file.
      CLOCKCYCLE_EXPLORER_LOG: join(dir, "explorer.log"),
      WEBVIEW2_USER_DATA_FOLDER: join(dir, "webview"),
      // The window is outside of the screen; it must be drawn all the same.
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} --disable-features=CalculateNativeWinOcclusion --disable-backgrounding-occluded-windows --disable-renderer-backgrounding`,
    },
    stdio: "ignore",
  });
  const ended = new Promise((done) => app.once("exit", done));
  for (let i = 0; ; i++) {
    try {
      const browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`);
      const page = browser.contexts()[0].pages()[0];
      page.setDefaultTimeout(60_000);
      const noise = [];
      page.on("crash", () => noise.push("the page crashed"));
      page.on("close", () => noise.push("the page closed"));
      browser.on("disconnected", () => noise.push(`disconnected after ${process.uptime()} s`));
      page.on("pageerror", (e) => noise.push(String(e)));
      page.on("console", (m) => m.type() === "error" && noise.push(m.text()));
      await page.getByRole("menubar").getByRole("menuitem").first().waitFor();
      startups.push(Date.now() - began);
      return { app, ended, browser, page, noise };
    } catch (e) {
      if (i > 60) throw e;
      await new Promise((r) => setTimeout(r, 250));
    }
  }
}

/** VICE stays open when the IDE ends. Only the one with this test's folder is ours. */
function closeVice() {
  if (process.platform !== "win32") return;
  const name = dir.split(/[\\/]/).at(-1);
  execFileSync("powershell.exe", ["-NoProfile", "-Command", `Get-CimInstance Win32_Process -Filter "name='x64sc.exe'" | Where-Object { $_.CommandLine -like '*${name}*' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }`]);
}

/** Ends the IDE without a warning. Its browser processes need a moment longer, and a new IDE
 *  would share them. */
async function crash() {
  await now.browser.close();
  now.app.kill();
  await now.ended;
  for (let i = 0; i < 100; i++) {
    if (!(await fetch(`http://127.0.0.1:${port}/json/version`).then(() => true, () => false))) return;
    await new Promise((r) => setTimeout(r, 100));
  }
  throw new Error("the browser of the IDE that ended is still there");
}

const shot = async (page, name) => SHOTS && page.screenshot({ path: join(SHOTS, `${name}.png`) });

// WCAG 2.1 A and AA, as axe-core checks them in the real window. What it finds is collected and named at the end.
const axe = readFileSync(join(dirname(fileURLToPath(import.meta.resolve("axe-core"))), "axe.min.js"), "utf8");
const barriers = [];
async function accessible(page, where) {
  // Through the debugging protocol: the page's own rules for scripts don't apply.
  await page.evaluate(axe);
  const found = await page.evaluate(async () => {
    const r = await window.axe.run(document, { runOnly: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"] });
    return r.violations.map((v) => `${v.id} (${v.impact}): ${v.help}: ${v.nodes.slice(0, 4).map((n) => n.target.join(" ")).join(" | ")}`);
  });
  barriers.push(...found.map((f) => `${where}: ${f}`));
}
/** Not every call to the page has a time limit of its own. A step that hangs must fail, not wait forever. */
const STEP_MINUTES = 6;
let watchdog;
const step = (text) => {
  console.log(`- ${text}`);
  clearTimeout(watchdog);
  watchdog = setTimeout(async () => {
    console.log(`this step took longer than ${STEP_MINUTES} minutes: ${text}`);
    await now?.page.screenshot({ path: join(SHOTS ?? dir, "hangs.png"), timeout: 10_000 }).catch(() => {});
    // Whatever waits for the page fails now, and the test ends what it started.
    await now?.browser.close().catch(() => {});
  }, STEP_MINUTES * 60_000);
};
const menu = async (page, ...names) => {
  for (const n of names) await page.getByRole("menubar").getByRole("menuitem", { name: n }).first().click();
};
const status = (page, text, timeout = 60_000) => page.locator("#status").filter({ hasText: text }).waitFor({ timeout });

let now;
try {
  step("first start: the setup page says what is missing");
  if (GERMAN) writeFileSync(join(config, "settings.json"), JSON.stringify({ language: "de" }));
  now = await start();
  let { page } = now;
  await page.getByRole("heading", { name: tr("Setup") }).waitFor();
  await page.getByText(S.sdkNone).waitFor();
  await shot(page, "1-setup"); await accessible(page, "1-setup");

  step("the SDK that came with the IDE: Setup goes back to it from another");
  // As the installer puts it beside the IDE: c64-rs, the templates' pictures and rust-toolchain.toml.
  const ownSdk = join(dirname(APP), "sdk");
  assert(!existsSync(ownSdk), `${ownSdk} is left from a release: scripts/release.ps1 removes it`);
  try {
    for (const part of ["c64-rs", "cargo-c64/templates", "rust-toolchain.toml"]) {
      cpSync(join(dirname(SDK), part), join(ownSdk, part), { recursive: true, filter: (f) => !/[\\/](target|\.git)$/.test(f) });
    }
    writeFileSync(join(ownSdk, "version.txt"), "v0.2.0-test\n");
    // The SDK's website, as its releases bring it: a page for each language, and its API.
    for (const part of ["en/index.html", "en/api/index.html", "de/index.html", "de/api/index.html"]) {
      mkdirSync(dirname(join(ownSdk, "doc", part)), { recursive: true });
      writeFileSync(join(ownSdk, "doc", part), "<!DOCTYPE html>");
    }
    await crash();
    writeFileSync(join(config, "settings.json"), JSON.stringify({ sdk: SDK, language: LANGUAGE }));
    now = await start();
    page = now.page;
    // Setup comes by itself only when something is missing; with VICE 3.10 in the PATH nothing is.
    await page.getByRole("heading", { name: tr("Setup") }).waitFor({ timeout: 5000 }).catch(() => menu(page, tr("Tools"), tr("Setup")));
    // What the browser would show: the IDE writes it into the log instead.
    const log = join(dir, "explorer.log");
    const opened = async (...names) => {
      const before = existsSync(log) ? readFileSync(log, "utf8") : "";
      await menu(page, ...names);
      for (let i = 0; i < 100; i++, await page.waitForTimeout(100)) {
        const text = existsSync(log) ? readFileSync(log, "utf8") : "";
        if (text !== before) return text.slice(before.length).trim();
      }
      throw new Error(`${names.join(" > ")} opened nothing`);
    };
    const site = join(ownSdk, "doc", GERMAN ? "de" : "en");
    // A clone of the SDK has no website: the guide is the one that came with the IDE.
    assert.equal(await opened(tr("Help"), tr("SDK Guide")), join(site, "index.html"));
    await page.getByRole("button", { name: S.sdkOwnButton }).click();
    await page.getByText(S.sdkOwn("v0.2.0-test", join(ownSdk, "c64-rs"))).waitFor();
    assert.equal(JSON.parse(readFileSync(join(config, "settings.json"), "utf8")).sdk, null, "None in the settings: the IDE's own");
    await page.getByRole("button", { name: S.sdkOwnButton }).waitFor({ state: "detached" });
    // Its reference is ready: nothing is built, rustup isn't needed.
    assert.equal(await opened(tr("Help"), tr("SDK Reference")), join(site, "api", "index.html"));
    assert.match(await opened(tr("Help"), tr("View Help")), new RegExp(`manual\\.${GERMAN ? "de" : "en"}\\.html$`));
  } finally {
    rmSync(ownSdk, { recursive: true, force: true });
  }

  step("in German: the menus, the courses, the language in Setup");
  await crash();
  const settingsFile = join(config, "settings.json");
  writeFileSync(settingsFile, JSON.stringify({ sdk: SDK, vice: VICE ?? null, projects, courses, language: "de" }));
  now = await start();
  page = now.page;
  await page.getByRole("menubar").getByRole("menuitem", { name: "Datei", exact: true }).waitFor();
  await menu(page, "Hilfe", "Kurse");
  const lektionen = page.getByRole("region", { name: "Lektionen" });
  await lektionen.getByText("C64 & SDK: Grundlagen").first().waitFor();
  await lektionen.getByRole("button", { name: "Weiter: Dein erstes Programm" }).click();
  await lektionen.getByRole("button", { name: "4. Welcher Teil?" }).click();
  await lektionen.getByText("Was macht vic::BACKGROUND0.write(Color::Black) schwarz?").waitFor();
  await shot(page, "33-german"); await accessible(page, "33-german");
  // The Rust side's messages follow the window's language.
  const backendSays = await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("learn_lesson", { id: "nope" }).then(() => "", (e) => String(e)));
  assert.equal(backendSays, "es gibt keine Lektion „nope“", "the backend speaks German");
  await menu(page, "Extras", "Einrichtung");
  assert.equal(await page.locator("#language").inputValue(), "de");
  await page.locator("#language").selectOption("");
  for (let i = 0; JSON.parse(readFileSync(settingsFile, "utf8")).language !== null; i++) {
    assert(i < 50, "the language wasn't saved");
    await new Promise((r) => setTimeout(r, 100));
  }

  step("settings from before: a new project");
  await crash();
  writeFileSync(join(config, "settings.json"), JSON.stringify({ sdk: SDK, vice: VICE ?? null, projects, courses, language: LANGUAGE }));
  now = await start();
  page = now.page;
  if (!(await page.getByRole("heading", { name: tr("Setup") }).isVisible())) await page.getByRole("button", { name: tr("Setup") }).click();
  await page.getByText(/^VICE \d+\.\d+ in /).waitFor({ timeout: 20_000 });
  await page.getByRole("button", { name: tr("Close"), exact: true }).click();
  // The courses are there before any project.
  await menu(page, tr("Help"), tr("Courses"));
  await page.getByRole("region", { name: tr("Lessons") }).getByText(tr("C64 & SDK Basics", "C64 & SDK: Grundlagen")).first().waitFor();
  await menu(page, tr("View"));
  await page.getByRole("menubar").getByRole("menuitemcheckbox", { name: tr("Lessons") }).click();
  await page.getByRole("region", { name: tr("Lessons") }).waitFor({ state: "detached" });
  // Claude's MCP server is beside the IDE. Copying isn't tried: the clipboard belongs to the person at this PC.
  await menu(page, tr("Tools"), tr("Connect Claude"));
  await page.locator("dialog").getByText(/cc-mcp\.exe/).waitFor();
  await page.locator("dialog").getByRole("button", { name: tr("Close"), exact: true }).click();
  await menu(page, tr("File"), tr("New Project"));
  await page.locator("label:has(input[value=hello]) img").waitFor();
  await shot(page, "2-new"); await accessible(page, "2-new");
  // The gallery: the examples in two groups, each with its picture.
  await page.getByText(tr("Examples: demo effects")).scrollIntoViewIfNeeded();
  await page.locator("label:has(input[value='example:fli'])").waitFor().catch(() => {});
  assert((await page.locator("fieldset label:has(img)").count()) >= 16 + 1, "the gallery's examples");
  await shot(page, "2b-gallery");
  await page.locator("label:has(input[value=hello])").click();
  await page.locator("#project-name").fill("Bad Name");
  assert(await page.getByRole("button", { name: tr("Create project") }).isDisabled());
  await page.locator("#project-name").fill("hello-c64");
  await page.getByRole("button", { name: tr("Create project") }).click();

  step("one click: it is built and runs in VICE");
  const main = join(projects, "hello-c64/src/main.rs");
  await page.getByText("What is your name").waitFor();
  await page.getByRole("toolbar").getByRole("button", { name: tr("Start Without Debugging") }).click();
  await status(page, tr("Running in VICE"), 120_000);
  assert(existsSync(join(projects, "hello-c64/build/hello-c64.prg")));
  await page.getByRole("tab", { name: tr("Size") }).click();
  await page.getByText(tr("What takes the space")).waitFor();
  await shot(page, "3-running"); await accessible(page, "3-running");

  step("rust-analyzer gets ready and knows the SDK");
  await page.locator("#rust").filter({ hasText: tr("ready") }).waitFor({ timeout: 180_000 });
  await page.locator(".view-line", { hasText: "println!" }).first().hover({ position: { x: 70, y: 8 } });
  await page.locator(".monaco-hover:visible").getByText("println").first().waitFor();
  await shot(page, "4-hover");

  step("a mistake is found on saving, and a click leads to it");
  const good = readFileSync(main, "utf8");
  const editor = () => page.locator(".monaco-editor textarea, .monaco-editor .native-edit-context").first();
  const type = async (line, text) => {
    await editor().focus();
    await page.keyboard.press("Control+Home");
    for (let i = 1; i < line; i++) await page.keyboard.press("ArrowDown");
    await page.keyboard.press("End");
    await page.keyboard.type(text);
  };
  const line = good.split("\n").findIndex((l) => l.startsWith("fn start()")) + 1;
  await type(line, '\nlet x: u8 = "no";');
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+s");
  await page.getByRole("tab", { name: new RegExp(S.problems) }).click();
  const problem = page.locator(".all button", { hasText: /mismatched types|expected u8/ }).first();
  await problem.waitFor();
  await page.keyboard.press("Control+F5");
  await status(page, tr("Not built"));
  await shot(page, "5-problem");
  assert.equal(await page.locator(".all button", { hasText: "mismatched types" }).count(), 1, "each problem once");
  await page.locator(".tab .close").first().click();
  await problem.click();
  await page.locator(".tab.active", { hasText: "main.rs" }).waitFor();

  step("corrected, it runs again in the same window");
  await editor().focus();
  await page.keyboard.press("Control+f");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+Shift+k");
  await page.locator(".view-line", { hasText: '"no"' }).waitFor({ state: "detached" });
  await page.keyboard.press("Control+F5");
  await status(page, tr("Running in VICE"), 120_000);
  assert.equal(readFileSync(main, "utf8"), good);

  step("the project explorer: what a build made, File Explorer, a tab's menu, clean and rebuild");
  const letters = async (box) => (await box.locator("u").allInnerTexts()).map((x) => x.toLowerCase());
  const once = (all, what) => assert.deepEqual(all.filter((x, i) => all.indexOf(x) !== i), [], `${what}: twice`);
  /** As the window writes a key. */
  const keyName = (k) => k.split("+").map((x) => S.keyNames[x] ?? x.charAt(0).toUpperCase() + x.slice(1)).join("+");
  /** In a designer its own keys come first, as in Visual Studio's: Zoom Out over Navigate Backward, Fix Colors over Find in Files. */
  const yielded = ["ctrl+-", "ctrl+shift+f"].map(keyName);
  const onceWith = (theirs, what) => once([...keys.filter((k) => !(yielded.includes(k) && theirs.includes(k))), ...theirs], what);
  const plain = (s) => s.replace("&", "");
  /** A menu entry by the beginning of its name, without its key. */
  const starts = (s) => new RegExp(`^${plain(s).replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}`);
  const unfold = async (item) => (await item.getAttribute("aria-expanded")) !== "true" && (await item.click());
  const explored = () => (existsSync(join(dir, "explorer.log")) ? readFileSync(join(dir, "explorer.log"), "utf8").trim().split("\n").at(-1) : "");
  const prgFile = join(projects, "hello-c64/build/hello-c64.prg");
  const outputFolder = page.getByRole("treeitem", { name: "build" });
  assert(await outputFolder.evaluate((e) => e.classList.contains("output")), "the build's folder looks made, not written");
  await unfold(outputFolder);
  const prgItem = page.getByRole("treeitem", { name: "hello-c64.prg" });
  await prgItem.click({ button: "right" });
  const filesMenu = page.getByRole("menu", { name: S.files });
  once(await letters(filesMenu), "the project explorer's menu");
  await shot(page, "3b-explorer");
  await filesMenu.getByRole("menuitem", { name: starts(S.openInExplorer) }).click();
  for (let i = 0; resolve(explored()) !== resolve(prgFile); i++) {
    assert(i < 50, `File Explorer would show ${explored()}`);
    await page.waitForTimeout(100);
  }
  await prgItem.click({ button: "right" });
  await filesMenu.getByRole("menuitem", { name: starts(S.copyFullPath) }).click();
  assert.equal(resolve(await page.evaluate(() => navigator.clipboard.readText())), resolve(prgFile));
  // A tab's menu.
  const mainTab = page.locator(".tab", { hasText: "main.rs" }).locator("button").first();
  await mainTab.click({ button: "right" });
  const tabsMenu = page.getByRole("menu", { name: S.tabs });
  once(await letters(tabsMenu), "a tab's menu");
  await tabsMenu.getByRole("menuitem", { name: starts(S.openContainingFolder) }).click();
  for (let i = 0; resolve(explored()) !== resolve(main); i++) {
    assert(i < 50, `File Explorer would show ${explored()}`);
    await page.waitForTimeout(100);
  }
  // Clean: what the build made is gone, the SDK stays; Rebuild makes it again, in seconds.
  await menu(page, tr("Build"), starts(S.menu.clean));
  await status(page, S.cleaned, 120_000);
  assert(!existsSync(prgFile), "Clean takes the program away");
  await outputFolder.waitFor({ state: "detached" });
  const rebuilt = Date.now();
  await page.keyboard.press("Control+Alt+F7");
  for (let i = 0; !existsSync(prgFile); i++) {
    assert(i < 1200, "Rebuild makes the program again");
    await page.waitForTimeout(100);
  }
  await page.getByRole("toolbar").getByRole("button", { name: tr("Start Without Debugging") }).and(page.locator(":enabled")).waitFor({ timeout: 120_000 });
  console.log(`rebuilt in ${((Date.now() - rebuilt) / 1000).toFixed(1)} s`);
  // A double click starts the program as it is.
  await unfold(outputFolder);
  await prgItem.dblclick();
  await status(page, S.runningFile("hello-c64.prg"), 120_000);
  // Away from where the menus open: a submenu under the mouse would open by itself.
  await page.mouse.move(1100, 600);

  step("menus: every letter and every shortcut once, and no command palette");
  const bar = page.getByRole("menubar");
  once(await letters(bar), "menu bar");
  const keys = [];
  await editor().focus();
  await page.keyboard.press(`Alt+${letter(S.menu.fileMenu)}`);
  const menus = [["File", tr("File")], ["Edit", tr("Edit")], ["View", tr("View")], ["Project", tr("Project")], ["Build", tr("Build")]];
  menus.push(["Debug", tr("Debug")], ["Tools", tr("Tools")], ["Window", tr("Window")], ["Help", tr("Help")]);
  for (const [en, name] of menus) {
    const open = page.getByRole("menu", { name, exact: true });
    await open.waitFor();
    assert.equal(await page.getByRole("menu").count(), 1);
    assert.equal(await page.evaluate(() => document.activeElement.closest("[role=menu]")?.getAttribute("aria-label")), name);
    once(await letters(open), name);
    keys.push(...(await open.locator(".keys").allInnerTexts()).filter((k) => k && k !== "▸"));
    if (en === "Edit") await shot(page, "9-menu");
    if (en === "Debug") {
      // The first entry is a submenu.
      await page.keyboard.press("ArrowRight");
      const windows = page.getByRole("menu", { name: tr("Windows") });
      await windows.waitFor();
      once(await letters(windows), "Windows");
      keys.push(...(await windows.locator(".keys").allInnerTexts()).filter(Boolean));
      await page.keyboard.press("ArrowLeft");
      await windows.waitFor({ state: "detached" });
      await page.keyboard.press("End");
    }
    await page.keyboard.press("ArrowRight");
  }
  once(keys, "shortcuts");
  await page.keyboard.press("Escape");
  assert.equal(await page.getByRole("menu").count(), 0);
  assert(await page.evaluate(() => !!document.activeElement.closest(".monaco-editor")), "the editor gets the focus back");
  await page.keyboard.press("F1");
  await page.keyboard.press("Control+Shift+p");
  await page.waitForTimeout(300);
  assert.equal(await page.locator(".quick-input-widget:visible").count(), 0);
  await page.locator(".view-line").first().click({ button: "right" });
  const context = page.getByRole("menu", { name: tr("Editor") });
  await context.getByRole("menuitem", { name: tr("Go to Definition") }).waitFor();
  once(await letters(context), "context menu");
  await shot(page, "10-context");
  await page.locator("#status").click();
  await context.waitFor({ state: "detached" });
  await editor().focus();
  await page.keyboard.press("Shift+F10");
  await context.waitFor();
  await page.keyboard.press("Escape");
  await context.waitFor({ state: "detached" });

  step("menus with the keyboard alone: go to a line, comment it, take it back");
  await editor().focus();
  await page.keyboard.press("Alt");
  await page.keyboard.press(letter(S.menu.editMenu));
  await page.keyboard.press(letter(S.menu.goToLine));
  await page.locator("dialog input").fill(String(line));
  await page.keyboard.press("Enter");
  await page.locator("dialog").waitFor({ state: "detached" });
  await page.keyboard.press("Control+k");
  await page.keyboard.press("Control+c");
  await page.locator(".view-line", { hasText: /^\/\/\sfn\sstart/ }).waitFor();
  // Somebody works on this PC: their clipboard is only read, and what is in it isn't shown.
  const clipboard = await page.evaluate(() =>
    Promise.race([
      navigator.clipboard.readText().then(() => "ok", (e) => e.name),
      new Promise((done) => setTimeout(() => done("the person is asked for permission"), 5000)),
    ]),
  );
  assert.equal(clipboard, "ok", "Paste in the menu needs the clipboard");
  await menu(page, tr("Edit"), tr("Uncomment Selection"));
  await page.locator(".view-line", { hasText: /^fn\sstart/ }).waitFor();
  await page.keyboard.press("Control+s");
  await page.locator(".tab.active .close", { hasText: "×" }).waitFor();
  assert.equal(readFileSync(main, "utf8"), good);

  step("windows can be closed and come back from the menu");
  await page.getByRole("button", { name: `${S.close} ${S.files}` }).click();
  await page.getByRole("tree").waitFor({ state: "detached" });
  await menu(page, tr("View"), tr("Project Explorer"));
  await page.getByRole("tree").waitFor();
  await page.getByRole("button", { name: `${S.close} ${S.panels}` }).click();
  await page.getByRole("tab", { name: tr("Output") }).waitFor({ state: "detached" });
  await menu(page, tr("View"), tr("Program Size"));
  await page.getByText(tr("What takes the space")).waitFor();
  await page.getByRole("tab", { name: new RegExp(S.problems) }).click();

  step("the debugger: a breakpoint, steps, and values");
  const tools = page.getByRole("toolbar");
  const current = () => page.locator(".debug-line").first();
  const stopped = async (text) => {
    await status(page, text, 120_000);
    await current().waitFor();
  };
  /** The line with the yellow mark. Monaco draws marks and text in different layers, at the same height. */
  const currentText = async () => {
    const at = await current().boundingBox();
    for (const l of await page.locator(".view-line").all()) {
      const b = await l.boundingBox();
      if (b && at && Math.abs(b.y - at.y) < 4) return (await l.innerText()).replaceAll("\u00a0", " ").trim();
    }
    return "";
  };
  const waitForLine = async (want) => {
    for (let i = 0; ; i++) {
      const text = (await current().count()) ? await currentText() : "";
      if (text.includes(want)) return;
      assert(i < 100, `the program is at "${text}", not at "${want}"`);
      await page.waitForTimeout(100);
    }
  };
  const goTo = async (n) => {
    await editor().focus();
    await page.keyboard.press("Control+g");
    await page.locator("dialog input").fill(String(n));
    await page.keyboard.press("Enter");
    await page.locator("dialog").waitFor({ state: "detached" });
  };
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  const lineOf = (text) => good.split("\n").findIndex((l) => l.includes(text)) + 1;
  // The first step starts the program and stops at its first line.
  await page.keyboard.press("F10");
  await stopped(tr("Stopped", "Angehalten"));
  await waitForLine("vic::BORDER.write(Color::Blue)");
  await shot(page, "11-debugger"); await accessible(page, "11-debugger");
  const first = await currentText();
  await page.keyboard.press("F10");
  for (let i = 0; (await currentText()) === first; i++) {
    assert(i < 100, "the step went nowhere");
    await page.waitForTimeout(100);
  }
  // A breakpoint further on, with the mouse beside the line number.
  const target = lineOf("clear");
  assert(target > 0);
  await goTo(target);
  await page.keyboard.press("F9");
  await page.locator(".breakpoint").first().waitFor();
  await page.getByRole("tab", { name: `${S.breakpoints} (1)` }).click();
  await page.getByText(`src/main.rs:${target}`).waitFor();
  await page.getByRole("tab", { name: tr("Call Stack") }).click();
  await page.locator('[aria-labelledby="tab-stack"] button', { hasText: "start" }).first().waitFor();
  await page.keyboard.press("F11");

  step("the debugger: registers, memory, disassembly");
  await page.getByRole("tab", { name: tr("Registers") }).click();
  await page.getByRole("button", { name: /^PC \$[0-9A-F]{4}/ }).waitFor();
  await page.getByRole("button", { name: /^X / }).click();
  await page.getByRole("textbox", { name: "X", exact: true }).fill("$2A");
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: "X $2A" }).waitFor();
  await page.getByRole("tab", { name: tr("Memory"), exact: true }).click();
  const cell = (at) => page.locator(`[data-at="${at}"]`);
  await cell(0x0400).click();
  await page.keyboard.type("08");
  await page.getByRole("button", { name: "$0400: $08" }).waitFor();
  await page.getByRole("tab", { name: tr("Watch") }).click();
  await page.getByPlaceholder(tr("Add a variable or an expression")).fill("[$0400] + X");
  await page.keyboard.press("Enter");
  await page.getByRole("treeitem").filter({ hasText: "50 ($32)" }).waitFor();
  await menu(page, tr("Debug"), tr("Windows"));
  await page.getByRole("menuitem", { name: tr("Disassembly") }).click();
  await page.locator(".row.current").waitFor();
  const address = async () => Number(await page.locator(".row.current").getAttribute("data-at"));
  const before = await address();
  await page.keyboard.press("F10");
  for (let i = 0; (await address().catch(() => before)) === before; i++) {
    assert(i < 100, "the step went nowhere");
    await page.waitForTimeout(100);
  }
  await shot(page, "12-disassembly"); await accessible(page, "12-disassembly");
  await page.getByRole("button", { name: `${S.close} ${S.disassembly}` }).click();

  step("the debugger: the chips, the processor's history, the graphics, the debug information");
  await menu(page, tr("Debug"), tr("Windows"));
  await page.getByRole("menuitem", { name: tr("Chips") }).click();
  await page.getByRole("cell", { name: tr("Border"), exact: true }).waitFor();
  await page.getByRole("tab", { name: tr("SID"), exact: true }).click();
  await page.getByRole("cell", { name: tr("Voice 1 control", "Stimme 1 Steuerung") }).waitFor();
  await page.getByRole("tab", { name: "VIC-II", exact: true }).click();
  await page.getByRole("tab", { name: tr("Instruction History") }).click();
  // The newest instruction is the one before the stop, and some come from the program's lines.
  await page.getByRole("table", { name: tr("Instruction History") }).getByRole("button", { name: /main\.rs:\d+/ }).first().waitFor();
  assert((await page.getByRole("table", { name: tr("Instruction History") }).getByRole("row").count()) > 100, "the history has its instructions");
  await menu(page, tr("Debug"), tr("Windows"));
  await page.getByRole("menuitem", { name: tr("Graphics") }).click();
  await page.locator(`canvas[aria-label="${S.c64Screen}"]`).waitFor();
  await page.locator(`canvas[aria-label="${S.characters}"]`).waitFor();
  // The screen is drawn: not all of it is one colour.
  const colours = await page.locator(`canvas[aria-label="${S.c64Screen}"]`).evaluate((c) => {
    const d = c.getContext("2d").getImageData(0, 0, c.width, c.height).data;
    return new Set(Array.from({ length: d.length / 4 }, (_, i) => d[i * 4] * 65536 + d[i * 4 + 1] * 256 + d[i * 4 + 2])).size;
  });
  assert(colours >= 2, `the screen has ${colours} colours`);
  await shot(page, "12b-graphics"); await accessible(page, "12b-graphics");
  const png = join(dir, "screen.png");
  // The backend, as the button's file dialog would call it.
  await page.evaluate((file) => window.__TAURI_INTERNALS__.invoke("debug_save_screen", { file, palette: "colodore" }), png);
  assert.equal(readFileSync(png).subarray(1, 4).toString(), "PNG");
  await page.keyboard.press("Control+Alt+u");
  await page.getByRole("heading", { name: tr("What the debug information lacks") }).waitFor();
  await page.getByText(tr("How calls use the stack (.debug_frame)")).waitFor();
  await page.getByRole("table", { name: tr("Modules") }).getByRole("row").nth(1).waitFor();
  await shot(page, "12c-modules"); await accessible(page, "12c-modules");
  await page.getByRole("tab", { name: tr("Output") }).click();
  await page.getByText(S.gapsHead.split(" (")[0]).first().waitFor();
  await page.getByRole("tab", { name: tr("Locals") }).click();

  step("the debugger: it runs, pauses, and stops where the person wants");
  await page.keyboard.press("F5");
  await page.waitForTimeout(500);
  if (!(await tools.getByRole("button", { name: tr("Continue") }).isEnabled())) await tools.getByRole("button", { name: tr("Break All") }).click();
  await status(page, tr("Stopped", "Angehalten"));
  await menu(page, tr("Debug"), tr("New Breakpoint"));
  const form = page.locator("dialog");
  await form.getByLabel(S.stopAt, { exact: true }).selectOption("raster");
  await form.getByLabel(tr("Line of the picture")).fill("120");
  await shot(page, "13-breakpoint"); await accessible(page, "13-breakpoint");
  await form.getByRole("button", { name: tr("OK") }).click();
  await form.waitFor({ state: "detached" });
  await page.keyboard.press("F5");
  await status(page, S.breakRaster(120));
  await page.getByRole("tab", { name: tr("Registers") }).click();
  await page.getByText(tr("Line of the picture")).waitFor();
  await menu(page, tr("Debug"), tr("Delete All Breakpoints"));
  await page.locator("dialog").getByRole("button", { name: tr("Delete", "Löschen") }).click();
  await page.getByRole("tab", { name: tr("Breakpoints"), exact: true }).waitFor();
  await page.keyboard.press("Shift+F5");
  await page.getByRole("tab", { name: tr("Registers") }).waitFor({ state: "detached" });
  await tools.getByRole("button", { name: tr("Start Debugging") }).waitFor();

  step("the debugger: what was typed since the build moves the marks");
  await goTo(target);
  await page.keyboard.press("Control+F10");
  await stopped(tr("Stopped", "Angehalten"));
  const there = await currentText();
  await goTo(1);
  await page.keyboard.press("Home");
  await page.keyboard.type("// one more line\n");
  await waitForLine(there);
  await goTo(1);
  await page.keyboard.press("Control+Shift+k");
  await page.locator(".view-line", { hasText: "one more line" }).waitFor({ state: "detached" });
  await page.keyboard.press("Control+s");
  await page.locator(".tab.active .close", { hasText: "×" }).waitFor();
  assert.equal(readFileSync(main, "utf8"), good);
  await menu(page, tr("Debug"), tr("Detach"));
  await status(page, tr("Running in VICE"));
  await menu(page, tr("Debug"), tr("Attach to Process…"));
  await page.getByRole("radio", { name: tr("In the VICE that the IDE started") }).check();
  await page.getByRole("button", { name: tr("Attach"), exact: true }).click();
  await status(page, tr("The program runs"));
  await page.keyboard.press("Shift+F5");
  await tools.getByRole("button", { name: tr("Start Debugging") }).waitFor();

  step("undo and redo");
  await type(line, '\nlet x: u8 = "no";');
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+Shift+k");
  await page.locator(".view-line", { hasText: '"no"' }).waitFor({ state: "detached" });
  await page.keyboard.press("Control+s");
  await page.locator(".tab.active .close", { hasText: "×" }).waitFor();
  await editor().focus();
  await page.keyboard.press("Control+z");
  await page.locator(".view-line", { hasText: '"no"' }).waitFor();
  await page.keyboard.press("Control+y");
  await page.locator(".view-line", { hasText: '"no"' }).waitFor({ state: "detached" });
  await page.locator(".tab.active .close", { hasText: "×" }).waitFor();

  step("Tools > Options: the editor's font and white space, and the last project at the start");
  await menu(page, tr("Tools"), tr("Options"));
  const options = page.getByRole("dialog", { name: tr("Options") });
  await options.getByRole("tab", { name: tr("Environment") }).waitFor();
  await options.getByLabel(tr("Open the last project when the IDE starts")).check();
  await options.getByRole("tab", { name: tr("Fonts") }).click();
  await options.getByLabel(tr("Size"), { exact: true }).fill("16");
  await options.getByRole("tab", { name: tr("Text Editor") }).click();
  await options.getByLabel(tr("Show spaces and tabs")).check();
  await shot(page, "9d-options"); await accessible(page, "9d-options");
  await options.getByRole("button", { name: tr("OK"), exact: true }).click();
  await options.waitFor({ state: "detached" });
  // At once in the editor, and kept for the next start.
  const fontSize = () => page.evaluate(() => getComputedStyle(document.querySelector(".monaco-editor .view-lines")).fontSize);
  for (let i = 0; (await fontSize()) !== "16px"; i++) {
    assert(i < 50, "the editor's font didn't change");
    await page.waitForTimeout(100);
  }
  // Monaco draws spaces as paths over the lines.
  await page.locator(".monaco-editor .view-overlays svg path").first().waitFor();
  for (let i = 0; JSON.parse(readFileSync(settingsFile, "utf8")).editor?.fontSize !== 16; i++) {
    assert(i < 50, "the options weren't saved");
    await page.waitForTimeout(100);
  }
  const kept = JSON.parse(readFileSync(settingsFile, "utf8"));
  assert.deepEqual([kept.openLast, kept.editor.whitespace, kept.editor.tabSize], [true, true, 4]);
  // Back to the usual: the manual's pictures show the editor as it comes.
  await menu(page, tr("Tools"), tr("Options"));
  await options.getByRole("button", { name: tr("Reset Editor Settings") }).click();
  await options.getByRole("button", { name: tr("OK"), exact: true }).click();
  for (let i = 0; (await fontSize()) !== "14px"; i++) {
    assert(i < 50, "the editor's font didn't come back");
    await page.waitForTimeout(100);
  }
  await page.locator(".monaco-editor .view-overlays svg path").first().waitFor({ state: "detached" });

  step("completion from the SDK");
  await type(line, "\nc64::");
  await page.locator(".suggest-widget:visible .monaco-list-row").first().waitFor();
  await shot(page, "6-completion");
  await page.keyboard.press("Escape");
  await page.keyboard.type("// unsaved work");
  await page.locator(".tab.active .close", { hasText: "●" }).waitFor();

  step("a crash: unsaved work comes back; a project on another SDK is noticed");
  // As if Setup's SDK had been changed since the project was made.
  const cargo = join(projects, "hello-c64/Cargo.toml");
  const made = readFileSync(cargo, "utf8");
  assert.match(made, /^c64 = \{ path = "[^"]+" \}$/m);
  writeFileSync(cargo, made.replace(/^c64 = \{ path = "[^"]+" \}$/m, 'c64 = { path = "Z:/elsewhere/c64-rs/c64" }'));
  const journal = join(projects, "hello-c64/.clockcycle/recovery");
  for (let i = 0; !existsSync(journal) || !readdirSync(journal).some((f) => readFileSync(join(journal, f), "utf8").includes("unsaved work")); i++) {
    assert(i < 50, "nothing in the journal");
    await page.waitForTimeout(100);
  }
  assert.equal(now.noise.join("\n"), "");
  await crash();
  now = await start();
  page = now.page;
  // Tools > Options: the last project opens by itself.
  await page.getByRole("heading", { name: tr("This project uses another SDK") }).waitFor();
  await page.locator("dialog").getByText("Z:/elsewhere/c64-rs/c64").waitFor();
  await page.getByRole("button", { name: tr("Use Setup's SDK") }).click();
  await page.getByRole("heading", { name: tr("Unsaved work was found") }).waitFor();
  assert.equal(readFileSync(cargo, "utf8"), made, "only the path changes, back to Setup's SDK");
  await page.getByRole("button", { name: tr("Bring back") }).click();
  await page.getByText("// unsaved work").waitFor();
  await shot(page, "7-recovered");

  step("another program changes the file, too: the person decides");
  writeFileSync(main, `// from outside\n${good}`);
  await page.keyboard.press("Control+s");
  await page.getByRole("button", { name: tr("Take the other one") }).click();
  await page.getByText("// from outside").waitFor();
  assert.equal(await page.locator(".tab.active .close").innerText(), "×");

  step("files: new, rename");
  await page.getByRole("treeitem", { name: "main.rs" }).click();
  await menu(page, tr("Project"), tr("Add New File"));
  await page.locator("dialog input").fill("irq.s");
  await page.keyboard.press("Enter");
  await page.locator(".tab.active", { hasText: "irq.s" }).waitFor();
  await page.getByRole("treeitem", { name: "irq.s" }).click();
  await page.getByRole("treeitem", { name: "irq.s" }).press("F2");
  await page.locator("dialog input").fill("raster.s");
  await page.keyboard.press("Enter");
  await page.locator(".tab.active", { hasText: "raster.s" }).waitFor();
  assert(existsSync(join(projects, "hello-c64/src/raster.s")) && !existsSync(join(projects, "hello-c64/src/irq.s")));

  step("cycles in the margin of a .s file, and their sum for a selection");
  // Written by another program, so that the editor's indentation doesn't change it.
  const assembly = join(projects, "hello-c64/src/raster.s");
  writeFileSync(
    assembly,
    [
      "; waits for a raster line, then changes the border's colour",
      "        .globl  wait_line",
      "wait_line:",
      "        lda     #$80",
      "1:      cmp     $d012           ; the line",
      "        bne     1b",
      "        ldx     #8",
      "2:      dex                     ; a moment: the colour changes at the edge",
      "        bne     2b",
      "        inc     $d020",
      "        rts",
      "",
    ].join("\n"),
  );
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  await page.locator(".view-line", { hasText: "wait_line:" }).waitFor();
  await editor().focus();
  await page.locator(".cycles.cyc-2s3").first().waitFor();
  assert.equal(await page.locator(".cycles").count(), 8);
  await page.keyboard.press("Control+a");
  // A branch: 3 when it jumps, 4 into another page.
  await page.locator("#cycles", { hasText: S.cycleSum(26, 30, 8) }).waitFor();
  await shot(page, "8b-cycles");
  const cycleCounts = async (checked) => {
    await menu(page, tr("View"));
    const entry = page.getByRole("menubar").getByRole("menuitemcheckbox", { name: tr("Cycle Counts") });
    assert.equal(await entry.getAttribute("aria-checked"), String(checked));
    await entry.click();
  };
  await cycleCounts(true);
  await page.locator(".cycles").first().waitFor({ state: "detached" });
  await cycleCounts(false);
  await page.locator(".cycles").first().waitFor();
  // Empty again, as it was: the builds later on don't see it.
  await editor().focus();
  await page.keyboard.press("Control+a");
  await page.keyboard.press("Delete");
  await page.keyboard.press("Control+s");
  await page.locator("#cycles").waitFor({ state: "detached" });
  for (let i = 0; i < 50 && readFileSync(assembly, "utf8") !== ""; i++) await page.waitForTimeout(100);
  assert.equal(readFileSync(assembly, "utf8"), "");
  step("a second file: rename works in both, formatting too");
  // Written by another program; the window sees it when it gets the focus.
  writeFileSync(join(projects, "hello-c64/src/level.rs"), "pub fn  apples( ) -> u8 {3}\n");
  writeFileSync(main, `mod level;\n${good.replace("1..=5u8", "1..=level::apples()")}`.replace(/^mod level;\n([\s\S]*?)(use c64)/, "$1mod level;\n$2"));
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  await page.getByRole("treeitem", { name: "level.rs" }).click();
  await page.locator(".tab.active", { hasText: "level.rs" }).waitFor();
  await page.locator("#rust").filter({ hasText: tr("ready") }).waitFor({ timeout: 180_000 });
  await editor().focus();
  await page.keyboard.press("Shift+Alt+f");
  await page.locator(".view-line", { hasText: /^pub\sfn\sapples\(\)\s->\su8\s\{$/ }).waitFor();
  await page.keyboard.press("Control+Home");
  for (let i = 0; i < 9; i++) await page.keyboard.press("ArrowRight");
  await page.keyboard.press("F2");
  await page.locator(".rename-box input").fill("pears");
  await page.keyboard.press("Enter");
  await page.locator(".view-line", { hasText: "pears" }).waitFor();
  await page.keyboard.press("Control+Shift+s");
  // The files are written one after the other.
  const level = () => readFileSync(join(projects, "hello-c64/src/level.rs"), "utf8");
  for (let i = 0; i < 50 && !(readFileSync(main, "utf8").includes("level::pears()") && level().includes("pears")); i++) await page.waitForTimeout(100);
  assert(readFileSync(main, "utf8").includes("level::pears()"), "main.rs doesn't have the new name");
  assert.equal(level(), "pub fn pears() -> u8 {\n    3\n}\n");

  step("a Markdown file is a page: its picture, its links, its text with F7");
  const notes = join(projects, "hello-c64/NOTES.md");
  writeFileSync(join(projects, "hello-c64/dot.svg"), '<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="#7f6fd8"/></svg>\n');
  writeFileSync(
    notes,
    "# Notes\n\nThe [program](src/main.rs) and [the keys](#keys).\n\n![a dot](dot.svg)\n\n```rust\nfn start() {}\n```\n\n> [!TIP]\n> Try it.\n\n<script>document.title = 'obeyed'</script>\n\n" +
      "## Keys\n\n" + "Text.\n\n".repeat(60),
  );
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  await page.getByRole("treeitem", { name: "NOTES.md" }).click();
  const markdown = page.getByRole("document", { name: tr("Preview") });
  await markdown.getByRole("heading", { name: "Notes", level: 1 }).waitFor();
  assert.match(await markdown.getByRole("img", { name: "a dot" }).getAttribute("src"), /^data:image\/svg\+xml;base64,/);
  await markdown.getByText(tr("Tip"), { exact: true }).waitFor();
  await markdown.getByText("<script>", { exact: false }).waitFor();
  assert.notEqual(await page.title(), "obeyed", "HTML in Markdown is text");
  await markdown.locator("pre code[data-lang=rust] span").first().waitFor();
  await markdown.getByRole("link", { name: "the keys" }).click();
  await page.waitForFunction(() => {
    const [d, k] = [document.querySelector("[role=document]"), document.querySelector("[role=document] #keys")];
    return !!d && !!k && Math.abs(k.getBoundingClientRect().top - d.getBoundingClientRect().top) < 4;
  });
  await shot(page, "8c-markdown"); await accessible(page, "8c-markdown");
  await menu(page, tr("View"), tr("Code"));
  await page.locator(".view-line", { hasText: "# Notes" }).waitFor();
  await editor().focus();
  await page.keyboard.press("Control+Home");
  await page.keyboard.press("End");
  await page.keyboard.type(" and more");
  await page.keyboard.press("Shift+F7");
  await markdown.getByRole("heading", { name: "Notes and more", level: 1 }).waitFor();
  await markdown.getByRole("link", { name: "program" }).click();
  await page.locator(".tab.active", { hasText: "main.rs" }).waitFor();
  await page.locator(".tab", { hasText: "NOTES.md" }).locator("button").first().click();
  await page.keyboard.press("F7");
  await page.locator(".view-line", { hasText: "# Notes and more" }).waitFor();
  await editor().focus();
  // Monaco takes typing back word by word: until the line is as it was, and the file has no changes.
  for (let i = 0; i < 10 && (await page.locator(".view-line", { hasText: "# Notes and" }).count()) > 0; i++) await page.keyboard.press("Control+z");
  await page.locator(".view-line", { hasText: "# Notes and" }).waitFor({ state: "detached" });
  await page.locator(".tab", { hasText: "NOTES.md" }).locator(".close").click();
  rmSync(notes);
  rmSync(join(projects, "hello-c64/dot.svg"));
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  await page.getByRole("treeitem", { name: "NOTES.md" }).waitFor({ state: "detached" });

  step("a jump into the SDK: to look at only");
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await page.locator(".view-line", { hasText: "set_text_color" }).locator("span", { hasText: "set_text_color" }).last().click();
  await page.keyboard.press("F12");
  await page.locator(".tab.active", { hasText: tr("to look at only") }).waitFor();
  await page.keyboard.type("x");
  assert.equal(await page.locator(".tab.active .close").innerText(), "×");
  await shot(page, "8-sdk");

  step("Find in Files and Replace in Files, bookmarks, Navigate Backward and Forward");
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  // "Find what" is the word at the cursor, as in Visual Studio. The cursor goes into "pears" by the keys: Monaco draws
  // "level::pears()" as one span.
  const mainText = readFileSync(main, "utf8").split("\n");
  const pearsLine = mainText.findIndex((l) => l.includes("level::pears()"));
  await editor().focus();
  await page.keyboard.press("Control+g");
  await page.locator("dialog input").fill(String(pearsLine + 1));
  await page.keyboard.press("Enter");
  await page.locator("dialog").waitFor({ state: "detached" });
  await page.keyboard.press("End");
  for (let i = mainText[pearsLine].length - mainText[pearsLine].indexOf("pears") - 2; i > 0; i--) await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("Control+Shift+f");
  const find = page.getByRole("dialog", { name: tr("Find in Files") });
  assert.equal(await find.getByLabel(tr("Find what")).inputValue(), "pears");
  await find.getByLabel(tr("Look in")).selectOption("project");
  await find.getByLabel(tr("File types")).fill("*.rs");
  await shot(page, "9b-find-dialog"); await accessible(page, "9b-find-dialog");
  await find.getByRole("button", { name: tr("Find All") }).click();
  const results = page.locator(".results");
  await results.locator(".hit").nth(1).waitFor();
  assert.deepEqual(await results.locator(".file .name").allInnerTexts(), ["src/level.rs", "src/main.rs"]);
  await status(page, S.foundStatus("2", "2"));
  // F8 goes from one to the next, through the files.
  await page.keyboard.press("F8");
  await page.locator(".tab.active", { hasText: "level.rs" }).waitFor();
  await page.keyboard.press("F8");
  await page.locator(".tab.active", { hasText: "main.rs" }).waitFor();
  await results.locator(".hit[aria-current=true]", { hasText: "level::pears()" }).waitFor();
  await shot(page, "9b-find"); await accessible(page, "9b-find");
  // In the SDK, to read.
  await page.keyboard.press("Control+Shift+f");
  await find.getByLabel(tr("Find what")).fill("pub fn set_text_color");
  await find.getByLabel(tr("Look in")).selectOption("sdk");
  await find.getByRole("button", { name: tr("Find All") }).click();
  await results.locator(".file .name", { hasText: "screen.rs" }).waitFor();
  await results.locator(".hit").first().click();
  await page.locator(".tab.active", { hasText: tr("to look at only") }).waitFor();
  await page.locator(".view-line", { hasText: "pub fn set_text_color" }).first().waitFor();
  // Replace in Files: the SDK can't be changed, the project can.
  await page.keyboard.press("Control+Shift+h");
  const replace = page.getByRole("dialog", { name: tr("Replace in Files") });
  assert.equal(await replace.getByLabel(tr("Look in")).inputValue(), "project");
  await replace.getByLabel(tr("Find what")).fill("pears");
  await replace.getByLabel(tr("Replace with")).fill("plums");
  await replace.getByRole("button", { name: tr("Replace All") }).click();
  await status(page, S.replacedStatus("2", "2"));
  // Nothing is saved: both files show their change, as after a rename, and Undo takes it back.
  for (const name of ["level.rs", "main.rs"]) {
    const tab = page.locator(".tab", { hasText: name });
    await tab.locator(".close", { hasText: "●" }).waitFor();
    await tab.locator("button").first().click();
    await page.locator(".view-line", { hasText: "plums" }).first().waitFor();
    await editor().focus();
    await page.keyboard.press("Control+z");
    await tab.locator(".close", { hasText: "×" }).waitFor();
  }
  assert(level().includes("pears") && readFileSync(main, "utf8").includes("level::pears()"), "Replace All saved nothing");
  // Bookmarks on the first and the last line.
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await editor().focus();
  for (const key of ["Control+Home", "Control+k", "Control+k", "Control+End", "Control+k", "Control+k", "Control+k", "Control+w"]) await page.keyboard.press(key);
  const marks = page.locator(".marks");
  await marks.getByRole("button", { name: S.bookmarkName(2) }).waitFor();
  // Ctrl+End: the line after the last line break.
  const mainLines = readFileSync(main, "utf8").split("\n").length;
  assert.deepEqual(await marks.locator("td.line").allInnerTexts(), ["1", String(mainLines)]);
  await shot(page, "9c-bookmarks"); await accessible(page, "9c-bookmarks");
  // Next goes round: from the one on the cursor's line to the first.
  await editor().focus();
  await page.keyboard.press("Control+k");
  await page.keyboard.press("Control+n");
  await page.locator(".line-numbers.active-line-number", { hasText: /^1$/ }).waitFor();
  const keptMarks = join(projects, "hello-c64/.clockcycle/bookmarks.json");
  for (let i = 0; !existsSync(keptMarks) || JSON.parse(readFileSync(keptMarks, "utf8")).bookmarks.length !== 2; i++) {
    assert(i < 50, "the bookmarks weren't kept");
    await page.waitForTimeout(100);
  }
  assert.equal(JSON.parse(readFileSync(keptMarks, "utf8")).bookmarks[0].file, "src/main.rs");
  // Navigate Backward and Forward, with the keys and with the mouse's buttons.
  await page.locator(".tab", { hasText: "level.rs" }).locator("button").first().click();
  await page.waitForTimeout(300);
  await page.keyboard.press("Control+-");
  await page.locator(".tab.active", { hasText: "main.rs" }).waitFor();
  await page.locator(".line-numbers.active-line-number", { hasText: /^1$/ }).waitFor();
  await page.waitForTimeout(300);
  await page.keyboard.press("Control+Shift+-");
  await page.locator(".tab.active", { hasText: "level.rs" }).waitFor();
  await page.waitForTimeout(300);
  await page.evaluate(() => window.dispatchEvent(new MouseEvent("mouseup", { button: 3 })));
  await page.locator(".tab.active", { hasText: "main.rs" }).waitFor();
  // Clear Bookmarks asks first.
  await editor().focus();
  await page.keyboard.press("Control+k");
  await page.keyboard.press("Control+l");
  await page.locator("dialog").getByRole("button", { name: S.clearBookmarksButton, exact: true }).click();
  await marks.getByText(S.noBookmarks).waitFor();

  step("the sprite editor: drawing, colors, frames");
  const sheet = join(projects, "hello-c64/assets/game.sprites.ron");
  await menu(page, tr("Project"), tr("Add New Sprites"));
  await page.locator("dialog input").fill("game");
  await page.keyboard.press("Enter");
  await page.locator(".tab.active", { hasText: "game.sprites.ron" }).waitFor();
  for (let i = 0; !readFileSync(main, "utf8").includes("mod assets;"); i++) {
    assert(i < 50, "the program doesn't know the sprites");
    await page.waitForTimeout(100);
  }
  await page.getByRole("button", { name: `+ ${S.newSprite}` }).click();
  await page.locator("dialog input").fill("space ship");
  await page.keyboard.press("Enter");
  await page.getByRole("option", { name: "SPACE_SHIP" }).waitFor();
  const paper = page.locator("canvas.main");
  // The editor lays itself out once more after the new sprite: a drag before it stays draws a staircase.
  for (let last = null, same = 0; same < 3; await page.waitForTimeout(100)) {
    const r = await paper.boundingBox();
    same = r && last && ["x", "y", "width", "height"].every((k) => r[k] === last[k]) ? same + 1 : 0;
    last = r;
  }
  /** Where a dot is in the window. */
  const dot = async (x, y, columns = 24) => {
    const r = await paper.boundingBox();
    return [r.x + ((x + 0.5) * r.width) / columns, r.y + ((y + 0.5) * r.height) / 21];
  };
  const drag = async (from, to, options = {}) => {
    await page.mouse.move(...from);
    await page.mouse.down(options);
    await page.mouse.move(...to, { steps: 5 });
    await page.mouse.up(options);
  };
  const look = (name) => page.getByRole("checkbox", { name });
  const saved = async () => {
    await page.keyboard.press("Control+s");
    await page.locator(".tab.active .close", { hasText: "×" }).waitFor();
    return readFileSync(sheet, "utf8");
  };
  const rows = (text) => [...text.matchAll(/^ +"([.+o#]+)",$/gm)].map((m) => m[1]);
  await drag(await dot(2, 3), await dot(20, 3));
  assert.equal(rows(await saved())[3], "..###################...");
  await drag(await dot(5, 3), await dot(5, 3), { button: "right" });
  assert.equal(rows(await saved())[3], "..###.###############...");
  // Keys of their own: F fills, Ctrl+Z takes back, in the same order as in the text.
  await page.keyboard.press("f");
  await page.mouse.click(...(await dot(12, 10)));
  assert.equal(rows(await saved())[20], "#".repeat(24));
  await page.keyboard.press("Control+z");
  await page.keyboard.press("Control+z");
  assert.equal(rows(await saved())[3], "..###################...");
  await look("Multicolor").check();
  await page.getByRole("radio", { name: tr("Shared color 2") }).click();
  await page.getByRole("button", { name: tr("Light green") }).click();
  await page.keyboard.press("b");
  await drag(await dot(4, 8, 12), await dot(7, 12, 12));
  let text = await saved();
  assert(text.includes("multicolor1: LightGreen") && text.includes("multicolor: true"));
  assert.equal(rows(text)[8], "....####....");
  await look("Overlay").check();
  await page.getByRole("radio", { name: tr("Overlay") }).click();
  await page.keyboard.press("e");
  await drag(await dot(2, 1), await dot(21, 19));
  await page.keyboard.press("Insert");
  await page.keyboard.press("Control+ArrowDown");
  text = await saved();
  assert.equal(rows(text).length, 84, "two frames with an overlay each");
  assert.equal(rows(text)[21 + 1], rows(text)[63 + 2], "the second frame's overlay is one dot further down");
  const chosenFrame = page.getByRole("listbox", { name: tr("Frames") }).getByRole("option", { selected: true });
  await page.keyboard.press("Shift+Comma");
  assert.equal(await chosenFrame.innerText(), "1", "< moves the frame to the left");
  assert.deepEqual(rows(await saved()), [...rows(text).slice(42), ...rows(text).slice(0, 42)]);
  await page.keyboard.press("Shift+Period");
  assert.equal(await saved(), text);
  await page.keyboard.press("Enter");
  await shot(page, "14-sprites"); await accessible(page, "14-sprites");
  await page.keyboard.press("Enter");
  // With the keyboard alone.
  // A picture of it, and back as another sprite. Without the menu: the system's dialog would open on somebody's screen.
  const picture = join(dir, "other ship.png");
  const invoke = (name, options) => page.evaluate(([name, options]) => window.__TAURI_INTERNALS__.invoke(name, options), [name, options]);
  const contents = text.replace(/^ +overlay: \w+,\n/m, "");
  await invoke("sprites_export", { contents, sprite: 0, file: picture });
  const [change, added] = await invoke("sprites_import", { contents, after: 0, file: picture });
  assert.equal(added, 1);
  assert(change.text.includes('"OTHER_SHIP"'));
  // Both frames of the sprite, without the overlays that the file still has.
  assert.deepEqual(rows(change.text), [...rows(text).slice(0, 21), ...rows(text).slice(42, 63)]);

  step("the stage: too many sprites on a line");
  await page.getByRole("toolbar", { name: tr("Tools for sprites") }).getByRole("button", { name: tr("Stage") }).click();
  for (let i = 0; i < 4; i++) await page.getByRole("button", { name: S.toStage("SPACE_SHIP") }).click();
  await page.getByText(S.spritesNeeded(8)).waitFor();
  await page.getByRole("button", { name: S.toStage("SPACE_SHIP") }).click();
  await page.getByText(S.crowded(20, 40, 10)).waitFor();
  await shot(page, "16-stage"); await accessible(page, "16-stage");
  // The stage takes its size a moment after the message below it changes.
  let box = null;
  for (let was = undefined; JSON.stringify(box) !== JSON.stringify(was); await page.waitForTimeout(200)) {
    was = box;
    box = await page.locator(".stage canvas").boundingBox();
  }
  const scale = box.width / 384;
  // The fifth goes down.
  // In whole pixels, as the mouse moves: else 60 dots down can become 60.9 and then 61.
  const fifth = [Math.round(box.x + (32 + 20 + 4 * 30 + 10) * scale), Math.round(box.y + (40 + 20 + 10) * scale)];
  await drag(fifth, [fifth[0], fifth[1] + Math.round(60 * scale)]);
  await page.getByText(S.manySprites(10).split(":")[0]).waitFor();
  assert((await saved()).includes('(sprite: "SPACE_SHIP", x: 140, y: 80),'));
  await page.getByRole("toolbar", { name: tr("Tools for sprites") }).getByRole("button", { name: tr("Stage") }).click();

  await page.getByRole("radio", { name: tr("Sprite"), exact: true }).click();
  await paper.focus();
  await page.keyboard.press("p");
  await page.mouse.move(5, 5);
  for (const k of ["ArrowRight", "ArrowRight", " "]) await page.keyboard.press(k);
  assert.equal(rows(await saved())[42][1], "#");
  await page.keyboard.press("Control+z");

  step("the sprite editor: a part that moves, mirrors, invert, a frame's own time, joined sprites");
  const sheetBefore = await saved();
  const sub = async (...path) => {
    await page.getByRole("menubar").getByRole("menuitem", { name: tr("Sprite") }).click();
    // An entry that can have a check mark is a menuitemcheckbox.
    for (const name of path) await page.getByRole("menuitem", { name: starts(name) }).or(page.getByRole("menuitemcheckbox", { name: starts(name) })).click();
  };
  await page.getByRole("button", { name: `+ ${S.newSprite}` }).click();
  await page.locator("dialog input").fill("box");
  await page.keyboard.press("Enter");
  await page.getByRole("option", { name: "BOX" }).waitFor();
  const rowsOf = (text, name) => rows(text.slice(text.indexOf(`name: "${name}"`))).slice(0, 21);
  await paper.focus();
  // Mirrored left and right: one click, two dots.
  await page.keyboard.press("m");
  await page.keyboard.press("p");
  await page.mouse.click(...(await dot(2, 2)));
  await page.keyboard.press("m");
  assert.equal(rowsOf(await saved(), "BOX")[2], "..#..................#..");
  // A part chosen and dragged: it counts where it is let go.
  await page.keyboard.press("a");
  await drag(await dot(1, 1), await dot(3, 3));
  await page.getByText(S.selectionSize(3, 3)).waitFor();
  await drag(await dot(2, 2), await dot(6, 2));
  assert.equal(rowsOf(await saved(), "BOX")[2], "......#..............#..");
  await page.keyboard.press("Escape");
  await page.keyboard.press("i");
  assert.equal(rowsOf(await saved(), "BOX")[2], "######.##############.##");
  await page.keyboard.press("Control+z");
  // The status line and the bytes: the dot at 6, 2 is in byte 6, $02.
  await page.mouse.move(...(await dot(6, 2)));
  await page.getByText(S.byteAt(6, "02", "00000010")).waitFor();
  await page.keyboard.press("y");
  await page.getByRole("table", { name: S.bytesOf("BOX") }).waitFor();
  await page.keyboard.press("y");
  // A frame's own time.
  const ownTime = page.getByLabel(S.frameHold(1), { exact: true });
  await ownTime.fill("7");
  await ownTime.press("Tab");
  await paper.focus();
  assert(/^ +hold: 7,$/m.test(await saved()), "the frame stays 7 pictures");
  await paper.focus();
  await page.keyboard.press("Control+Delete");
  assert.deepEqual(rowsOf(await saved(), "BOX"), Array(21).fill(".".repeat(24)));
  await page.keyboard.press("Control+z");
  // Turned into four frames, and back.
  await sub(S.menu.animation, S.menu.rotateIntoFrames, S.menu.rotateInto(4));
  assert.equal(await page.getByRole("listbox", { name: tr("Frames") }).getByRole("option").count(), 4);
  await paper.focus();
  await page.keyboard.press("Control+z");
  // Two sprites side by side, drawn as one: a line over both, one step to take back.
  await page.getByRole("button", { name: `+ ${S.newSprite}` }).click();
  await page.locator("dialog input").fill("lid");
  await page.keyboard.press("Enter");
  await page.getByRole("option", { name: "LID" }).waitFor();
  await page.getByRole("option", { name: "BOX" }).click();
  await sub(S.menu.joinedSprites, S.menu.twoWide);
  await paper.focus();
  await page.keyboard.press("l");
  await drag(await dot(20, 10, 48), await dot(27, 10, 48));
  let both = await saved();
  assert.deepEqual([rowsOf(both, "BOX")[10], rowsOf(both, "LID")[10]], [".".repeat(20) + "####", "####" + ".".repeat(20)]);
  await page.keyboard.press("y");
  await page.mouse.move(...(await dot(26, 10, 48)));
  await shot(page, "14b-joined");
  await page.keyboard.press("y");
  await page.keyboard.press("Control+z");
  both = await saved();
  assert.deepEqual([rowsOf(both, "BOX")[10], rowsOf(both, "LID")[10]], [".".repeat(24), ".".repeat(24)]);
  await sub(S.menu.joinedSprites, S.menu.oneSprite);
  // The two go again; the file is as before.
  for (const name of ["LID", "BOX"]) {
    await page.getByRole("option", { name }).click();
    await page.getByRole("option", { name }).press("Delete");
    await page.getByRole("option", { name }).waitFor({ state: "detached" });
  }
  await page.getByRole("option", { name: "SPACE_SHIP" }).click();
  assert.equal(await saved(), sheetBefore);

  step("the sprite editor: its menu, its text, and a mistake in it");
  once(await letters(page.getByRole("menubar")), "menu bar with Sprite");
  await page.getByRole("menubar").getByRole("menuitem", { name: tr("Sprite") }).click();
  const own = page.getByRole("menu", { name: tr("Sprite"), exact: true });
  once(await letters(own), "Sprite");
  const drawing = (await own.locator(".keys").allInnerTexts()).filter((k) => k && k !== "▸");
  const spriteSubmenus = [["Tool", tr("Tool")], ["Animation", tr("Animation")], ["Shift", tr("Shift", "Verschieben")]];
  spriteSubmenus.push(["Mirror", plain(S.menu.mirrorWhileDrawing)], ["Swap", plain(S.menu.swapInksMenu)], ["Joined", plain(S.menu.joinedSprites)]);
  for (const [en, name] of spriteSubmenus) {
    await own.getByRole("menuitem", { name: new RegExp(`^${name}`) }).click();
    const sub = page.getByRole("menu", { name, exact: true });
    await sub.waitFor();
    once(await letters(sub), name);
    drawing.push(...(await sub.locator(".keys").allInnerTexts()).filter(Boolean));
    if (en === "Animation") await shot(page, "15-sprite-menu");
    await page.keyboard.press("ArrowLeft");
    await sub.waitFor({ state: "detached" });
  }
  onceWith(drawing, "shortcuts with those for sprites");
  await page.keyboard.press("Escape");
  await page.keyboard.press("F7");
  await page.locator(".view-line", { hasText: "SPACE_SHIP" }).waitFor();
  assert.equal(await page.getByRole("menubar").getByRole("menuitem", { name: tr("Sprite") }).count(), 0);
  await page.locator(".view-line", { hasText: "SPACE_SHIP" }).click();
  await page.keyboard.press("End");
  await page.keyboard.type("!");
  await page.keyboard.press("Shift+F7");
  await page.getByText(S.badSprites).waitFor();
  await page.keyboard.press("F7");
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Shift+F7");
  await paper.waitFor();
  await saved();

  step("a sprite drawn in the IDE moves on the screen");
  writeFileSync(
    main,
    `#![no_std]
#![no_main]
mod assets;
use c64::prelude::*;
c64::main!(start);
fn start() {
    let mut ship = assets::game::SPACE_SHIP.load().figure(Sprite::S0);
    ship.show_at(0, 100);
    loop {
        vic::wait_frames(1);
        ship.move_by(1, 0);
        ship.animate();
        if ship.x() > 300 {
            ship.move_to(0, 100);
        }
    }
}
`,
  );
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await page.locator(".view-line", { hasText: "assets::game::SPACE_SHIP" }).waitFor();
  await page.locator("#rust").filter({ hasText: tr("ready") }).waitFor({ timeout: 180_000 });
  await page.keyboard.press("F5");
  await status(page, tr("The program runs"), 120_000);
  const places = new Set();
  // Loading takes longer when the PC has other work, too.
  const loaded = Date.now() + 60_000;
  for (let i = 0; i < 3; i++) {
    await page.waitForTimeout(1000);
    await page.getByRole("button", { name: tr("Break All") }).click();
    await status(page, tr("Stopped", "Angehalten"));
    const all = await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("debug_read", { bank: "io", first: 0xd000, count: 0x2f }));
    const io = [...new Uint8Array(all)];
    if ((io[0x15] & 3) !== 3) {
      assert(Date.now() < loaded, "the overlay and the sprite aren't shown");
      i--;
      await page.keyboard.press("F5");
      await status(page, tr("The program runs"));
      continue;
    }
    assert.equal(io[0x1c] & 3, 2);
    assert.equal(io[0x26] & 15, 13, "light green, as it was chosen");
    places.add(io[2]);
    await page.keyboard.press("F5");
    await status(page, tr("The program runs"));
  }
  assert(places.size > 1, "the sprite doesn't move");

  step("a changed sprite goes into the running program; the memory map");
  await page.locator(".tab", { hasText: "game.sprites.ron" }).locator("button").first().click();
  await page.keyboard.press("p");
  await page.getByRole("radio", { name: S.inks(true)[0] }).click();
  await page.getByRole("radio", { name: tr("Shared color 2") }).click();
  await drag(await dot(0, 20, 12), await dot(11, 20, 12));
  await page.keyboard.press("Control+s");
  await status(page, S.live(1));
  await page.getByRole("button", { name: tr("Break All") }).click();
  await status(page, tr("Stopped", "Angehalten"));
  const seen = await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("debug_read", { bank: "ram", first: 0xd000, count: 4 * 64 }));
  // Two shapes of the overlay, then two of the sprite: the last row of one of these is full now.
  assert.equal([2, 3].filter((i) => [60, 61, 62].every((b) => seen[i * 64 + b] === 255)).length, 1, JSON.stringify(seen));
  await menu(page, tr("View"), tr("Memory Map"));
  await page.getByRole("cell", { name: tr("Shapes of sprites") }).waitFor();
  await page.getByText("$D000–$D0FF").waitFor();
  await page.getByText(tr("Everything has its place.")).waitFor();
  await shot(page, "17-map");
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await page.keyboard.press("Shift+F5");
  await page.getByRole("button", { name: tr("Start Debugging") }).waitFor();

  step("the map editor: characters, tiles, a map and objects");
  const worldFile = join(projects, "hello-c64/assets/world.tiles.ron");
  await menu(page, tr("Project"), tr("Add New Map"));
  await page.locator("dialog input").fill("world");
  await page.keyboard.press("Enter");
  await page.locator(".tab.active", { hasText: "world.tiles.ron" }).waitFor();
  const savedWorld = async () => {
    await page.keyboard.press("Control+s");
    await page.locator(".tab.active .close", { hasText: "×" }).waitFor();
    return readFileSync(worldFile, "utf8");
  };
  // A character with a frame, which is solid.
  await page.getByRole("button", { name: `+ ${S.character}` }).click();
  const dots = page.locator("canvas.dots");
  const dotAt = async (x, y) => {
    const r = await dots.boundingBox();
    return [r.x + ((x + 0.5) * r.width) / 8, r.y + ((y + 0.5) * r.height) / 8];
  };
  for (const [a, b] of [[[0, 0], [7, 0]], [[7, 0], [7, 7]], [[7, 7], [0, 7]], [[0, 7], [0, 0]]]) await drag(await dotAt(...a), await dotAt(...b));
  await page.getByRole("checkbox", { name: "SOLID" }).check();
  let world = await savedWorld();
  assert(world.includes('(dots: ["########", "#......#", "#......#", "#......#", "#......#", "#......#", "#......#", "########"], flags: ["SOLID"]), // 01'), world);
  // A tile of four of them, brown.
  await page.getByTitle(tr("New Tile"), { exact: true }).click();
  await page.locator("dialog input").fill("wall");
  await page.keyboard.press("Enter");
  const tileCanvas = page.locator("canvas.tile");
  await tileCanvas.waitFor();
  const placeAt = async (x, y) => {
    const r = await tileCanvas.boundingBox();
    return [r.x + ((x + 0.5) * r.width) / 2, r.y + ((y + 0.5) * r.height) / 2];
  };
  for (const [x, y] of [[0, 0], [1, 0], [0, 1], [1, 1]]) await page.mouse.click(...(await placeAt(x, y)));
  await page.getByRole("group", { name: tr("Color of the chosen block") }).getByRole("button", { name: tr("Brown") }).click();
  world = await savedWorld();
  assert(world.includes('(name: "WALL", characters: [1, 1, 1, 1], colors: [Brown]), // 01'), world);
  // The map: wider, smaller on the screen, a floor and some pillars.
  await page.getByLabel(tr("Width")).fill("30");
  await page.keyboard.press("Tab");
  const mapView = page.locator(".designer .level");
  await mapView.focus();
  await page.keyboard.press("Control+Minus");
  await page.getByText("100 %").waitFor();
  const cellAt = async (x, y) => {
    const r = await mapView.boundingBox();
    return [r.x + (x + 0.5) * 16, r.y + (y + 0.5) * 16];
  };
  await page.keyboard.press("b");
  await drag(await cellAt(0, 10), await cellAt(29, 11));
  await page.keyboard.press("p");
  for (const [x, y] of [[4, 6], [11, 7], [18, 5], [25, 8]]) await page.mouse.click(...(await cellAt(x, y)));
  world = await savedWorld();
  const mapRows = [...world.matchAll(/^ +"([0-9A-F ]+)",$/gm)].map((m) => m[1]);
  assert.equal(mapRows.length, 12);
  assert.equal(mapRows[10], Array(30).fill("01").join(" "));
  assert.equal(mapRows[5].split(" ")[18], "01");
  // An object of a kind with a field.
  await menu(page, tr("Map"), tr("New Kind of Objects"));
  await page.locator("dialog input").fill("coin");
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: `+ ${S.newField}` }).click();
  await page.locator("dialog input").fill("value");
  await page.keyboard.press("Enter");
  await mapView.focus();
  await page.keyboard.press("o");
  await page.mouse.click(...(await cellAt(8, 9)));
  await page.getByRole("spinbutton", { name: "value" }).fill("5");
  await page.keyboard.press("Tab");
  world = await savedWorld();
  assert(world.includes('(name: "COIN", fields: [(name: "value", type: U8)]),') && /\(kind: "COIN", x: 13\d, y: 15\d, values: \{"value": 5\}\),/.test(world), world);
  await shot(page, "18-map-editor"); await accessible(page, "18-map-editor");
  await menu(page, tr("View"), tr("Error List"));
  await shot(page, "18b-errors");
  // As the C64 shows it, moved to the right with the arrow keys.
  await mapView.focus();
  await page.keyboard.press("s");
  const preview = page.locator(".preview canvas");
  await preview.waitFor();
  await page.keyboard.down("ArrowRight");
  await page.waitForTimeout(600);
  await page.keyboard.up("ArrowRight");
  const where = Number((await page.locator(".preview p").innerText()).match(/(\d+), 0$/)?.[1]);
  assert(where > 0 && where <= 480 - 304, `the preview is at ${where}`);
  await shot(page, "19-preview"); await accessible(page, "19-preview");
  await page.keyboard.press("Escape");
  await mapView.waitFor();
  // The menu, and the keys of the map editor once.
  once(await letters(page.getByRole("menubar")), "menu bar with Map");
  await page.getByRole("menubar").getByRole("menuitem", { name: tr("Map"), exact: true }).click();
  const mapMenu = page.getByRole("menu", { name: tr("Map"), exact: true });
  once(await letters(mapMenu), "Map");
  const mapKeys = (await mapMenu.locator(".keys").allInnerTexts()).filter((k) => k && k !== "▸");
  await mapMenu.getByRole("menuitem", { name: new RegExp(`^${tr("Tool")}`) }).click();
  const toolMenu = page.getByRole("menu", { name: tr("Tool"), exact: true });
  once(await letters(toolMenu), "Tool of the map");
  mapKeys.push(...(await toolMenu.locator(".keys").allInnerTexts()).filter(Boolean));
  await shot(page, "20-map-menu");
  onceWith(mapKeys, "shortcuts with those for maps");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  step("a level made in the IDE scrolls in VICE");
  writeFileSync(
    main,
    `#![no_std]
#![no_main]
mod assets;
use assets::world::{LEVEL_1, LEVEL_1_COIN};
use c64::prelude::*;
c64::main!(start);
fn start() {
    let mut ship = assets::game::SPACE_SHIP.load().figure(Sprite::S0);
    ship.show();
    let mut view = LEVEL_1.show(0, 0);
    let (mut x, mut right) = (0, true);
    let last = LEVEL_1.width() - 320 + LEVEL_1_COIN[0].value as u16 - 5;
    loop {
        if right { x += 2 } else { x -= 2 }
        if x >= last { right = false }
        if x == 0 { right = true }
        view.scroll_to(x, 0);
        view.place(&mut ship, x + 100, 60);
    }
}
`,
  );
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await page.locator(".view-line", { hasText: "LEVEL_1.show" }).waitFor();
  await page.keyboard.press("F5");
  await status(page, tr("The program runs"), 120_000);
  const screens = new Set();
  const read = (bank, first, count) => page.evaluate(([bank, first, count]) => window.__TAURI_INTERNALS__.invoke("debug_read", { bank, first, count }), [bank, first, count]).then((a) => [...new Uint8Array(a)]);
  const shown = Date.now() + 60_000;
  for (let i = 0; i < 3; i++) {
    await page.waitForTimeout(700);
    await page.getByRole("button", { name: tr("Break All") }).click();
    await status(page, tr("Stopped", "Angehalten"));
    const io = await read("io", 0xd000, 0x2f);
    const screen = 0xc000 + (io[0x18] >> 4) * 0x400;
    const chars = await read("ram", screen, 1000);
    const colors = await read("io", 0xd800, 1000);
    if (screen > 0xc400 || chars[21 * 40] !== 1) {
      // Still loading.
      assert(Date.now() < shown, `no map on the screen at ${screen.toString(16)}`);
      i--;
    } else {
      assert.deepEqual(chars.slice(21 * 40, 21 * 40 + 38), Array(38).fill(1), "the floor");
      assert.deepEqual(colors.slice(21 * 40, 21 * 40 + 38).map((c) => c & 15), Array(38).fill(9), "brown");
      assert.equal(io[0x15] & 3, 3, "the ship is there, too");
      screens.add(`${io[0x16] & 7} ${chars.slice(10 * 40, 12 * 40).join(",")}`);
    }
    await page.keyboard.press("F5");
    await status(page, tr("The program runs"));
  }
  assert(screens.size > 1, "the map doesn't move");
  await menu(page, tr("View"), tr("Memory Map"));
  await page.getByRole("cell", { name: tr("Second screen of the map, for scrolling") }).waitFor();
  await shot(page, "21-level-map");
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await page.keyboard.press("Shift+F5");
  await page.getByRole("button", { name: tr("Start Debugging") }).waitFor();

  step("the image editor: a photo, cleaned up, converted, shown by the program");
  const pictureFile = join(projects, "hello-c64/assets/title.picture.ron");
  await menu(page, tr("Project"), tr("Add New Image"));
  await page.locator("dialog input").fill("title");
  await page.keyboard.press("Enter");
  await page.locator(".tab.active", { hasText: "title.picture.ron" }).waitFor();
  await page.getByText(tr("Every field keeps to the C64's rules.")).waitFor();
  // A photo of our own, a BMP of 200 x 150: a sky that gets lighter, a yellow sun and green hills. The file dialog would open
  // on somebody's screen: the backend gets the file.
  const photo = join(dir, "hills.bmp");
  {
    const [w, h] = [200, 150];
    const bmp = Buffer.alloc(54 + w * h * 3);
    bmp.write("BM");
    for (const [at, v] of [[2, bmp.length], [10, 54], [14, 40], [18, w], [22, h], [34, w * h * 3]]) bmp.writeUInt32LE(v, at);
    bmp.writeUInt16LE(1, 26);
    bmp.writeUInt16LE(24, 28);
    for (let y = 0; y < h; y++)
      for (let x = 0; x < w; x++) {
        const sun = (x - 140) ** 2 + (y - 45) ** 2 < 25 ** 2;
        const hill = y > 100 + Math.sin(x / 20) * 10;
        const [r, g, b] = sun ? [255, 220, 60] : hill ? [40, 140 - y / 2, 50] : [60 + y, 90 + y / 2, 200];
        bmp.set([b, g, r], 54 + ((h - 1 - y) * w + x) * 3);
      }
    writeFileSync(photo, bmp);
  }
  let pictureText = readFileSync(pictureFile, "utf8");
  assert.deepEqual(await invoke("picture_open", { contents: pictureText, file: photo }), { photo: { width: 200, height: 150 } });
  const settings = { target: "multicolor", fit: "fill", brightness: 0, contrast: 0.1, saturation: 0, dither: "bayer4", strength: 1, background: 6, lower: false };
  const taken = await invoke("picture_take", { contents: pictureText, settings, palette: "colodore" });
  const lines = pictureText.split("\n");
  lines.splice(taken.first, taken.end - taken.first, ...taken.text.replace(/\n$/, "").split("\n"));
  writeFileSync(pictureFile, lines.join("\n"));
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  // The window has the file again: the background is blue now.
  await page.waitForFunction(() => document.querySelector(".designer .side select")?.value === "6");
  // Cleaned up: a white line across, with the mouse.
  const image = page.locator("canvas.main");
  await image.focus();
  await page.keyboard.press("Control+Minus");
  await page.getByText("200 %").waitFor();
  const dotOf = async (x, y) => {
    const r = await image.boundingBox();
    return [r.x + ((x + 0.5) * r.width) / 160, r.y + ((y + 0.5) * r.height) / 200];
  };
  await page.keyboard.press("l");
  await page.getByRole("group", { name: tr("Colors") }).getByRole("button", { name: tr("White"), exact: true }).click();
  await drag(await dotOf(0, 20), await dotOf(159, 20));
  const savedPicture = async () => {
    await page.keyboard.press("Control+s");
    await page.locator(".tab.active .close", { hasText: "×" }).waitFor();
    return readFileSync(pictureFile, "utf8");
  };
  pictureText = await savedPicture();
  const pictureRows = (text) => [...text.matchAll(/^ +"([0-9A-F]+)",$/gm)].map((m) => m[1]);
  assert.equal(pictureRows(pictureText)[20], "1".repeat(160), "the line");
  assert(new Set(pictureRows(pictureText).join("")).size > 4, "the photo is there");
  await page.getByText(tr("Every field keeps to the C64's rules.")).waitFor();
  await shot(page, "22-image-editor"); await accessible(page, "22-image-editor");
  // In hires, with the dialog.
  await menu(page, tr("Image"), tr("Convert to Another Mode…"));
  const convertBox = page.locator("dialog[open]");
  await convertBox.locator("label", { hasText: new RegExp(`^${S.target}`) }).locator("select").selectOption("hires");
  await convertBox.locator("label", { hasText: new RegExp(`^${S.dither}(?!${S.strength.slice(S.dither.length)})`) }).locator("select").selectOption("floydSteinberg");
  await convertBox.getByRole("status").filter({ hasText: tr("On the C64") }).waitFor();
  await page.waitForTimeout(300);
  await shot(page, "23-convert"); await accessible(page, "23-convert");
  await convertBox.getByRole("button", { name: tr("Take it") }).click();
  await convertBox.waitFor({ state: "detached" });
  pictureText = await savedPicture();
  assert(pictureText.includes("mode: Hires,") && pictureRows(pictureText)[0].length === 320, "hires now");
  // The menu, and the keys of the image editor once.
  once(await letters(page.getByRole("menubar")), "menu bar with Image");
  await page.getByRole("menubar").getByRole("menuitem", { name: tr("Image"), exact: true }).click();
  const imageMenu = page.getByRole("menu", { name: tr("Image"), exact: true });
  once(await letters(imageMenu), "Image");
  const imageShortcuts = (await imageMenu.locator(".keys").allInnerTexts()).filter((k) => k && k !== "▸");
  for (const name of [tr("Tool"), tr("Mirror"), tr("Stencil"), tr("Brush"), plain(S.menu.pen), plain(S.menu.movePicture), plain(S.menu.reference)]) {
    await imageMenu.getByRole("menuitem", { name: new RegExp(`^${name}`) }).click();
    const sub = page.getByRole("menu", { name, exact: true });
    await sub.waitFor();
    once(await letters(sub), `${name} of the image`);
    imageShortcuts.push(...(await sub.locator(".keys").allInnerTexts()).filter(Boolean));
    await page.keyboard.press("ArrowLeft");
    await sub.waitFor({ state: "detached" });
  }
  await shot(page, "24-image-menu");
  onceWith(imageShortcuts, "shortcuts with those for images");
  await page.keyboard.press("Escape");
  // Moved by a field and back: each row 8 dots further, what went out on the right in on the left.
  await image.focus();
  await page.keyboard.press("Control+Shift+ArrowRight");
  const around = (r, n) => r.slice(-n) + r.slice(0, -n);
  assert.deepEqual(pictureRows(await savedPicture()), pictureRows(pictureText).map((r) => around(r, 8)));
  await page.keyboard.press("Control+z");
  assert.equal(await savedPicture(), pictureText);
  // The status line: the field under the mouse.
  const hiresDot = async (x, y) => {
    const r = await image.boundingBox();
    return [r.x + ((x + 0.5) * r.width) / 320, r.y + ((y + 0.5) * r.height) / 200];
  };
  await page.mouse.move(...(await hiresDot(100, 50)));
  await page.getByText(S.fieldAt(12, 6)).waitFor();
  // A line three dots thick.
  await page.keyboard.press("l");
  await page.locator(".pen select").first().selectOption("3");
  await image.focus();
  await drag(await hiresDot(10, 60), await hiresDot(300, 60));
  const thick = pictureRows(await savedPicture());
  assert([59, 60, 61].every((y) => thick[y].slice(20, 290) === "1".repeat(270)), "three rows of white");
  await page.keyboard.press("Control+z");
  await page.locator(".pen select").first().selectOption("1");
  // Text in the C64's characters as a brush, put down once.
  await image.focus();
  await page.keyboard.press("Shift+T");
  await page.locator("dialog input").fill("HELLO");
  await page.keyboard.press("Enter");
  await page.mouse.click(...(await hiresDot(160, 100)));
  await page.keyboard.press("Escape");
  assert.notEqual(await savedPicture(), pictureText, "the text is in the picture");
  await page.keyboard.press("Control+z");
  assert.equal(await savedPicture(), pictureText);
  // A part by itself, as the menu's dialog would save it; a picture to trace, as Open would read it.
  const part = join(dir, "part.png");
  await invoke("picture_export_part", { contents: pictureText, format: "png", palette: "colodore", file: part, area: [0, 0, 15, 7] });
  assert.deepEqual([...readFileSync(part).subarray(16, 24)], [0, 0, 0, 16, 0, 0, 0, 8]);
  await invoke("picture_export_part", { contents: pictureText, format: "raw", palette: "colodore", file: join(dir, "part.bin"), area: [0, 0, 15, 7] });
  assert.deepEqual([readFileSync(join(dir, "part-bitmap.bin")).length, readFileSync(join(dir, "part-screen.bin")).length], [16, 2]);
  const traced = await page.evaluate(async (file) => {
    const b = await window.__TAURI_INTERNALS__.invoke("picture_reference", { file, palette: "colodore" });
    return [b.byteLength, ...new Uint8Array(b.slice(0, 4))];
  }, photo);
  assert.deepEqual(traced, [4 + 200 * 150 * 4, 200, 0, 150, 0]);
  // What the C64 gets: the same as an Art Studio file of it.
  const art = join(dir, "title.art");
  await invoke("picture_export", { contents: pictureText, format: "artStudio", palette: "colodore", file: art });
  const artBytes = [...readFileSync(art)];
  writeFileSync(
    main,
    `#![no_std]
#![no_main]
mod assets;
c64::main!(start);
fn start() {
    assets::title::PICTURE.show();
    loop {}
}
`,
  );
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await page.locator(".view-line", { hasText: "assets::title::PICTURE" }).waitFor();
  await page.keyboard.press("F5");
  await status(page, tr("The program runs"), 120_000);
  const pictureShown = Date.now() + 60_000;
  for (;;) {
    await page.waitForTimeout(700);
    await page.getByRole("button", { name: tr("Break All") }).click();
    await status(page, tr("Stopped", "Angehalten"));
    const io = await read("io", 0xd000, 0x2f);
    const bitmap = await read("ram", 0xe000, 8000);
    const screen = await read("ram", 0xc000, 1000);
    if ((io[0x11] & 0x20) === 0 || bitmap.join() !== artBytes.slice(2, 8002).join()) {
      assert(Date.now() < pictureShown, "the picture isn't shown");
      await page.keyboard.press("F5");
      await status(page, tr("The program runs"));
      continue;
    }
    assert.equal(io[0x16] & 0x10, 0, "hires");
    assert.deepEqual(screen, artBytes.slice(8002, 9002), "the colors");
    break;
  }
  await menu(page, tr("View"), tr("Memory Map"));
  await page.getByRole("cell", { name: re(/picture/i, /Bild/i) }).first().waitFor();
  await shot(page, "25-picture-map");
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await page.keyboard.press("Shift+F5");
  await page.getByRole("button", { name: tr("Start Debugging") }).waitFor();

  step("the image editor: FLI with a background for each line, a gradient, a program of its own, shown by the SDK");
  await page.locator(".tab", { hasText: "title.picture.ron" }).locator("button").first().click();
  await menu(page, tr("Image"), tr("Convert to Another Mode…"));
  const fliBox = page.locator("dialog[open]");
  await fliBox.locator("label", { hasText: new RegExp(`^${S.target}`) }).locator("select").selectOption("fli");
  await fliBox.getByRole("status").filter({ hasText: tr("On the C64") }).waitFor();
  await page.waitForTimeout(300);
  await fliBox.getByRole("button", { name: tr("Take it") }).click();
  await fliBox.waitFor({ state: "detached" });
  pictureText = await savedPicture();
  assert(pictureText.includes("mode: Fli,") && pictureRows(pictureText)[0].length === 160, "FLI now");
  assert.match(pictureText, /^ {4}backgrounds: "[0-9A-F]{200}",$/m, "a background for each line");
  await page.getByText(S.fliBug.split(" (")[0]).waitFor();
  // A black box at the top, then a gradient in it from black to white; then lines 50 to 60 get a blue background.
  await image.focus();
  await page.keyboard.press("b");
  await page.getByRole("group", { name: tr("Colors") }).getByRole("button", { name: tr("Black"), exact: true }).click();
  await drag(await dotOf(0, 0), await dotOf(159, 40));
  await page.keyboard.press("Shift+F");
  await page.getByRole("group", { name: tr("Colors") }).getByRole("button", { name: tr("White"), exact: true }).click({ button: "right" });
  await drag(await dotOf(12, 20), await dotOf(159, 20));
  await page.keyboard.press("k");
  await page.getByRole("group", { name: tr("Colors") }).getByRole("button", { name: tr("Blue"), exact: true }).click();
  await drag(await dotOf(80, 50), await dotOf(80, 60));
  pictureText = await savedPicture();
  const top = pictureRows(pictureText).slice(0, 41).join("");
  assert(new Set(top).size > 4 && top.includes("1") && top.includes("0"), "the gradient");
  assert.equal(pictureText.match(/backgrounds: "([0-9A-F]+)"/)[1].slice(50, 61), "6".repeat(11), "the lines' background");
  await page.getByText(tr("Every field keeps to the C64's rules.")).waitFor();
  await shot(page, "26-fli");
  // A program of its own, and the file for the SDK.
  const viewer = join(dir, "title.prg");
  await invoke("picture_export", { contents: pictureText, format: "viewer", palette: "colodore", file: viewer });
  assert.equal(readFileSync(viewer).length, 2 + 0x7f40 - 0x0801, "the viewer with the picture up to $7F40");
  const bml = join(dir, "title.bml");
  await invoke("picture_export", { contents: pictureText, format: "fliGraph", palette: "colodore", file: bml });
  const bmlBytes = [...readFileSync(bml)];
  assert.equal(bmlBytes.length, 17474);
  // The SDK's fx::Fli needs the memory from $C000 on: the stack goes below it.
  writeFileSync(
    main,
    `#![no_std]
#![no_main]
mod assets;
c64::main!(start, stack_top = 0xC000);
fn start() {
    assets::title::PICTURE.show();
    loop {}
}
`,
  );
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await page.locator(".view-line", { hasText: "stack_top = 0xC000" }).waitFor();
  await page.keyboard.press("F5");
  await status(page, tr("The program runs"), 120_000);
  const fliShown = Date.now() + 60_000;
  const fliRows = pictureRows(pictureText);
  for (;;) {
    await page.waitForTimeout(700);
    await page.getByRole("button", { name: tr("Break All") }).click();
    await status(page, tr("Stopped", "Angehalten"));
    const io = await read("io", 0xd000, 0x2f);
    const bitmap = await read("ram", 0xe000, 8000);
    if ((io[0x11] & 0x20) === 0 || bitmap.join() !== bmlBytes.slice(0x2502, 0x2502 + 8000).join()) {
      assert(Date.now() < fliShown, "the FLI picture isn't shown");
      await page.keyboard.press("F5");
      await status(page, tr("The program runs"));
      continue;
    }
    assert.deepEqual(await read("ram", 0xc000, 0x2000), bmlBytes.slice(0x502, 0x2502), "the 8 screens");
    // What the C64 shows: every dot, every line with its own colors.
    const screen = await invoke("debug_screen", {});
    const [ix, iy] = screen.inner;
    const wrong = [];
    for (let y = 0; y < 200; y++)
      for (let x = 0; x < 320; x++)
        if (screen.dots[(iy + y) * screen.width + ix + x] !== parseInt(fliRows[y][x >> 1], 16)) wrong.push([x, y]);
    // A stop between the bitmap and the raster table (inside show()) has no colours for each line yet: look again.
    if (wrong.length > 0 && Date.now() < fliShown) {
      await page.keyboard.press("F5");
      await status(page, tr("The program runs"));
      continue;
    }
    assert.equal(wrong.length, 0, `dots that differ, the first: ${JSON.stringify(wrong.slice(0, 8))}`);
    break;
  }
  await menu(page, tr("View"), tr("Memory Map"));
  await page.getByRole("cell", { name: re(/FLI picture/, /FLI-Bild/) }).first().waitFor();
  await shot(page, "27-fli-map");
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await page.keyboard.press("Shift+F5");
  await page.getByRole("button", { name: tr("Start Debugging") }).waitFor();

  step("the tracker: a tune and a sound effect, composed in the IDE, played by a game");
  const songFile = join(projects, "hello-c64/assets/music.song.ron");
  await menu(page, tr("Project"), tr("Add New Music"));
  await page.locator("dialog input").fill("music");
  await page.keyboard.press("Enter");
  await page.locator(".tab.active", { hasText: "music.song.ron" }).waitFor();
  const patterns = page.getByRole("grid", { name: tr("Patterns") });
  await patterns.focus();
  // Notes with the keys of the PC, from row 0 of voice 1: Q to T are C to G an octave above Z.
  await page.keyboard.press("Home");
  for (const k of ["q", "w", "e", "r", "t"]) await page.keyboard.press(k);
  await page.keyboard.press("1");
  // A command in the next row: C0F, the volume.
  for (const k of ["ArrowRight", "ArrowRight", "ArrowRight", "c", "0", "f"]) await page.keyboard.press(k);
  await page.keyboard.press("Control+s");
  await page.locator(".tab.active .close", { hasText: "×" }).waitFor();
  let songText = readFileSync(songFile, "utf8");
  for (const row of ["C-5 01 ...", "D-5 01 ...", "E-5 01 ...", "F-5 01 ...", "G-5 01 ...", "=== .. ...", "... .. C0F"]) assert(songText.includes(`"${row}",`), row);
  // It plays: where each voice is, and how long the player needs. The IDE is silent in this test.
  await page.keyboard.press("Home");
  await page.keyboard.press(" ");
  const raster = page.getByText(re(/cycles \(.* lines\) on average/, /Takte \(.* Zeilen\) im Schnitt/));
  await raster.waitFor();
  await page.locator(".cell.heard").first().waitFor();
  // The piano under the patterns: the notes that sound light up.
  assert.equal(await page.locator(".center > .piano").count(), 1, "the piano is under the patterns");
  await page.locator('.piano button[aria-pressed="true"]').first().waitFor();
  const cycles = Number(re(/(\d+) cycles/, /(\d+) Takte/).exec(await raster.innerText())[1]);
  assert(cycles > 100 && cycles < 3000, `${cycles} cycles`);
  const sizes = re(/(\d+) player, (\d+) song/, /(\d+) Player, (\d+) Song/).exec(await page.getByText(re(/bytes from \$A000/, /Bytes ab \$A000/)).innerText()).slice(1).map(Number);
  await shot(page, "26-tracker"); await accessible(page, "26-tracker");
  await page.keyboard.press("Escape");
  await page.getByText(tr("When something plays")).waitFor({ timeout: 5000 }).catch(() => {});
  // A sound effect from a preset.
  await page.getByRole("tab", { name: tr("Sound effects") }).click();
  await page.getByLabel(tr("To begin with")).selectOption("explosion");
  await page.getByRole("button", { name: tr("New sound effect") }).click();
  await page.getByRole("button", { name: "2: EXPLOSION" }).waitFor();
  await page.getByRole("button", { name: tr("Play"), exact: true }).click();
  await shot(page, "27-effects"); await accessible(page, "27-effects");
  // The menu, and the keys of the tracker once.
  once(await letters(page.getByRole("menubar")), "menu bar with Music");
  await page.getByRole("menubar").getByRole("menuitem", { name: tr("Music"), exact: true }).click();
  const musicMenu = page.getByRole("menu", { name: tr("Music"), exact: true });
  once(await letters(musicMenu), "Music");
  const musicShortcuts = (await musicMenu.locator(".keys").allInnerTexts()).filter((k) => k && k !== "▸");
  for (const name of [tr("New Sound Effect"), tr("MIDI Input")]) {
    await musicMenu.getByRole("menuitem", { name: new RegExp(`^${name}`) }).click();
    const sub = page.getByRole("menu", { name, exact: true });
    await sub.waitFor();
    once(await letters(sub), name);
    await page.keyboard.press("ArrowLeft");
    await sub.waitFor({ state: "detached" });
  }
  await shot(page, "28-music-menu");
  onceWith(musicShortcuts, "shortcuts with those for music");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+s");
  await page.locator(".tab.active .close", { hasText: "×" }).waitFor();
  songText = readFileSync(songFile, "utf8");
  assert(songText.includes('name: "EXPLOSION",'));
  // The game: the tune, and the explosion every second.
  const sid = join(dir, "music.sid");
  await invoke("music_export", { song: songText, file: sid });
  const program = [...readFileSync(sid)].slice(0x7c + 2);
  assert(program.length > sizes[0] + sizes[1], "the explosion is in the exported program");
  writeFileSync(
    main,
    `#![no_std]
#![no_main]
mod assets;
c64::main!(start);
fn start() {
    assets::music::TITLE.play();
    loop {
        c64::vic::wait_frames(50);
        assets::music::EXPLOSION.play();
    }
}
`,
  );
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await page.locator(".view-line", { hasText: "assets::music::TITLE" }).waitFor();
  await page.keyboard.press("F5");
  await status(page, tr("The program runs"), 120_000);
  const musicThere = Date.now() + 60_000;
  for (;;) {
    await page.waitForTimeout(700);
    await page.getByRole("button", { name: tr("Break All") }).click();
    await status(page, tr("Stopped", "Angehalten"));
    const ram = await read("ram", 0xa000, program.length);
    // The player's first bytes, and the song as the tracker wrote it.
    if (ram.slice(0, 9).join() !== program.slice(0, 9).join() || ram.slice(sizes[0]).join() !== program.slice(sizes[0]).join()) {
      assert(Date.now() < musicThere, "the music isn't at $A000");
      await page.keyboard.press("F5");
      await status(page, tr("The program runs"));
      continue;
    }
    break;
  }
  await menu(page, tr("View"), tr("Memory Map"));
  await page.getByRole("cell", { name: re(/Music/, /Musik/) }).first().waitFor();
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await page.keyboard.press("Shift+F5");
  await page.getByRole("button", { name: tr("Start Debugging") }).waitFor();

  step("other formats: export, import, the SID player");
  // The backend, as the menu's file dialogs would call it.
  const sng = join(dir, "music.sng");
  const prg = join(dir, "music.prg");
  const wav = join(dir, "music.wav");
  for (const file of [sng, prg, wav]) await invoke("music_export", { song: songText, file, tune: 0 });
  assert.equal(readFileSync(wav).subarray(0, 4).toString(), "RIFF");
  assert.equal(readFileSync(prg).readUInt16LE(0), 0x0801, "a program that RUN starts");
  const back = await invoke("music_import", { file: sng });
  assert(back.text.includes("tunes:") && ["C-5", "E-5", "G-5"].every((n) => back.text.includes(n)), "the GoatTracker song comes back with its melody");
  const header = await invoke("sid_read", { file: sid });
  assert.equal(header.name, "TITLE");
  const analysis = await invoke("sid_analyse", { file: sid, tune: 0, seconds: 5 });
  assert(analysis.frames > 0 && analysis.notes.some((n) => n > 0), "the analysis heard notes");
  // A SID file in the project opens in the SID player, which plays it.
  writeFileSync(join(projects, "hello-c64/music.sid"), readFileSync(sid));
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  await page.getByRole("treeitem", { name: "music.sid" }).click();
  const player = page.locator(".tab.active", { hasText: "music.sid" });
  await player.waitFor();
  await page.getByRole("button", { name: tr("Play Tune"), exact: true }).click();
  await page.getByRole("button", { name: tr("Stop", "Stopp"), exact: true }).first().waitFor();
  await page.getByRole("button", { name: tr("Analyse"), exact: true }).click();
  await page.getByRole("region", { name: tr("What the player does") }).waitFor({ timeout: 30_000 });
  await shot(page, "29-sid-player"); await accessible(page, "29-sid-player");
  await player.locator(".close").click();
  await player.waitFor({ state: "detached" });
  // The formats, from the tracker's menu.
  await page.locator(".tab", { hasText: "music.song.ron" }).locator("button").first().click();
  await menu(page, tr("Music"), tr("Song Formats…"));
  await page.locator("dialog").getByRole("cell", { name: tr("CheeseCutter 2 (.ct)") }).waitFor();
  await shot(page, "30-song-formats");
  await page.locator("dialog").getByRole("button", { name: tr("OK") }).click();

  step("a build can be stopped");
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await editor().focus();
  await page.keyboard.press("Control+End");
  await page.keyboard.type("// more");
  await page.keyboard.press("Control+F5");
  await page.getByRole("toolbar").getByRole("button", { name: tr("Stop", "Abbrechen") }).click();
  await status(page, S.stopped);

  step("lessons: a quiz, an exercise that fails its check and then passes, a change that Claude proposes");
  await menu(page, tr("Help"), tr("Courses"));
  const lessons = page.getByRole("region", { name: tr("Lessons") });
  await lessons.getByRole("button", { name: S.continueAt(tr("Your first program", "Dein erstes Programm")) }).click();
  await lessons.getByRole("button", { name: tr("4. Which part?", "4. Welcher Teil?") }).click();
  await lessons.getByRole("radio").nth(0).check();
  await lessons.getByRole("button", { name: tr("Answer") }).click();
  await lessons.getByText(tr("Not quite. Try again.")).waitFor();
  await lessons.getByRole("radio").nth(1).check();
  await lessons.getByRole("button", { name: tr("Answer") }).click();
  await lessons.getByText(tr("Right."), { exact: true }).waitFor();
  await lessons.getByRole("button", { name: tr("6. Your turn", "6. Du bist dran") }).click();
  await lessons.getByRole("button", { name: tr("Open the exercise") }).click();
  const exercise = join(projects, "first-program/src/main.rs");
  await page.locator(".tab.active", { hasText: "main.rs" }).waitFor();
  await page.getByRole("treeitem", { name: "lesson.toml" }).waitFor();
  // As it is, the check fails, with what is wrong and a first hint.
  await menu(page, tr("Build"), tr("Check Exercise"));
  await status(page, S.failedSome(1, 1).replace(/^1 \D+ 1 /, ""), 240_000);
  await lessons.getByText(re("The border should be red (2), but it is light blue (14).", /sollte \S+ \(2\) sein, ist aber \S+ \(14\)/i)).waitFor();
  await lessons.locator(".hints li").first().waitFor();
  await shot(page, "31-lessons"); await accessible(page, "31-lessons");
  // Corrected, as the person would do it.
  writeFileSync(exercise, readFileSync(join(courses, "basics/first-program/solution/src/main.rs"), "utf8"));
  // The file in the editor is unchanged: back in the window, the IDE takes the new one.
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  await page.getByText('println!("I can code");').waitFor();
  await lessons.getByRole("button", { name: tr("Check"), exact: true }).click();
  await lessons.getByText(tr("Everything is as the lesson asks. Well done!")).waitFor({ timeout: 240_000 });
  // The first exercise that passes earns a badge.
  await page.locator("dialog").getByText(S.badgeEarned(tr("First Check", "Erster Check"))).waitFor();
  await page.locator("dialog").getByRole("button", { name: tr("OK") }).click();
  // Claude proposes a change through the MCP server; the person sees it and accepts it.
  const lessonFile = join(courses, "basics/01-first-program.md");
  const lessonBefore = readFileSync(lessonFile, "utf8");
  const lessonAfter = lessonBefore.replace("This is all of it.", "This is the whole program.");
  const said = await new Promise((done, fail) => {
    const mcp = spawn(MCP, ["--courses", courses, "--settings", config], { stdio: ["pipe", "pipe", "inherit"] });
    let out = "";
    mcp.stdout.on("data", (d) => {
      out += d;
      if (out.split("\n").length > 2) mcp.stdin.end();
    });
    mcp.on("error", fail);
    mcp.on("exit", () => done(out.trim().split("\n").map((l) => JSON.parse(l))));
    const send = (m) => mcp.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", ...m })}\n`);
    send({ id: 1, method: "initialize", params: { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "e2e", version: "1" } } });
    send({ method: "notifications/initialized" });
    const files = [{ path: "basics/01-first-program.md", text: lessonAfter }];
    send({ id: 2, method: "tools/call", params: { name: "learning_update", arguments: { id: "first-program", summary: "A plainer sentence", files } } });
  });
  assert.equal(said[1].result.isError, false, said[1].result.content[0].text);
  assert.equal(readFileSync(lessonFile, "utf8"), lessonBefore, "nothing changes before somebody accepts it");
  await lessons.getByRole("button", { name: tr("All courses") }).first().click();
  await lessons.getByText("A plainer sentence").waitFor();
  await lessons.getByRole("button", { name: tr("Review") }).click();
  const review = page.getByRole("region", { name: S.reviewTitle("first-program") });
  await review.locator(".monaco-diff-editor").waitFor();
  await shot(page, "32-review"); await accessible(page, "32-review");
  await review.getByRole("button", { name: tr("Accept") }).click();
  await review.waitFor({ state: "detached" });
  assert.equal(readFileSync(lessonFile, "utf8"), lessonAfter);

  step("closing asks about unsaved work");
  await editor().focus();
  await page.keyboard.type("// and more");
  assert.equal(now.noise.join("\n"), "");
  await menu(page, tr("File"), tr("Exit"));
  await page.locator("dialog").getByRole("button", { name: tr("Save"), exact: true }).click();
  for (let i = 0; !readFileSync(exercise, "utf8").includes("// and more"); i++) {
    assert(i < 50, "it wasn't saved");
    await new Promise((r) => setTimeout(r, 100));
  }
  assert.deepEqual(barriers, [], `barriers for people who use a screen reader, the keyboard or a magnifier:\n${barriers.join("\n")}`);
  // Exit closes the window: that may be heard already.
  assert.equal(now.noise.filter((n) => n !== "the page closed" && !n.startsWith("disconnected after")).join("\n"), "");
  console.log(`started in ${startups.join(", ")} ms`);
  console.log("ok");
} catch (e) {
  if (now) {
    await now.page.screenshot({ path: join(SHOTS ?? dir, "failed.png") }).catch(() => {});
    console.log(now.noise.join("\n"));
    console.log(`picture: ${join(SHOTS ?? dir, "failed.png")}`);
  }
  console.error(e);
  process.exitCode = 1;
} finally {
  clearTimeout(watchdog);
  await now?.browser.close().catch(() => {});
  now?.app.kill();
  await now?.ended;
  closeVice();
  if (!process.exitCode) rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
}

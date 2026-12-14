// Drives the real IDE: the real window, compiler and VICE. Needs what a user needs, so it
// runs only on request: scripts/check.ps1 -All
//
// CC_APP: the program. CC_SDK: the SDK. CC_VICE: VICE 3.10. CC_SHOTS: a folder for pictures.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync, existsSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { chromium } from "playwright-core";

const root = resolve(import.meta.dirname, "../..");
const APP = process.env.CC_APP ?? join(root, "target/release/clockcycle-ide.exe");
const SDK = process.env.CC_SDK ?? resolve(root, "../c64power/c64-rs");
// People choose the whole folder of VICE, not `bin` in it.
const VICE = process.env.CC_VICE && (basename(process.env.CC_VICE) === "bin" ? dirname(process.env.CC_VICE) : process.env.CC_VICE);
const SHOTS = process.env.CC_SHOTS;
const dir = mkdtempSync(join(tmpdir(), "ccide-"));
const config = join(dir, "config");
const projects = join(dir, "projects");
mkdirSync(config);
mkdirSync(projects);

const port = await new Promise((done) => {
  const s = createServer().listen(0, "127.0.0.1", () => {
    const { port } = s.address();
    s.close(() => done(port));
  });
});

/** The variables that a program gets from Windows when a person starts it. Those of the shell that
 *  runs this test once hid that VICE 3.10 wasn't found. */
function variables() {
  if (process.platform !== "win32") return process.env;
  const session = /^(appdata|localappdata|userprofile|username|userdomain|homedrive|homepath|computername|systemroot|systemdrive|programdata|programfiles.*|commonprogram.*|public|allusersprofile)$/i;
  const script = `$v = @{}; foreach ($s in 'Machine', 'User') { $e = [Environment]::GetEnvironmentVariables($s); foreach ($k in $e.Keys) { if ($k -eq 'Path' -and $v.Path) { $v.Path += ';' + $e[$k] } else { $v[[string]$k] = [string]$e[$k] } } }; $v | ConvertTo-Json -Compress`;
  const own = JSON.parse(execFileSync("powershell.exe", ["-NoProfile", "-Command", script], { encoding: "utf8" }));
  return { ...own, ...Object.fromEntries(Object.entries(process.env).filter(([k]) => session.test(k))) };
}
const environment = variables();

async function start() {
  const app = spawn(APP, [], {
    env: {
      ...environment,
      CLOCKCYCLE_TEST: config,
      CLOCKCYCLE_VICE_OPTIONS: "-minimized -sounddev dummy",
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
  now = await start();
  let { page } = now;
  await page.getByRole("heading", { name: "Setup" }).waitFor();
  await page.getByText("Choose the folder of the C64 SDK.").waitFor();
  await shot(page, "1-setup");

  step("settings from before: a new project");
  await crash();
  writeFileSync(join(config, "settings.json"), JSON.stringify({ sdk: SDK, vice: VICE ?? null, projects }));
  now = await start();
  page = now.page;
  if (!(await page.getByRole("heading", { name: "Setup" }).isVisible())) await page.getByRole("button", { name: "Setup" }).click();
  await page.getByText(/^VICE \d+\.\d+ in /).waitFor({ timeout: 20_000 });
  await page.getByRole("button", { name: "Close", exact: true }).click();
  await menu(page, "File", "New Project");
  await page.locator("label:has(input[value=hello]) img").waitFor();
  await shot(page, "2-new");
  await page.locator("#project-name").fill("Bad Name");
  assert(await page.getByRole("button", { name: "Create project" }).isDisabled());
  await page.locator("#project-name").fill("hello-c64");
  await page.getByRole("button", { name: "Create project" }).click();

  step("one click: it is built and runs in VICE");
  const main = join(projects, "hello-c64/src/main.rs");
  await page.getByText("What is your name").waitFor();
  await page.getByRole("toolbar").getByRole("button", { name: "Run in VICE" }).click();
  await status(page, "Running in VICE", 120_000);
  assert(existsSync(join(projects, "hello-c64/build/hello-c64.prg")));
  await page.getByRole("tab", { name: "Size" }).click();
  await page.getByText("What takes the space").waitFor();
  await shot(page, "3-running");

  step("rust-analyzer gets ready and knows the SDK");
  await page.locator("#rust").filter({ hasText: "ready" }).waitFor({ timeout: 180_000 });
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
  await page.getByRole("tab", { name: /Error List/ }).click();
  const problem = page.locator(".all button", { hasText: /mismatched types|expected u8/ }).first();
  await problem.waitFor();
  await page.keyboard.press("F5");
  await status(page, "Not built");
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
  await page.keyboard.press("F5");
  await status(page, "Running in VICE", 120_000);
  assert.equal(readFileSync(main, "utf8"), good);

  step("menus: every letter and every shortcut once, and no command palette");
  const bar = page.getByRole("menubar");
  const letters = async (box) => (await box.locator("u").allInnerTexts()).map((x) => x.toLowerCase());
  const once = (all, what) => assert.deepEqual(all.filter((x, i) => all.indexOf(x) !== i), [], `${what}: twice`);
  once(await letters(bar), "menu bar");
  const keys = [];
  await editor().focus();
  await page.keyboard.press("Alt+f");
  for (const name of ["File", "Edit", "View", "Project", "Build", "Debug", "Tools", "Window", "Help"]) {
    const open = page.getByRole("menu", { name, exact: true });
    await open.waitFor();
    assert.equal(await page.getByRole("menu").count(), 1);
    assert.equal(await page.evaluate(() => document.activeElement.closest("[role=menu]")?.getAttribute("aria-label")), name);
    once(await letters(open), name);
    keys.push(...(await open.locator(".keys").allInnerTexts()).filter((k) => k && k !== "▸"));
    if (name === "Edit") await shot(page, "9-menu");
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
  const context = page.getByRole("menu", { name: "Editor" });
  await context.getByRole("menuitem", { name: "Go to Definition" }).waitFor();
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
  await page.keyboard.press("F10");
  await page.keyboard.press("e");
  await page.keyboard.press("g");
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
  await menu(page, "Edit", "Uncomment Selection");
  await page.locator(".view-line", { hasText: /^fn\sstart/ }).waitFor();
  await page.keyboard.press("Control+s");
  await page.locator(".tab.active .close", { hasText: "×" }).waitFor();
  assert.equal(readFileSync(main, "utf8"), good);

  step("windows can be closed and come back from the menu");
  await page.getByRole("button", { name: "Close Project Explorer" }).click();
  await page.getByRole("tree").waitFor({ state: "detached" });
  await menu(page, "View", "Project Explorer");
  await page.getByRole("tree").waitFor();
  await page.getByRole("button", { name: "Close the lower windows" }).click();
  await page.getByRole("tab", { name: "Output" }).waitFor({ state: "detached" });
  await menu(page, "View", "Program Size");
  await page.getByText("What takes the space").waitFor();
  await page.getByRole("tab", { name: /Error List/ }).click();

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

  step("completion from the SDK");
  await type(line, "\nc64::");
  await page.locator(".suggest-widget:visible .monaco-list-row").first().waitFor();
  await shot(page, "6-completion");
  await page.keyboard.press("Escape");
  await page.keyboard.type("// unsaved work");
  await page.locator(".tab.active .close", { hasText: "●" }).waitFor();

  step("a crash: unsaved work comes back");
  const journal = join(projects, "hello-c64/.clockcycle/recovery");
  for (let i = 0; !existsSync(journal) || !readdirSync(journal).some((f) => readFileSync(join(journal, f), "utf8").includes("unsaved work")); i++) {
    assert(i < 50, "nothing in the journal");
    await page.waitForTimeout(100);
  }
  assert.equal(now.noise.join("\n"), "");
  await crash();
  now = await start();
  page = now.page;
  await page.locator("button.recent").first().click();
  await page.getByRole("heading", { name: "Unsaved work was found" }).waitFor();
  await page.getByRole("button", { name: "Bring back" }).click();
  await page.getByText("// unsaved work").waitFor();
  await shot(page, "7-recovered");

  step("another program changes the file, too: the person decides");
  writeFileSync(main, `// from outside\n${good}`);
  await page.keyboard.press("Control+s");
  await page.getByRole("button", { name: "Take the other one" }).click();
  await page.getByText("// from outside").waitFor();
  assert.equal(await page.locator(".tab.active .close").innerText(), "×");

  step("files: new, rename");
  await page.getByRole("treeitem", { name: "main.rs" }).click();
  await menu(page, "Project", "Add New File");
  await page.locator("dialog input").fill("irq.s");
  await page.keyboard.press("Enter");
  await page.locator(".tab.active", { hasText: "irq.s" }).waitFor();
  await page.getByRole("treeitem", { name: "irq.s" }).click();
  await page.getByRole("treeitem", { name: "irq.s" }).press("F2");
  await page.locator("dialog input").fill("raster.s");
  await page.keyboard.press("Enter");
  await page.locator(".tab.active", { hasText: "raster.s" }).waitFor();
  assert(existsSync(join(projects, "hello-c64/src/raster.s")) && !existsSync(join(projects, "hello-c64/src/irq.s")));
  step("a second file: rename works in both, formatting too");
  // Written by another program; the window sees it when it gets the focus.
  writeFileSync(join(projects, "hello-c64/src/level.rs"), "pub fn  apples( ) -> u8 {3}\n");
  writeFileSync(main, `mod level;\n${good.replace("1..=5u8", "1..=level::apples()")}`.replace(/^mod level;\n([\s\S]*?)(use c64)/, "$1mod level;\n$2"));
  await page.evaluate(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "tauri://focus", payload: null }));
  await page.getByRole("treeitem", { name: "level.rs" }).click();
  await page.locator(".tab.active", { hasText: "level.rs" }).waitFor();
  await page.locator("#rust").filter({ hasText: "ready" }).waitFor({ timeout: 180_000 });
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

  step("a jump into the SDK: to look at only");
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await page.locator(".view-line", { hasText: "set_text_color" }).locator("span", { hasText: "set_text_color" }).last().click();
  await page.keyboard.press("F12");
  await page.locator(".tab.active", { hasText: "to look at only" }).waitFor();
  await page.keyboard.type("x");
  assert.equal(await page.locator(".tab.active .close").innerText(), "×");
  await shot(page, "8-sdk");

  step("a build can be stopped");
  await page.locator(".tab", { hasText: "main.rs" }).locator("button").first().click();
  await editor().focus();
  await page.keyboard.press("Control+End");
  await page.keyboard.type("// more");
  await page.keyboard.press("F5");
  await page.getByRole("toolbar").getByRole("button", { name: "Stop" }).click();
  await status(page, "Stopped");

  step("closing asks about unsaved work");
  await editor().focus();
  await page.keyboard.type("// and more");
  await menu(page, "File", "Exit");
  await page.locator("dialog").getByRole("button", { name: "Save", exact: true }).click();
  for (let i = 0; !readFileSync(main, "utf8").includes("// and more"); i++) {
    assert(i < 50, "it wasn't saved");
    await new Promise((r) => setTimeout(r, 100));
  }
  assert.equal(now.noise.join("\n"), "");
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

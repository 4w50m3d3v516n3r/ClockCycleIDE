import { describe, expect, it, vi } from "vitest";
import { isSubmenu, parts, type Item } from "./menu";

vi.stubGlobal("localStorage", { getItem: () => null, setItem: () => undefined });
// The menus don't need the editor, which needs a browser: something that takes every call.
const anything: object = new Proxy(function () {}, { get: (_, key) => (key === "then" ? undefined : anything), apply: () => anything, construct: () => anything });
vi.mock("./monaco", () => ({ monaco: anything }));
vi.mock("monaco-editor", () => anything);

// In every menu, the menu bar and the context menus, each underlined letter once: Alt and the letter must find one entry.
describe.each(["en", "de"])("the menus in %s", (language) => {
  it("underline each letter once", async () => {
    vi.resetModules();
    const strings = await import("./strings");
    strings.chooseLanguage(language);
    const { allMenuBars, editorMenu, marginMenu } = await import("./commands");
    const twice: string[] = [];
    const look = (where: string, items: readonly Item[]) => {
      const seen = new Map<string, string>();
      for (const i of items) {
        if (i === "-") continue;
        const [, letter] = parts(i.label);
        const name = i.label.replace("&", "");
        // Some have none, as in Visual Studio.
        const key = letter.toLowerCase();
        if (key && seen.has(key)) twice.push(`${where}: ${seen.get(key)} and ${name} both underline ${letter}`);
        else if (key) seen.set(key, name);
        if (isSubmenu(i)) look(`${where} > ${name}`, i.items());
      }
    };
    for (const bar of allMenuBars()) look("menu bar", bar);
    look("the editor's context menu", editorMenu);
    look("the margin's context menu", marginMenu);
    // Their entries as FileTree.svelte and Workbench.svelte have them.
    const { t } = strings;
    const entries = (labels: string[]): Item[] => labels.map((label) => ({ label, run: () => undefined }));
    look("Project Explorer's context menu", entries([t.startInVice, t.menu.newFile, t.menu.newFolder, t.openInExplorer, t.copyFullPath, t.rename, t.removeEntry]));
    look("a tab's context menu", entries([t.closeTab, t.closeOthers, t.closeAllTabs, t.copyFullPath, t.openContainingFolder]));
    expect([...new Set(twice)]).toEqual([]);
  });
});

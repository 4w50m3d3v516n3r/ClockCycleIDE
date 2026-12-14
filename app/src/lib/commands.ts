// Everything the IDE can do, once: the menus, the toolbar and the shortcuts are made from this.
// The order of the menus and the keys are those of Visual Studio.
import { getVersion } from "@tauri-apps/api/app";
import { dialogs } from "./dialog.svelte";
import { baseName } from "./format";
import { ide } from "./ide.svelte";
import { language } from "./language.svelte";
import type { Command, Item, Submenu } from "./menu";
import { t } from "./strings";

const m = t.menu;
const open = () => !!ide.project && ide.page === "main";
const file = () => open() && !!ide.active;
const own = () => file() && ide.active!.path !== null;
const idle = () => open() && !ide.busy;

/** Something that Monaco does. */
function inEditor(label: string, action: string, more: Partial<Command> = {}): Command {
  return {
    label,
    enabled: file,
    run: () => {
      ide.editor?.focus();
      ide.editor?.trigger("menu", action, null);
    },
    ...more,
  };
}

const c = {
  newProject: { label: m.newProject, keys: ["ctrl+shift+n"], icon: "newProject", enabled: () => ide.ready && !ide.busy, run: () => (ide.page = "new") },
  openProject: { label: m.openProject, keys: ["ctrl+shift+o"], icon: "open", enabled: () => ide.ready && !ide.busy, run: () => ide.chooseProject() },
  close: { label: m.close, keys: ["ctrl+f4", "ctrl+w"], enabled: file, run: () => ide.closeTab(ide.active!) },
  closeProject: { label: m.closeProject, enabled: open, run: () => ide.closeProject() },
  save: { label: m.save, keys: ["ctrl+s"], icon: "save", enabled: () => own() && ide.active!.dirty, run: () => ide.save() },
  saveAll: { label: m.saveAll, keys: ["ctrl+shift+s"], icon: "saveAll", enabled: () => open() && ide.tabs.some((d) => d.dirty), run: () => ide.saveAll() },
  exit: { label: m.exit, keys: ["alt+f4"], ownKeys: true, run: () => ide.exit() },

  undo: inEditor(m.undo, "undo", { keys: ["ctrl+z"], ownKeys: true, icon: "undo", enabled: own }),
  redo: inEditor(m.redo, "redo", { keys: ["ctrl+y"], ownKeys: true, icon: "redo", enabled: own }),
  cut: inEditor(m.cut, "editor.action.clipboardCutAction", { keys: ["ctrl+x"], ownKeys: true, enabled: own }),
  copy: inEditor(m.copy, "editor.action.clipboardCopyAction", { keys: ["ctrl+c"], ownKeys: true }),
  paste: inEditor(m.paste, "editor.action.clipboardPasteAction", { keys: ["ctrl+v"], ownKeys: true, enabled: own }),
  selectAll: inEditor(m.selectAll, "editor.action.selectAll", { keys: ["ctrl+a"], ownKeys: true }),
  find: inEditor(m.find, "actions.find", { keys: ["ctrl+f"], icon: "find" }),
  replace: inEditor(m.replace, "editor.action.startFindReplaceAction", { keys: ["ctrl+h"], enabled: own }),
  goToLine: { label: m.goToLine, keys: ["ctrl+g"], enabled: file, run: () => ide.goToLine() },
  goToDefinition: inEditor(m.goToDefinition, "editor.action.revealDefinition", { keys: ["f12"] }),
  findReferences: inEditor(m.findReferences, "editor.action.goToReferences", { keys: ["shift+f12"] }),
  rename: inEditor(m.rename, "editor.action.rename", { keys: ["ctrl+r ctrl+r"], enabled: own }),
  format: inEditor(m.format, "editor.action.formatDocument", { keys: ["ctrl+k ctrl+d"], enabled: own }),
  comment: inEditor(m.comment, "editor.action.addCommentLine", { keys: ["ctrl+k ctrl+c"], icon: "comment", enabled: own }),
  uncomment: inEditor(m.uncomment, "editor.action.removeCommentLine", { keys: ["ctrl+k ctrl+u"], icon: "uncomment", enabled: own }),
  complete: inEditor(m.complete, "editor.action.triggerSuggest", { keys: ["ctrl+space"], ownKeys: true, enabled: own }),
  quickActions: inEditor(m.quickActions, "editor.action.quickFix", { keys: ["ctrl+."], enabled: own }),

  files: { label: m.files, keys: ["ctrl+alt+l"], enabled: open, run: () => ide.showFiles() },
  problems: { label: m.problems, enabled: open, run: () => ide.showPanel("problems") },
  output: { label: m.output, keys: ["ctrl+alt+o"], enabled: open, run: () => ide.showPanel("output") },
  size: { label: m.size, enabled: open, run: () => ide.showPanel("size") },
  nextProblem: inEditor(m.nextProblem, "editor.action.marker.nextInFiles", { keys: ["f8"] }),
  previousProblem: inEditor(m.previousProblem, "editor.action.marker.prevInFiles", { keys: ["shift+f8"] }),
  toolbar: { label: m.toolbar, checked: () => ide.view.toolbar, run: () => ide.changeView({ toolbar: !ide.view.toolbar }) },

  newFile: { label: m.newFile, keys: ["ctrl+shift+a", "ctrl+n"], icon: "newFile", enabled: open, run: () => ide.add(false) },
  newFolder: { label: m.newFolder, enabled: open, run: () => ide.add(true) },
  settings: { label: m.settings, enabled: open, run: () => ide.open("project.toml") },
  cargo: { label: m.cargo, enabled: open, run: () => ide.open("Cargo.toml") },

  build: { label: m.build, keys: ["ctrl+shift+b"], icon: "build", enabled: idle, run: () => ide.build(false) },
  stop: { label: m.stop, keys: ["ctrl+cancel", "shift+f5"], icon: "stop", enabled: () => open() && ide.busy === "building", run: () => ide.cancel() },
  run: { label: m.run, keys: ["f5", "ctrl+f5"], icon: "run", enabled: idle, run: () => ide.build(true) },

  setup: { label: m.setup, enabled: () => ide.page !== "setup", run: () => (ide.page = "setup") },
  restartRust: { label: m.restartRust, enabled: open, run: () => language.restart() },

  nextTab: { label: m.nextTab, keys: ["ctrl+tab"], enabled: () => open() && ide.tabs.length > 1, run: () => ide.nextTab(1) },
  previousTab: { label: m.previousTab, keys: ["ctrl+shift+tab"], enabled: () => open() && ide.tabs.length > 1, run: () => ide.nextTab(-1) },
  closeAll: { label: m.closeAll, enabled: file, run: () => ide.closeAll() },

  about: { label: m.about, run: async () => dialogs.tell(t.app, t.aboutText(await getVersion())) },
} satisfies Record<string, Command>;

export const commands: Record<keyof typeof c, Command> = c;

/** With numbers to press, as Visual Studio does it. */
const numbered = (i: number, text: string) => (i < 9 ? `&${i + 1} ${text}` : text);

const recent: Submenu = {
  label: m.recent,
  items: () => {
    const all = ide.config?.recent ?? [];
    if (!all.length) return [{ label: m.none, enabled: () => false, run: () => {} }];
    return all.map((dir, i): Item => ({ label: numbered(i, `${baseName(dir)} (${dir})`), enabled: c.openProject.enabled, run: () => ide.openProject(dir) }));
  },
};

const openFiles = (): Item[] =>
  open() && ide.tabs.length ? ["-", ...ide.tabs.map((d, i): Item => ({ label: numbered(i, d.name), checked: () => ide.active === d, run: () => (ide.active = d) }))] : [];

export const menus: Submenu[] = [
  { label: m.fileMenu, items: () => [c.newProject, c.openProject, recent, "-", c.close, c.closeProject, "-", c.save, c.saveAll, "-", c.exit] },
  {
    label: m.editMenu,
    items: () => [
      ...[c.undo, c.redo, "-", c.cut, c.copy, c.paste, "-", c.selectAll, "-", c.find, c.replace, c.goToLine, "-"] as const,
      ...[c.goToDefinition, c.findReferences, c.rename, "-", c.format, c.comment, c.uncomment, "-", c.complete, c.quickActions] as const,
    ],
  },
  { label: m.viewMenu, items: () => [c.files, c.problems, c.output, c.size, "-", c.nextProblem, c.previousProblem, "-", c.toolbar] },
  { label: m.projectMenu, items: () => [c.newFile, c.newFolder, "-", c.settings, c.cargo] },
  { label: m.buildMenu, items: () => [c.build, c.stop] },
  { label: m.debugMenu, items: () => [c.run] },
  { label: m.toolsMenu, items: () => [c.setup, c.restartRust] },
  { label: m.windowMenu, items: () => [c.nextTab, c.previousTab, c.closeAll, ...openFiles()] },
  { label: m.helpMenu, items: () => [c.about] },
];

/** For a click with the right button in the editor. */
export const editorMenu: Item[] = [
  ...[c.quickActions, c.rename, "-", c.goToDefinition, c.findReferences, "-"] as const,
  ...[c.cut, c.copy, c.paste, "-", c.comment, c.uncomment, c.format] as const,
];

export const toolbar: (Command | "-")[] = [
  ...[c.newProject, c.openProject, c.save, c.saveAll, "-", c.undo, c.redo, "-", c.newFile, c.find, "-"] as const,
  ...[c.comment, c.uncomment, "-", c.run, c.build, c.stop] as const,
];

export const everything = (): Command[] => Object.values(c);

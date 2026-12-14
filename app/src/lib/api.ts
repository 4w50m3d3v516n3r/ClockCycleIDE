// The commands of the Rust side (src-tauri/src/commands.rs) and their types.
import { Channel, invoke } from "@tauri-apps/api/core";

export interface Template {
  name: string;
  about: string;
  /** A PNG in base64. */
  picture: string;
}

export interface Environment {
  linux: string[] | null;
  distro: string;
  sdk: string | null;
  sdkProblem: string | null;
  compiler: boolean;
  vice: { path: string; version: [number, number] } | null;
  viceOk: boolean;
  templates: Template[];
  problem: string | null;
}

export interface Config {
  sdk: string | null;
  vice: string | null;
  distro: string | null;
  projects: string | null;
  recent: string[];
  fontSize: number | null;
}

export interface Entry {
  name: string;
  path: string;
  modified: number;
  children: Entry[] | null;
}

export interface Unsaved {
  path: string;
  text: string;
  base: string;
}

export interface Opened {
  name: string;
  dir: string;
  hostDir: string;
  tree: Entry[];
  lost: Unsaved[];
}

export interface Text {
  text: string;
  base: string;
}

export type Level = "error" | "warning" | "note";

export interface Place {
  file: string;
  line: number;
  column: number;
  endLine: number;
  endColumn: number;
}

export interface Diagnostic {
  level: Level;
  message: string;
  code: string | null;
  rendered: string;
  place: Place | null;
}

export interface Memory {
  start: number;
  fileEnd: number;
  end: number;
  limit: number;
  high: number;
  zeroPage: number;
  zeroPageSize: number;
  parts: { name: string; size: number }[];
  symbols: { name: string; address: number; size: number }[];
  problem: string | null;
}

export interface Built {
  name: string;
  prg: string;
  d64: string | null;
  elf: string;
  memory: Memory;
  milliseconds: number;
}

export type BuildEvent = { event: "log"; text: string } | ({ event: "diagnostic" } & Diagnostic);

function channel<T>(on: (message: T) => void): Channel<T> {
  const c = new Channel<T>();
  c.onmessage = on;
  return c;
}

export const api = {
  environment: () => invoke<Environment>("environment"),
  config: () => invoke<Config>("config_get"),
  setConfig: (config: Config) => invoke<Config>("config_set", { config }),
  installCompiler: (on: (e: BuildEvent) => void) => invoke<void>("install_compiler", { on: channel(on) }),
  createProject: (parent: string, name: string, template: string) => invoke<string>("project_create", { parent, name, template }),
  openProject: (dir: string) => invoke<Opened>("project_open", { dir }),
  closeProject: () => invoke<void>("project_close"),
  tree: () => invoke<Entry[]>("project_tree"),
  read: (path: string) => invoke<Text>("file_read", { path }),
  readOutside: (path: string) => invoke<Text>("file_read_outside", { path }),
  /** null: another program has changed the file; nothing was written. */
  write: (path: string, contents: string, base: string | null) => invoke<string | null>("file_write", { path, contents, base }),
  changed: (files: [string, string][]) => invoke<string[]>("file_changed", { files }),
  create: (path: string, folder: boolean) => invoke<void>("entry_create", { path, folder }),
  rename: (from: string, to: string) => invoke<void>("entry_rename", { from, to }),
  remove: (path: string) => invoke<void>("entry_delete", { path }),
  keepUnsaved: (unsaved: Unsaved) => invoke<void>("unsaved_keep", { unsaved }),
  forgetUnsaved: (path: string) => invoke<void>("unsaved_forget", { path }),
  build: (on: (e: BuildEvent) => void) => invoke<Built>("build", { on: channel(on) }),
  run: (built: Built) => invoke<void>("run", { built }),
  cancel: () => invoke<void>("cancel"),
  startLanguage: (on: (message: string | null) => void) => invoke<{ cargoConfig: string }>("language_start", { on: channel(on) }),
  sendLanguage: (message: string) => invoke<void>("language_send", { message }),
  stopLanguage: () => invoke<void>("language_stop"),
};

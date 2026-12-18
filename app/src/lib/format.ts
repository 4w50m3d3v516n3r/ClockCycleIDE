import { t } from "./strings";

/** 12345 -> "12,345", in German "12.345" */
export const thousands = (n: number): string => String(Math.round(n)).replace(/\B(?=(\d{3})+$)/g, t.digits.thousands);

/** 2.25 -> "2.3" with one place, in German "2,3" */
export const decimal = (n: number, places = 1): string => n.toFixed(places).replace(".", t.digits.point);

/** 2049 -> "0801" */
export const hex = (n: number, digits = 4): string => n.toString(16).toUpperCase().padStart(digits, "0");

/** A project's name, as the SDK's own tool wants it. */
export const isProjectName = (n: string): boolean => /^[a-z][a-z0-9-]*$/.test(n) && !n.endsWith("-");

/** The last part of a path, Windows or Linux. */
export const baseName = (p: string): string => p.split(/[\\/]/).filter(Boolean).at(-1) ?? p;

/** A file's path as the tool host and the debugger write it, from its URI: Monaco makes `/e:/src/game` of Windows'
 * `E:/src/game`. */
export const hostPath = (uri: { path: string }): string => {
  const drive = /^\/([a-zA-Z]):\//.exec(uri.path)?.[1];
  return drive ? `${drive.toUpperCase()}:${uri.path.slice(3)}` : uri.path;
};

/** A full path, on Linux (`/home/x`) or on Windows (`E:/src/x`). */
export const isAbsolute = (p: string): boolean => /^(\/|[a-zA-Z]:[\\/])/.test(p);

/** The folder of a path with `/`; "" at the top. */
export const folderOf = (p: string): string => p.slice(0, Math.max(0, p.lastIndexOf("/")));

export const join = (folder: string, name: string): string => (folder ? `${folder}/${name}` : name);

/** What a crate of the SDK is for. The SDK changes; crates that aren't here just have no explanation. */
const CRATES: Record<string, string> = {
  core: "Rust's core: printing numbers, error messages",
  alloc: "Vec, String, Box",
  compiler_builtins: "arithmetic with large numbers",
  c64: "screen, start, error screen",
  c64_sys: "chips, arithmetic",
  c64_mem: "memory",
  c64_irq: "interrupts",
  c64_kernal: "keyboard, disk, decimals",
  c64lib_common: "shapes, unpacking",
  c64_gfx: "pictures",
  c64_data: "databases",
  c64_ui: "windows and buttons",
  c64_iec: "disk drives",
  c64_sound: "tunes and sound effects",
  c64lib_copper64: "colours at chosen lines",
  c64lib_text: "scrolling maps",
};

export function aboutPart(part: string, program: string): string {
  if (part === program.replaceAll("-", "_")) return "your code, with the small functions it uses";
  return CRATES[part] ?? "";
}

/** A byte as the C64 would show it, as far as the PC's letters have it. */
export function character(b: number, screen: boolean): string {
  if (screen) {
    const c = b & 0x7f;
    if (c >= 1 && c <= 26) return String.fromCharCode(0x60 + c);
    if (c >= 0x41 && c <= 0x5a) return String.fromCharCode(c);
    return c >= 0x20 && c <= 0x3f ? String.fromCharCode(c) : "·";
  }
  if (b >= 0x41 && b <= 0x5a) return String.fromCharCode(b + 0x20);
  if ((b >= 0xc1 && b <= 0xda) || (b >= 0x61 && b <= 0x7a)) return String.fromCharCode(b >= 0xc1 ? b - 0x80 : b - 0x20);
  return b >= 0x20 && b <= 0x40 ? String.fromCharCode(b) : "·";
}

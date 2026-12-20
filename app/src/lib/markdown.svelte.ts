// A Markdown file as a page, as Visual Studio shows it beside the text: the text stays the only document, the
// page is made from it again after each change.
import type { editor } from "monaco-editor";
import { api } from "./api";
import { hostPath } from "./format";

export const MARKDOWN = /\.(md|markdown)$/i;

/** How long after the last change the page is made again. */
const AFTER = 150;

export class MarkdownPage {
  readonly model: editor.ITextModel;
  html = $state("");
  /** A heading to show once the page is there, by its id. */
  anchor = $state<string | null>(null);
  /** Where the page was scrolled to, when it comes back. */
  scrolled = 0;
  #made = -1;
  #timer: ReturnType<typeof setTimeout> | undefined;

  constructor(model: editor.ITextModel) {
    this.model = model;
  }

  /** Makes the page from the text, unless it is from this text already. */
  async make(): Promise<void> {
    const version = this.model.getVersionId();
    if (version === this.#made) return;
    const html = await api.markdownHtml(hostPath(this.model.uri), this.model.getValue()).catch((e) => `<p>${String(e)}</p>`);
    if (this.model.isDisposed() || this.model.getVersionId() !== version) return;
    this.#made = version;
    this.html = html;
  }

  /** The page follows the text while it is shown; gives what stops that. */
  follow(): () => void {
    void this.make();
    const changes = this.model.onDidChangeContent(() => {
      clearTimeout(this.#timer);
      this.#timer = setTimeout(() => void this.make(), AFTER);
    });
    return () => {
      clearTimeout(this.#timer);
      changes.dispose();
    };
  }
}

/** The language of Monaco's colours for a code block's language in Markdown. null: no colours. */
export function codeLanguage(name: string): string | null {
  const n = name.toLowerCase();
  if (n === "rust" || n === "rs") return "rust";
  if (n === "toml" || n === "ini") return "ini";
  if (n === "asm" || n === "s" || n === "6502" || n === "mos-asm") return "mos-asm";
  if (n === "markdown" || n === "md") return "markdown";
  return null;
}

/** Where a link of a page leads. `from` is the page's file with `/`. */
export type Link = { kind: "here"; anchor: string } | { kind: "web"; url: string } | { kind: "file"; path: string; anchor: string | null } | { kind: "none" };

export function linkOf(href: string, from: string): Link {
  if (href.startsWith("#")) return { kind: "here", anchor: decodeURIComponent(href.slice(1)) };
  if (/^https?:\/\//i.test(href)) return { kind: "web", url: href };
  // mailto:, file: and the like are not followed.
  if (/^[a-z][a-z0-9+.-]*:/i.test(href) || href.startsWith("/") || href.startsWith("\\")) return { kind: "none" };
  const [file, anchor] = href.split("#", 2) as [string, string | undefined];
  const parts = from.split("/").slice(0, -1);
  for (const p of decodeURIComponent(file).split("/")) {
    if (p === "..") {
      if (!parts.length || parts[parts.length - 1] === "..") return { kind: "none" };
      parts.pop();
    } else if (p && p !== ".") parts.push(p);
  }
  return parts.length ? { kind: "file", path: parts.join("/"), anchor: anchor ? decodeURIComponent(anchor) : null } : { kind: "none" };
}

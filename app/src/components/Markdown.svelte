<script lang="ts">
  // A Markdown file as a page. View > Code (F7) shows its text, View > Preview (Shift+F7) the page again.
  import { onMount, tick } from "svelte";
  import { api } from "../lib/api";
  import { dialogs } from "../lib/dialog.svelte";
  import { hostPath } from "../lib/format";
  import { ide } from "../lib/ide.svelte";
  import { codeLanguage, linkOf, type MarkdownPage } from "../lib/markdown.svelte";
  import { monaco } from "../lib/monaco";
  import { t } from "../lib/strings";

  let { p, path }: { p: MarkdownPage; path: string | null } = $props();
  let scroller: HTMLElement;
  let article: HTMLElement;

  onMount(() => {
    const stop = p.follow();
    scroller.scrollTop = p.scrolled;
    scroller.focus({ preventScroll: true });
    return () => {
      p.scrolled = scroller.scrollTop;
      stop();
    };
  });

  // After each new page: code in the editor's colours, the boxes' titles, and the heading that was asked for.
  $effect(() => {
    void p.html;
    void tick().then(() => {
      for (const code of article.querySelectorAll<HTMLElement>("pre > code[class^='language-']")) {
        const lang = codeLanguage(code.className.slice("language-".length));
        if (!lang || code.dataset.lang) continue;
        code.dataset.lang = lang;
        void monaco.editor.colorizeElement(code, { theme: "clockcycle", tabSize: 4 });
      }
      for (const box of article.querySelectorAll<HTMLElement>("blockquote[class^='markdown-alert-']")) {
        const kind = box.className.slice("markdown-alert-".length) as keyof typeof t.alerts;
        if (box.firstElementChild?.classList.contains("alert-title") || !(kind in t.alerts)) continue;
        const title = document.createElement("p");
        title.className = "alert-title";
        title.textContent = t.alerts[kind];
        box.prepend(title);
      }
      if (p.html && p.anchor) {
        show(p.anchor);
        p.anchor = null;
      }
    });
  });

  function show(anchor: string): void {
    article.querySelector(`[id="${CSS.escape(anchor)}"]`)?.scrollIntoView({ block: "start" });
  }

  function click(e: MouseEvent): void {
    const a = (e.target as HTMLElement).closest("a");
    if (!a || !article.contains(a)) return;
    e.preventDefault();
    const href = a.getAttribute("href") ?? "";
    // In the project by its path, or else by where it is on the disk.
    const from = path ?? hostPath(p.model.uri);
    const link = linkOf(href, from);
    if (link.kind === "here") show(link.anchor);
    else if (link.kind === "web") void api.linkOpen(link.url).catch((err) => dialogs.tell(link.url, err));
    else if (link.kind === "file") void follow(link.path, link.anchor);
  }

  async function follow(to: string, anchor: string | null): Promise<void> {
    if (path !== null) await ide.open(to);
    else await ide.openUri(monaco.Uri.file(to).toString());
    if (anchor && ide.active?.page) ide.active.page.anchor = anchor;
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class="page" bind:this={scroller} tabindex="0" role="document" aria-label={t.preview}>
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
  <article bind:this={article} class="markdown" onclick={click}>{@html p.html}</article>
</div>

<style>
  .page { position: absolute; inset: 0; overflow: auto; background: var(--ground); outline: none; }
  .markdown { max-width: 920px; margin: 0 auto; padding: 28px 36px 96px; line-height: 1.6; font-size: 14.5px; overflow-wrap: break-word; }
  .markdown :global(h1), .markdown :global(h2), .markdown :global(h3), .markdown :global(h4) { line-height: 1.25; margin: 1.7em 0 0.55em; font-weight: 600; }
  .markdown :global(h1) { font-size: 2em; margin-top: 0.2em; }
  .markdown :global(h2) { font-size: 1.45em; padding-bottom: 6px; border-bottom: 1px solid var(--line); }
  .markdown :global(h3) { font-size: 1.15em; }
  .markdown :global(p), .markdown :global(ul), .markdown :global(ol), .markdown :global(table), .markdown :global(pre), .markdown :global(blockquote) { margin: 0 0 14px; }
  .markdown :global(ul), .markdown :global(ol) { padding-left: 26px; }
  .markdown :global(li + li) { margin-top: 3px; }
  .markdown :global(a) { color: var(--note); text-decoration: none; cursor: pointer; }
  .markdown :global(a:hover) { text-decoration: underline; }
  .markdown :global(code) { font: 0.9em var(--mono); background: var(--raised); border: 1px solid var(--line); border-radius: 4px; padding: 0 4px; }
  .markdown :global(pre) { background: var(--field); border: 1px solid var(--line); border-radius: 6px; padding: 12px 14px; overflow-x: auto; font: 13px/1.5 var(--mono); }
  .markdown :global(pre code) { background: none; border: 0; padding: 0; font: inherit; }
  .markdown :global(table) { border-collapse: collapse; display: block; overflow-x: auto; max-width: 100%; }
  .markdown :global(th), .markdown :global(td) { border: 1px solid var(--line); padding: 5px 11px; text-align: left; vertical-align: top; }
  .markdown :global(th) { background: var(--raised); font-weight: 600; }
  .markdown :global(tr:nth-child(2n) td) { background: #ffffff06; }
  .markdown :global(img) { max-width: 100%; height: auto; display: block; margin: 8px auto; border-radius: 4px; }
  .markdown :global(img[src^="data:image/png"]), .markdown :global(img[src^="data:image/gif"]) { image-rendering: pixelated; }
  .markdown :global(hr) { border: 0; border-top: 1px solid var(--line); margin: 24px 0; }
  .markdown :global(kbd) { font: 0.85em inherit; border: 1px solid var(--line); border-bottom-width: 2px; border-radius: 4px; padding: 0 5px; background: var(--raised); }
  .markdown :global(blockquote) { padding: 2px 16px; border-left: 4px solid var(--line); color: var(--quiet); }
  .markdown :global(blockquote[class]) { color: var(--text); background: var(--raised); border-radius: 0 6px 6px 0; padding: 8px 16px; }
  .markdown :global(blockquote > :last-child) { margin-bottom: 0; }
  .markdown :global(.alert-title) { font-weight: 600; margin-bottom: 4px; }
  .markdown :global(.markdown-alert-note) { border-color: var(--note); }
  .markdown :global(.markdown-alert-note .alert-title) { color: var(--note); }
  .markdown :global(.markdown-alert-tip) { border-color: var(--good); }
  .markdown :global(.markdown-alert-tip .alert-title) { color: var(--good); }
  .markdown :global(.markdown-alert-important) { border-color: var(--accent); }
  .markdown :global(.markdown-alert-important .alert-title) { color: var(--accent); }
  .markdown :global(.markdown-alert-warning) { border-color: var(--warning); }
  .markdown :global(.markdown-alert-warning .alert-title) { color: var(--warning); }
  .markdown :global(.markdown-alert-caution) { border-color: var(--bad); }
  .markdown :global(.markdown-alert-caution .alert-title) { color: var(--bad); }
  .markdown :global(input[type="checkbox"]) { margin-right: 6px; }
</style>

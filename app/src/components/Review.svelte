<script lang="ts">
  // A change to lessons that Claude proposes: what is there now beside what it would become, in Monaco's
  // diff editor. Nothing changes until somebody accepts it.
  import { onDestroy } from "svelte";
  import type { editor } from "monaco-editor";
  import { learn, type Review } from "../lib/learn.svelte";
  import { monaco } from "../lib/monaco";
  import { t } from "../lib/strings";

  let { r }: { r: Review } = $props();
  let host = $state<HTMLElement>();
  let diff: editor.IStandaloneDiffEditor | null = null;
  let models: editor.ITextModel[] = [];

  function language(path: string): string {
    return path.endsWith(".md") ? "markdown" : path.endsWith(".rs") ? "rust" : path.endsWith(".toml") ? "ini" : "plaintext";
  }

  $effect(() => {
    if (!host) return;
    diff ??= monaco.editor.createDiffEditor(host, { readOnly: true, originalEditable: false, automaticLayout: true, theme: "clockcycle", wordWrap: "on", renderSideBySide: true });
    const f = r.files[r.index];
    if (!f) return;
    const old = models;
    models = [monaco.editor.createModel(f.now, language(f.path)), monaco.editor.createModel(f.proposed, language(f.path))];
    diff.setModel({ original: models[0]!, modified: models[1]! });
    // Monaco 0.58 forgets originalAriaLabel and modifiedAriaLabel when the diff view's options change: each half gets its own.
    diff.getOriginalEditor().updateOptions({ ariaLabel: t.reviewNow });
    diff.getModifiedEditor().updateOptions({ ariaLabel: t.reviewProposed });
    for (const m of old) m.dispose();
  });

  onDestroy(() => {
    diff?.dispose();
    for (const m of models) m.dispose();
  });
</script>

<div class="review" role="region" aria-label={t.reviewTitle(r.proposal.lesson)}>
  <header>
    <div>
      <h2>{t.reviewTitle(r.proposal.lesson)}</h2>
      {#if r.proposal.summary}<p class="quiet">{r.proposal.summary}</p>{/if}
    </div>
    {#if r.files.length > 1}
      <select aria-label={t.files} value={r.index} onchange={(e) => (learn.review = { ...r, index: Number(e.currentTarget.value) })}>
        {#each r.files as f, n (f.path)}<option value={n}>{f.path}</option>{/each}
      </select>
    {:else}
      <span class="quiet">{r.files[0]?.path}</span>
    {/if}
    <button class="primary" onclick={() => learn.decide(true)}>{t.accept}</button>
    <button onclick={() => learn.decide(false)}>{t.reject}</button>
    <button class="plain" aria-label={t.close} title={t.close} onclick={() => (learn.review = null)}>×</button>
  </header>
  <div class="diff" bind:this={host}></div>
</div>

<style>
  .review { position: absolute; inset: 0; z-index: 5; display: flex; flex-direction: column; background: var(--ground); }
  header { display: flex; align-items: center; gap: 8px; padding: 6px 10px; border-bottom: 1px solid var(--line); background: var(--raised); }
  header div { flex: 1; min-width: 0; }
  h2 { font-size: 14px; margin: 0; }
  p { margin: 0; font-size: 12px; }
  .diff { flex: 1; min-height: 0; }
</style>

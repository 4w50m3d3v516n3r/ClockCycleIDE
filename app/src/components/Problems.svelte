<script lang="ts">
  import { scrolls } from "../lib/scrolls";
  import { ide } from "../lib/ide.svelte";
  import type { Problem } from "../lib/problems";
  import { t } from "../lib/strings";

  const MARK = { error: "✕", warning: "⚠", note: "ℹ" };
  const where = (p: Problem) => (p.file ? `${ide.inProject(p.file) ?? p.file}:${p.line}` : "");
</script>

<div class="scroll all" use:scrolls>
  {#each ide.problems as p, i (i)}
    <button class="plain" onclick={() => ide.openProblem(p)} title={p.rendered}>
      <span class={p.level} aria-label={p.level}>{MARK[p.level]}</span>
      <span class="message">{p.message.split("\n")[0]}</span>
      <span class="quiet">{p.code ?? ""}</span>
      <span class="quiet where">{where(p)}</span>
    </button>
  {:else}
    <p class="quiet">{t.noProblems}</p>
  {/each}
</div>

<style>
  .all { height: 100%; padding: 2px 8px 8px; }
  button { display: flex; gap: 10px; width: 100%; text-align: left; padding: 2px 8px; }
  .message { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .where { margin-left: auto; font-family: var(--mono); font-size: 12px; white-space: nowrap; }
  .error { color: var(--bad); }
  .warning { color: var(--warning); }
  .note { color: var(--note); }
  p { padding: 4px 8px; }
</style>

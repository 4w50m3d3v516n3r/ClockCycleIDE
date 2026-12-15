<script lang="ts">
  import { onMount } from "svelte";
  import type { Question } from "../lib/dialog.svelte";
  import { t } from "../lib/strings";

  let { question }: { question: Question } = $props();
  let box: HTMLDialogElement;
  // A question never changes: each gets its own dialog.
  // svelte-ignore state_referenced_locally
  let input = $state(question.input ?? "");
  const hasInput = $derived(question.input !== undefined);
  const first = $derived(question.buttons[0]!);

  onMount(() => {
    box.showModal();
    const field = box.querySelector("input");
    if (field) {
      field.focus();
      // The name without its ending: that is what people change.
      const dot = input.lastIndexOf(".");
      field.setSelectionRange(0, dot > 0 ? dot : input.length);
    }
  });

  const answer = (id: string) => question.resolve({ id, input });
</script>

<dialog bind:this={box} class={{ wide: !!question.table }} oncancel={(e) => (e.preventDefault(), question.resolve(null))} aria-labelledby="dialog-title">
  <form onsubmit={(e) => (e.preventDefault(), answer(first.id))}>
    <h2 id="dialog-title">{question.title}</h2>
    {#if question.text}<p>{question.text}</p>{/if}
    {#if question.table}
      <div class="table">
        <table>
          <thead><tr>{#each question.table.head as h, i (i)}<th>{h}</th>{/each}</tr></thead>
          <tbody>
            {#each question.table.rows as r, i (i)}<tr>{#each r as c, j (j)}<td>{c}</td>{/each}</tr>{/each}
          </tbody>
        </table>
      </div>
    {/if}
    {#if hasInput}<input bind:value={input} spellcheck="false" aria-labelledby="dialog-title" />{/if}
    <div class="buttons">
      <button type="submit" class={first.danger ? "danger" : "primary"}>{first.label}</button>
      {#each question.buttons.slice(1) as b (b.id)}
        <button type="button" class={{ danger: b.danger }} onclick={() => answer(b.id)}>{b.label}</button>
      {/each}
      {#if question.buttons.length > 1 || hasInput || first.danger}
        <button type="button" onclick={() => question.resolve(null)}>{t.cancel}</button>
      {/if}
    </div>
  </form>
</dialog>

<style>
  dialog { background: var(--raised); color: inherit; border: 1px solid var(--line); border-radius: 9px; padding: 20px; width: 460px; box-shadow: 0 12px 40px #0009; }
  dialog.wide { width: min(960px, 92vw); }
  .table { max-height: 60vh; overflow: auto; }
  table { border-collapse: collapse; width: 100%; font-size: 12px; }
  th, td { text-align: left; vertical-align: top; padding: 4px 8px; border-bottom: 1px solid var(--line); }
  th { position: sticky; top: 0; background: var(--raised); }
  dialog::backdrop { background: #0a091299; }
  form { display: grid; gap: 14px; }
  p { white-space: pre-wrap; overflow-wrap: anywhere; max-height: 50vh; overflow: auto; }
  .buttons { display: flex; gap: 8px; justify-content: flex-end; }
</style>

<script lang="ts">
  // Debug > Attach to Process…: on which C64 the program runs that should be debugged.
  import { onMount } from "svelte";
  import type { Target } from "../lib/api";
  import { ide } from "../lib/ide.svelte";
  import { t } from "../lib/strings";

  type Kind = Target["kind"];
  let dialog: HTMLDialogElement;
  const saved = JSON.parse(localStorage.getItem("attach") ?? "{}") as { kind?: Kind; vice?: string; ultimate?: string; launch?: boolean };
  let kind = $state<Kind>(saved.kind ?? "ide");
  let vice = $state(saved.vice ?? "");
  let ultimate = $state(saved.ultimate ?? "");
  // Not kept: a password doesn't belong into the window's storage.
  let password = $state("");
  let launch = $state(saved.launch ?? true);
  const good = $derived(kind === "ide" || (kind === "vice" ? !!vice.trim() : !!ultimate.trim()));

  onMount(() => dialog.showModal());

  function ok(e: SubmitEvent) {
    e.preventDefault();
    if (!good) return;
    localStorage.setItem("attach", JSON.stringify({ kind, vice, ultimate, launch }));
    const target: Target =
      kind === "ide" ? { kind } : kind === "vice" ? { kind, address: vice.trim() } : { kind, address: ultimate.trim(), password, launch };
    ide.attaching = false;
    void ide.attachTo(target);
  }
</script>

<dialog bind:this={dialog} onclose={() => (ide.attaching = false)} aria-labelledby="attach-title">
  <form onsubmit={ok}>
    <h2 id="attach-title">{t.attachTitle}</h2>
    <fieldset>
      <legend>{t.attachWhere}</legend>
      {#each Object.entries(t.targets) as [id, name] (id)}
        <label class="choice"><input type="radio" name="kind" value={id} bind:group={kind} /> {name}</label>
      {/each}
    </fieldset>
    {#if kind === "vice"}
      <div class="grid">
        <label for="vice">{t.address}</label>
        <input id="vice" bind:value={vice} placeholder="192.168.1.20:6502" spellcheck="false" />
      </div>
      <p class="quiet">{t.viceHint}</p>
    {:else if kind === "ultimate"}
      <div class="grid">
        <label for="ultimate">{t.address}</label>
        <input id="ultimate" bind:value={ultimate} placeholder="192.168.1.64" spellcheck="false" />
        <label for="password">{t.password}</label>
        <input id="password" type="password" bind:value={password} autocomplete="off" />
      </div>
      <label class="choice"><input type="checkbox" bind:checked={launch} /> {t.launchThere}</label>
      <p class="quiet">{t.ultimateHint}</p>
    {:else}
      <p class="quiet">{t.ideHint}</p>
    {/if}
    <div class="buttons">
      <button type="submit" class="primary" disabled={!good}>{t.attachButton}</button>
      <button type="button" onclick={() => dialog.close()}>{t.cancel}</button>
    </div>
  </form>
</dialog>

<style>
  dialog { background: var(--raised); color: var(--text); border: 1px solid var(--line); border-radius: 8px; padding: 18px 20px; width: 520px; }
  dialog::backdrop { background: #0008; }
  form { display: flex; flex-direction: column; gap: 12px; }
  fieldset { border: none; padding: 0; margin: 0; display: flex; flex-direction: column; gap: 4px; }
  legend { margin-bottom: 4px; }
  .choice { display: flex; gap: 8px; align-items: center; }
  .grid { display: grid; grid-template-columns: 120px 1fr; gap: 8px 14px; align-items: center; }
  .grid input:not([type]) { font-family: var(--mono); }
  .buttons { display: flex; gap: 8px; justify-content: flex-end; }
</style>

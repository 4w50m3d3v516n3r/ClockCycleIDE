<script lang="ts">
  import { onMount } from "svelte";
  import type { Access, BreakKind, Breakpoint, Hits } from "../lib/api";
  import { debug } from "../lib/debug.svelte";
  import { hex } from "../lib/format";
  import { t } from "../lib/strings";

  let { breakpoint: b }: { breakpoint: Breakpoint } = $props();
  let dialog: HTMLDialogElement;

  // The form has a copy: it counts when OK is pressed.
  // svelte-ignore state_referenced_locally
  let form = $state({
    kind: b.kind,
    address: b.kind === "address" ? `$${hex(b.address)}` : "",
    what: b.kind === "memory" ? b.what : "",
    access: (b.kind === "memory" ? b.access : "write") as Access,
    raster: b.kind === "raster" ? b.line : 100,
    condition: b.condition,
    rule: b.hits.rule,
    n: b.hits.rule === "always" ? 1 : b.hits.n,
  });
  const fresh = $derived(!debug.breakpoints.some((x) => x.id === b.id));
  const address = $derived(/^\$[0-9a-f]{1,4}$/i.test(form.address.trim()) ? parseInt(form.address.trim().slice(1), 16) : null);
  const good = $derived(
    (form.kind !== "address" || address !== null) && (form.kind !== "memory" || !!form.what.trim()) && (form.kind !== "raster" || (form.raster >= 0 && form.raster <= 311)) && form.n >= 1,
  );

  onMount(() => {
    dialog.showModal();
    dialog.querySelector<HTMLElement>(b.kind === "line" ? "#condition" : "#place")?.focus();
  });

  function ok(e: SubmitEvent) {
    e.preventDefault();
    if (!good) return;
    let kind: BreakKind;
    if (form.kind === "line") kind = b as BreakKind;
    else if (form.kind === "address") kind = { kind: "address", address: address! };
    else if (form.kind === "memory") kind = { kind: "memory", what: form.what.trim(), access: form.access };
    else kind = { kind: "raster", line: form.raster };
    const hits: Hits = form.rule === "always" ? { rule: "always" } : { rule: form.rule, n: form.n };
    debug.editing = null;
    void debug.set({ ...kind, id: b.id, enabled: b.enabled, condition: form.condition.trim(), hits });
  }
</script>

<dialog bind:this={dialog} onclose={() => (debug.editing = null)} aria-labelledby="breakpoint-title">
  <form onsubmit={ok}>
    <h2 id="breakpoint-title">{fresh ? t.newBreakpoint.replace("…", "") : t.editBreakpoint}</h2>
    {#if b.kind === "line"}
      <p><code>{debug.describe(b)}</code></p>
    {:else}
      <div class="grid">
        <label for="kind">{t.stopAt}</label>
        <select id="kind" bind:value={form.kind}>
          {#each Object.entries(t.breakKinds) as [id, name] (id)}<option value={id}>{name}</option>{/each}
        </select>
        {#if form.kind === "address"}
          <label for="place">{t.address}</label>
          <input id="place" bind:value={form.address} placeholder="$0810" />
        {:else if form.kind === "memory"}
          <label for="place">{t.what}</label>
          <input id="place" bind:value={form.what} placeholder="SCORE, $D020, $0400-$07E7" />
          <label for="access">{t.accessLabel}</label>
          <select id="access" bind:value={form.access}>
            {#each Object.entries(t.accesses) as [id, name] (id)}<option value={id}>{name}</option>{/each}
          </select>
        {:else}
          <label for="place">{t.rasterLine}</label>
          <input id="place" type="number" min="0" max="311" bind:value={form.raster} />
        {/if}
      </div>
      {#if form.kind === "raster"}<p class="quiet">{t.rasterHint}</p>{/if}
    {/if}
    <div class="grid">
      <label for="condition">{t.condition}</label>
      <input id="condition" bind:value={form.condition} placeholder="lives == 0 && X > 10" />
      <label for="rule">{t.hitCount}</label>
      <span class="hits">
        <select id="rule" bind:value={form.rule}>
          {#each Object.entries(t.rules) as [id, name] (id)}<option value={id}>{name}</option>{/each}
        </select>
        {#if form.rule !== "always"}<input type="number" min="1" bind:value={form.n} aria-label={t.hitCount} />{/if}
      </span>
    </div>
    <p class="quiet">{t.conditionHint}</p>
    <div class="buttons">
      <button type="submit" class="primary" disabled={!good}>{t.ok}</button>
      <button type="button" onclick={() => dialog.close()}>{t.cancel}</button>
    </div>
  </form>
</dialog>

<style>
  dialog { background: var(--raised); color: var(--text); border: 1px solid var(--line); border-radius: 8px; padding: 18px 20px; width: 520px; }
  dialog::backdrop { background: #0008; }
  form { display: flex; flex-direction: column; gap: 12px; }
  .grid { display: grid; grid-template-columns: 120px 1fr; gap: 8px 14px; align-items: center; }
  .grid input:not([type]) { font-family: var(--mono); }
  .hits { display: flex; gap: 8px; }
  .hits input { width: 90px; }
  .buttons { display: flex; gap: 8px; justify-content: flex-end; }
</style>

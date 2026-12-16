<script lang="ts">
  import { scrolls } from "../lib/scrolls";
  // What the program's debug information has, and what it lacks: as requests to those who could add it.
  import { api, type Modules } from "../lib/api";
  import { debug } from "../lib/debug.svelte";
  import { t } from "../lib/strings";

  let m = $state.raw<Modules | null>(null);
  let problem = $state<string | null>(null);

  $effect(() => {
    if (!debug.on) return;
    api.debug.modules().then(
      (x) => ([m, problem] = [x, null]),
      (e) => (problem = String(e)),
    );
  });

  const units = $derived(m?.units.filter((u) => u.code) ?? []);
  /** A crate's name from the compiler's long one: `…/c64-rs/c64/src/lib.rs/@/c64.1234-cgu.0`. */
  const short = (name: string) => {
    const file = name.split("/@/")[0]!;
    const parts = file.split("/");
    const src = parts.lastIndexOf("src");
    return src > 0 ? `${parts[src - 1]}/${parts.slice(src).join("/")}` : parts.slice(-2).join("/");
  };

  async function copy() {
    if (!m) return;
    await navigator.clipboard.writeText(m.missing.map((x) => `- ${x.what}\n  ${x.effect}\n  ${t.request}: ${x.request}`).join("\n"));
  }
</script>

<div class="scroll all" use:scrolls>
  {#if problem}
    <p class="quiet">{problem}</p>
  {:else if m}
    <h3>{t.missingHead}</h3>
    {#if m.missing.length}
      <ul class="missing">
        {#each m.missing as x, i (i)}
          <li><strong>{x.what}</strong><br />{x.effect}<br /><span class="quiet">{t.request}: {x.request}</span></li>
        {/each}
      </ul>
      <button onclick={copy}>{t.copyRequests}</button>
    {:else}
      <p class="quiet">{t.nothingMissing}</p>
    {/if}
    <h3>{t.unitsHead(Math.round(m.lines * 100))}</h3>
    <table aria-label={t.modulesWindow}>
      <thead><tr><th>{t.unit}</th><th>{t.producer}</th><th>DWARF</th><th>{t.unitLines}</th><th>{t.unitVariables}</th></tr></thead>
      <tbody>
        {#each units as u, i (i)}
          <tr class={[!u.ours && "quiet"]}>
            <td title={u.name}>{short(u.name)}</td>
            <td>{u.producer}</td>
            <td>{u.version}</td>
            <td>{u.lines ? t.yes : t.no}</td>
            <td>{u.readable ? t.yes : t.no}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</div>

<style>
  .all { height: 100%; padding: 4px 12px 12px; font-size: 12px; }
  h3 { font-size: 12px; margin: 8px 0 4px; text-transform: uppercase; letter-spacing: 0.04em; color: var(--quiet); }
  .missing { margin: 0 0 8px; padding-left: 18px; display: flex; flex-direction: column; gap: 6px; }
  table { border-collapse: collapse; }
  th { text-align: left; font-weight: 400; color: var(--quiet); }
  td, th { padding: 1px 14px 1px 0; white-space: nowrap; }
  p { padding: 4px 0; }
</style>

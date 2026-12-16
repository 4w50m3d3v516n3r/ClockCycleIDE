<script lang="ts">
  // The palette for every editor: ours, and those of the person's VICE.
  import { onMount } from "svelte";
  import { shared } from "../lib/sprites.svelte";
  import { t } from "../lib/strings";

  onMount(() => void shared.loadPalettes());
</script>

<label title={t.paletteTip}>{t.palette}
  <select value={shared.options.palette} onchange={(e) => shared.change({ palette: e.currentTarget.value })}>
    <option value="colodore">Colodore</option>
    <option value="pepto">Pepto</option>
    {#if shared.vicePalettes.length}
      <optgroup label={t.vicePalettes}>
        {#each shared.vicePalettes as p (p.file)}<option value={`vice:${p.file}`}>{p.name}</option>{/each}
      </optgroup>
    {/if}
  </select>
</label>

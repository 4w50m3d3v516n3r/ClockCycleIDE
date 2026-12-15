<script lang="ts">
  import { baseName } from "../lib/format";
  import { ide } from "../lib/ide.svelte";
  import { learn } from "../lib/learn.svelte";
  import { t } from "../lib/strings";
  import Lessons from "./Lessons.svelte";
  import Review from "./Review.svelte";
  import Splitter from "./Splitter.svelte";

  let right = $state(340);
</script>

<!-- Help > Courses works without a project, too: the lessons are on the right, as in the workbench. -->
<div class="window" style:--right={ide.view.lessons ? `5px ${right}px` : "0 0"}>
<div class="left">
<main class="scroll">
  <div class="page">
    <header>
      <h1>{t.app}</h1>
      <p class="quiet">{t.welcome}</p>
    </header>
    <div class="actions">
      <button class="primary" disabled={!ide.ready} onclick={() => (ide.page = "new")}>{t.newProject}</button>
      <button disabled={!ide.ready} onclick={() => ide.chooseProject()}>{t.openProject}</button>
      <button onclick={() => (ide.page = "setup")}>{t.setup}</button>
      {#if !ide.environment}<span class="quiet" role="status">{t.checking}</span>{/if}
    </div>
    <section>
      <h2>{t.recent}</h2>
      {#each ide.config?.recent ?? [] as dir (dir)}
        <button class="plain recent" disabled={!ide.ready} onclick={() => ide.openProject(dir)}>
          <strong>{baseName(dir)}</strong>
          <span class="quiet">{dir}</span>
        </button>
      {:else}
        <p class="quiet">{t.noRecent}</p>
      {/each}
    </section>
  </div>
</main>
{#if learn.review}{#key learn.review.proposal.id}<Review r={learn.review} />{/key}{/if}
</div>
{#if ide.view.lessons}
  <div><Splitter bind:size={right} min={240} max={700} vertical reverse label={t.lessons} /></div>
  <aside><Lessons /></aside>
{/if}
</div>

<style>
  .window { height: 100%; display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr) var(--right); }
  .left { position: relative; min-height: 0; min-width: 0; }
  main { height: 100%; }
  aside { min-height: 0; min-width: 0; border-left: 1px solid var(--line); }
  .page { max-width: 680px; margin: 12vh auto 40px; padding: 0 24px; display: grid; gap: 28px; }
  .actions { display: flex; gap: 10px; align-items: center; }
  .actions button { padding: 8px 18px; }
  section { display: grid; gap: 4px; }
  h2 { margin-bottom: 6px; }
  .recent { display: flex; gap: 14px; text-align: left; margin-left: -8px; align-items: baseline; }
  .recent span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>

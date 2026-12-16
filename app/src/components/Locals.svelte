<script lang="ts">
  import { scrolls } from "../lib/scrolls";
  import { debug, type Row } from "../lib/debug.svelte";
  import { t } from "../lib/strings";
  import Variables from "./Variables.svelte";

  let all = $state.raw<{ locals: Row[]; problem: string | null; statics: Row[] }>({ locals: [], problem: null, statics: [] });

  $effect(() => {
    void debug.round;
    if (!debug.isStopped) return;
    let late = false;
    debug.variables().then((v) => !late && (all = v), () => {});
    return () => (late = true);
  });
</script>

<div class={["scroll all", !debug.isStopped && "old"]} use:scrolls>
  {#if all.problem}<p class="quiet">{all.problem}</p>{/if}
  {#if !all.problem && !all.locals.length}<p class="quiet">{t.noLocals}</p>{/if}
  <Variables rows={all.locals} />
  <h3>{t.statics}</h3>
  {#if all.statics.length}<Variables rows={all.statics} />{:else}<p class="quiet">{t.noStatics}</p>{/if}
</div>

<style>
  .all { height: 100%; padding: 2px 8px 8px; }
  .old { opacity: 0.6; }
  h3 { padding: 8px 4px 3px; color: var(--quiet); font-weight: 600; }
  p { padding: 3px 6px; }
</style>

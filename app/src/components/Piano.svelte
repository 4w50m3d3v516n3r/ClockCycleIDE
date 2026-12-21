<script lang="ts">
  // The tracker's piano: four octaves around the one the PC's keys play. A click lets the instrument be heard; while
  // a tune plays, the notes of the voices light up in their colours.
  import { keyLabel, NOTES, noteName, options, PIANO, sound, sounding, type MusicDesigner } from "../lib/music.svelte";
  import { t } from "../lib/strings";

  let { d }: { d: MusicDesigner } = $props();

  /** C of the octave below the PC's keys, and 4 octaves and a C up from there. */
  const first = $derived(Math.max(0, Math.min(NOTES - 49, (options.octave - 1) * 12)));
  const keys = $derived(Array.from({ length: 49 }, (_, i) => first + i).filter((n) => n < NOTES));
  const black = (n: number) => [1, 3, 6, 8, 10].includes(n % 12);
  const whites = $derived(keys.filter((n) => !black(n)));
  /** Where a key begins, in white keys from the left. A black key sits on the line between two. */
  const place = (n: number) => whites.filter((w) => w < n).length;

  /** What the keys of this PC's keyboard are called, where the browser can tell. */
  let layout = $state.raw<{ get(code: string): string | undefined } | null>(null);
  $effect(() => {
    const k = (navigator as { keyboard?: { getLayoutMap?: () => Promise<{ get(code: string): string | undefined }> } }).keyboard;
    k?.getLayoutMap?.().then((m) => (layout = m)).catch(() => {});
  });
  /** The PC's keys that play each note. */
  const pc = $derived.by(() => {
    const m = new Map<number, string[]>();
    for (const [code, fromC] of Object.entries(PIANO)) {
      const n = Math.min(NOTES - 1, options.octave * 12 + fromC);
      m.set(n, [...(m.get(n) ?? []), keyLabel(code, layout)]);
    }
    return m;
  });

  /** The notes that sound now, and by which voices. */
  const lit = $derived.by(() => {
    const s = sound.owner === d ? sound.status : null;
    const m = new Map<number, number[]>();
    if (!s || !d.song) return m;
    for (const { voice, note } of sounding(s.registers, s.envelopes, d.song.video)) {
      if (!((d.mute >> voice) & 1)) m.set(note, [...(m.get(note) ?? []), voice]);
    }
    return m;
  });

  let down = $state<number | null>(null);
  function press(n: number) {
    down = n;
    d.jam(n);
  }
  function lift() {
    if (down === null) return;
    down = null;
    d.release();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="piano" aria-label={t.piano} title={t.pianoHelp} onpointerup={lift} onpointerleave={lift} style:--whites={whites.length}>
  {#each keys as n (n)}
    {@const voices = lit.get(n) ?? []}
    <div class={["key", black(n) ? "black" : "white", down === n && "down", voices.length && "lit"]} style:--at={place(n)} style:--voice="var(--voice{(voices[0] ?? 0) % 3})">
      <button
        title={noteName(n)}
        aria-label={noteName(n)}
        aria-pressed={voices.length > 0}
        tabindex="-1"
        onpointerdown={(e) => (e.preventDefault(), press(n))}
        onpointerenter={(e) => e.buttons === 1 && down !== null && down !== n && press(n)}
      ></button>
      <!-- What the eyes need, beside the button: a screen reader has the note's name. -->
      <span class="labels" aria-hidden="true">
        <span>{(pc.get(n) ?? []).join(" ")}</span>
        {#if n % 12 === 0}<span class="name">{noteName(n).replace("-", "")}</span>{/if}
      </span>
    </div>
  {/each}
</div>

<style>
  .piano {
    --voice0: #4ea1ff;
    --voice1: #ffa53d;
    --voice2: #4fd17d;
    position: relative;
    height: 118px;
    flex: none;
    border-top: 1px solid var(--line);
    background: #111;
    user-select: none;
    touch-action: none;
  }
  .key { position: absolute; top: 0; border-radius: 0 0 4px 4px; font-family: var(--mono, monospace); line-height: 1; }
  .white { left: calc(var(--at) * 100% / var(--whites)); width: calc(100% / var(--whites)); height: 100%; background: #e9e9e9; border: 1px solid #444; color: #555; }
  .black { left: calc(var(--at) * 100% / var(--whites) - 100% / var(--whites) * 0.3); width: calc(100% / var(--whites) * 0.6); height: 62%; background: #222; border: 1px solid #000; color: #bbb; z-index: 1; }
  .key button { position: absolute; inset: 0; padding: 0; border: none; border-radius: inherit; background: transparent; }
  .key button:hover:not(:disabled) { background: rgb(128 128 128 / 0.15); }
  .labels { position: absolute; left: 0; right: 0; bottom: 6px; display: flex; flex-direction: column; align-items: center; gap: 2px; font-size: 10px; pointer-events: none; }
  .black .labels { bottom: 5px; }
  .name { font-weight: 600; }
  /* Darker letters: #555 on the light blue is 3.8 to 1, too little for small text. */
  .white.lit { background: color-mix(in srgb, var(--voice) 70%, #fff); color: #222; }
  .black.lit { background: var(--voice); color: #000; }
  .down.white { background: var(--accent); color: #fff; }
  .down.black { background: var(--accent); }
</style>

<script lang="ts">
  /** `reverse`: the part it sizes is on its right, and grows to the left. */
  interface Props { size: number; min: number; max: number; vertical?: boolean; reverse?: boolean; label: string }
  let { size = $bindable(), min, max, vertical = false, reverse = false, label }: Props = $props();
  let from: { at: number; size: number } | null = null;
  const limit = (n: number) => Math.min(max, Math.max(min, n));
  const at = (e: PointerEvent) => (vertical ? (reverse ? -e.clientX : e.clientX) : -e.clientY);

  function key(e: KeyboardEvent) {
    const [more, less] = vertical ? (reverse ? ["ArrowLeft", "ArrowRight"] : ["ArrowRight", "ArrowLeft"]) : ["ArrowUp", "ArrowDown"];
    if (e.key !== more && e.key !== less) return;
    e.preventDefault();
    size = limit(size + (e.key === more ? 20 : -20));
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class={{ vertical }}
  role="separator"
  aria-label={label}
  aria-orientation={vertical ? "vertical" : "horizontal"}
  aria-valuenow={size}
  aria-valuemin={min}
  aria-valuemax={max}
  tabindex="0"
  onkeydown={key}
  onpointerdown={(e) => {
    from = { at: at(e), size };
    e.currentTarget.setPointerCapture(e.pointerId);
  }}
  onpointermove={(e) => from && (size = limit(from.size + at(e) - from.at))}
  onpointerup={() => (from = null)}
></div>

<style>
  div { height: 100%; cursor: row-resize; background: var(--line); background-clip: content-box; padding: 2px 0; touch-action: none; }
  .vertical { cursor: col-resize; padding: 0 2px; }
  div:hover, div:focus-visible { background-color: var(--accent); outline: none; }
</style>

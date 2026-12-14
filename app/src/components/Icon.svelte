<script lang="ts">
  // Our own drawings, 16 by 16. `fill`: filled shapes, `line`: lines.
  const ICONS: Record<string, { line?: string; fill?: string; color?: string }> = {
    newProject: { line: "M2.5 4.5h4l1.5 2h5.5v7h-11z M12 1v4 M10 3h4" },
    open: { line: "M2.5 13.5v-10h4l1.5 2h4.5v2 M2.5 13.5l2-6h10l-2 6z" },
    save: { line: "M2.5 2.5h9l2 2v9h-11z M5 2.5v4h5v-4 M5 13.5v-4h6v4" },
    saveAll: { line: "M1.5 5.5h7l2 2v7h-9z M4 5.5v2.5h4v-2.5 M4 14.5v-3h4v3 M4.5 3v-1.5h7l3 3v7h-2" },
    undo: { line: "M6 3L2.5 6.5L6 10 M2.5 6.5h7a4 3.5 0 0 1 0 7h-2" },
    redo: { line: "M10 3l3.5 3.5L10 10 M13.5 6.5h-7a4 3.5 0 0 0 0 7h2" },
    newFile: { line: "M8 1.5h-4.5v13h9v-6 M12 1v5 M9.5 3.5h5" },
    find: { line: "M10.5 10.5L14 14 M11 6.5a4.5 4.5 0 1 1-9 0a4.5 4.5 0 1 1 9 0z" },
    comment: { line: "M7 4.5h7 M7 8h7 M2 11.5h12 M2 8.5l2.5-5 M4 8.5l2.5-5" },
    uncomment: { line: "M7 4.5h7 M7 8h7 M2 11.5h12 M2 3.5l4 5 M6 3.5l-4 5" },
    run: { fill: "M4 2l9.5 6L4 14z", color: "var(--good)" },
    build: { line: "M8 2v7 M5 6.5l3 3l3-3 M2.5 9v4.5h11v-4.5" },
    stop: { fill: "M3.5 3.5h9v9h-9z", color: "var(--bad)" },
  };
  let { name }: { name: string } = $props();
  const icon = $derived(ICONS[name]);
</script>

<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true" style:color={icon?.color}>
  {#if icon?.fill}<path d={icon.fill} fill="currentColor" />{/if}
  {#if icon?.line}<path d={icon.line} fill="none" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" stroke-linecap="round" />{/if}
</svg>

<style>
  svg { display: block; flex: none; }
</style>

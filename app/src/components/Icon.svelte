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
    findInFiles: { line: "M6.5 12.5h-5v-9h4l1.5 1.5h5v1.5 M13 10a2.5 2.5 0 1 1-5 0a2.5 2.5 0 1 1 5 0z M12.3 11.8l2.2 2.2" },
    back: { line: "M13.5 8h-11 M6.5 4l-4 4l4 4", color: "var(--note)" },
    forward: { line: "M2.5 8h11 M9.5 4l4 4l-4 4", color: "var(--note)" },
    bookmark: { line: "M4.5 1.5h7v13l-3.5-3l-3.5 3z", color: "var(--note)" },
    previousBookmark: { line: "M8.5 1.5h6v12l-3-2.5l-3 2.5z M1.5 8h5 M3.5 6l-2 2l2 2", color: "var(--note)" },
    nextBookmark: { line: "M1.5 1.5h6v12l-3-2.5l-3 2.5z M9.5 8h5 M12.5 6l2 2l-2 2", color: "var(--note)" },
    clearBookmarks: { line: "M2.5 1.5h7v13l-3.5-3l-3.5 3z M10 9.5l4.5 4.5 M14.5 9.5l-4.5 4.5", color: "var(--note)" },
    comment: { line: "M7 4.5h7 M7 8h7 M2 11.5h12 M2 8.5l2.5-5 M4 8.5l2.5-5" },
    uncomment: { line: "M7 4.5h7 M7 8h7 M2 11.5h12 M2 3.5l4 5 M6 3.5l-4 5" },
    run: { fill: "M4 2l9.5 6L4 14z", color: "var(--good)" },
    build: { line: "M8 2v7 M5 6.5l3 3l3-3 M2.5 9v4.5h11v-4.5" },
    runOnly: { line: "M4.5 2.5l8.5 5.5L4.5 13.5z", color: "var(--good)" },
    cancel: { line: "M3.5 3.5l9 9 M12.5 3.5l-9 9", color: "var(--bad)" },
    pause: { fill: "M4 3h3v10H4z M9 3h3v10H9z", color: "var(--note)" },
    restart: { line: "M13 8a5 5 0 1 1-1.6-3.7 M13 1.8v3.4h-3.4", color: "var(--good)" },
    stepInto: { line: "M8 1.5v7 M5 6l3 3l3-3", fill: "M6.2 12.6a1.8 1.8 0 1 0 3.6 0a1.8 1.8 0 1 0-3.6 0z", color: "var(--note)" },
    stepOver: { line: "M2 9a6 6 0 0 1 11-2 M13.4 3v4.2h-4.2", fill: "M6.2 12.6a1.8 1.8 0 1 0 3.6 0a1.8 1.8 0 1 0-3.6 0z", color: "var(--note)" },
    stepOut: { line: "M8 9V2 M5 4.5l3-3l3 3", fill: "M6.2 12.6a1.8 1.8 0 1 0 3.6 0a1.8 1.8 0 1 0-3.6 0z", color: "var(--note)" },
    pencil: { line: "M3 13l1-3.5L11.5 2l2.5 2.5L6.5 12z M10 3.5L12.5 6" },
    line: { line: "M2.5 13.5l11-11" },
    rectangle: { line: "M2.5 3.5h11v9h-11z" },
    box: { fill: "M2.5 3.5h11v9h-11z" },
    ellipse: { line: "M2 8a6 4.5 0 1 0 12 0a6 4.5 0 1 0-12 0z" },
    disc: { fill: "M2 8a6 4.5 0 1 0 12 0a6 4.5 0 1 0-12 0z" },
    fill: { line: "M7 2.5l5.5 5.5L7.5 13L2 7.5z M3 7.5h9", fill: "M13.5 9.5q1.6 2.4 0 3.2q-1.6-.8 0-3.2z" },
    flipH: { line: "M8 1.5v13 M5.5 4L1.5 12h4z", fill: "M10.5 4l4 8h-4z" },
    flipV: { line: "M1.5 8h13 M4 5.5L12 1.5v4z", fill: "M4 10.5l8 4v-4z" },
    quarter: { line: "M3 13.5v-3a6 6 0 0 1 6-6h4 M10.5 1.5l3 3l-3 3" },
    newFrame: { line: "M1.5 4.5h8v9h-8z M12.5 4v5 M10 6.5h5" },
    removeFrame: { line: "M1.5 4.5h8v9h-8z M10.8 4.7l3.6 3.6 M14.4 4.7l-3.6 3.6" },
    play: { line: "M1.5 2.5h13v11h-13z", fill: "M6 5l5 3l-5 3z" },
    onion: { line: "M1.5 2.5h8v8h-8z M6.5 5.5h8v8h-8z" },
    stage: { line: "M1.5 2.5h13v11h-13z", fill: "M4 5h3v3h-3z M9 7h3v3h-3z" },
    grid: { line: "M2 2h12v12h-12z M6 2v12 M10 2v12 M2 6h12 M2 10h12" },
    random: { line: "M2.5 2.5h11v11h-11z", fill: "M4 4h2v2h-2z M10 4h2v2h-2z M7 7h2v2h-2z M4 10h2v2h-2z M10 10h2v2h-2z" },
    objects: { line: "M3.5 14.5v-12 M3.5 2.5h9l-2 3l2 3h-9" },
    zoomIn: { line: "M10.5 10.5L14 14 M11 6.5a4.5 4.5 0 1 1-9 0a4.5 4.5 0 1 1 9 0z M4.5 6.5h4 M6.5 4.5v4" },
    zoomOut: { line: "M10.5 10.5L14 14 M11 6.5a4.5 4.5 0 1 1-9 0a4.5 4.5 0 1 1 9 0z M4.5 6.5h4" },
    preview: { line: "M1.5 3.5h13v9h-13z M5.5 14.5h5", fill: "M6.5 5.5l4 2.5l-4 2.5z" },
    stop: { fill: "M3.5 3.5h9v9h-9z", color: "var(--bad)" },
    spray: { line: "M8.5 7.5h5v7h-5z M10 7.5v-2h2v2 M10.5 5.5l-2-2", fill: "M2 3h1.2v1.2H2z M4.5 1.5h1.2v1.2H4.5z M3.5 5.5h1.2v1.2H3.5z M1.5 7.5h1.2v1.2H1.5z M5 8h1.2v1.2H5z" },
    picker: { line: "M2.5 13.5l1-3l6-6l2 2l-6 6z M9.5 4.5l2-2a1.4 1.4 0 0 1 2 2l-2 2" },
    select: { line: "M2.5 2.5h3 M7.5 2.5h3 M12.5 2.5h1v1 M13.5 5.5v3 M13.5 10.5v3h-1 M10.5 13.5h-3 M5.5 13.5h-3v-1 M2.5 10.5v-3 M2.5 5.5v-3" },
    mirror: { line: "M8 1.5v13", fill: "M6.5 5L2 8l4.5 3z M9.5 5L14 8l-4.5 3z" },
    mirrorDown: { line: "M1.5 8h13", fill: "M5 6.5L8 2l3 4.5z M5 9.5L8 14l3-4.5z" },
    clash: { line: "M2 2h12v12h-12z M8 2v12 M2 8h12", fill: "M8.6 2.6h4.8v4.8H8.6z", color: "var(--bad)" },
    follow: { line: "M2.5 2.5h11v11h-11z M2.5 6.5h11", fill: "M8 8.5l3 3h-6z" },
    octaveUp: { line: "M3 13.5v-8l2-2l2 2v8 M10.5 9V2 M8 4.5l2.5-2.5l2.5 2.5" },
    octaveDown: { line: "M3 13.5v-8l2-2l2 2v8 M10.5 2v7 M8 6.5l2.5 2.5l2.5-2.5" },
    transposeUp: { line: "M8 13.5V3 M4.5 6.5L8 3l3.5 3.5" },
    transposeDown: { line: "M8 2.5V13 M4.5 9.5L8 13l3.5-3.5" },
    insertRow: { line: "M1.5 3.5h13 M1.5 12.5h13 M8 5.5v5 M5.5 8h5" },
    deleteRow: { line: "M1.5 3.5h13 M1.5 12.5h13 M5.5 8h5" },
    voice1: { line: "M2 9.5l2.5-5l2.5 9l2.5-9l2.5 9l2-4.5", fill: "M12.5 1.5h2v3h-2z" },
    voice2: { line: "M2 9.5l2.5-5l2.5 9l2.5-9l2.5 9l2-4.5", fill: "M12.5 1.5h2v1.2h-2z M12.5 3.3h2v1.2h-2z" },
    voice3: { line: "M2 9.5l2.5-5l2.5 9l2.5-9l2.5 9l2-4.5", fill: "M12.5 1h2v1h-2z M12.5 2.5h2v1h-2z M12.5 4h2v1h-2z" },
    fix: { line: "M2 2h12v12h-12z M8 2v12 M2 8h12 M9.5 5l1.5 1.5L13.5 3", color: "var(--good)" },
    curve: { line: "M2.5 13.5Q4 2.5 13.5 2.5" },
    polygon: { line: "M3 13.5l-1.5-6l6.5-5l6.5 4l-2 7z" },
    filledPolygon: { fill: "M3 13.5l-1.5-6l6.5-5l6.5 4l-2 7z" },
    gradient: { line: "M2.5 2.5h11v11h-11z", fill: "M2.5 2.5h2v11h-2z M5.5 2.5h1.5v11H5.5z M8 2.5h1v11H8z M10 2.5h.6v11H10z" },
    lines: { line: "M1.5 3.5h13 M1.5 6.5h13 M1.5 9.5h13 M1.5 12.5h13", fill: "M1.5 5.5h13v2h-13z" },
    wrap: { line: "M2.5 2.5h11v11h-11z M1 8h4 M11 8h4", fill: "M3.5 6.5l2 1.5l-2 1.5z M12.5 6.5l2 1.5l-2 1.5z" },
    stencil: { line: "M2.5 2.5h11v11h-11z", fill: "M5 5h6v6h-6z" },
    newLayer: { line: "M1.5 9.5l6.5 3.5l6.5-3.5 M1.5 6.5l6.5-3.5l6.5 3.5l-6.5 3.5z M12 0.5v4 M10 2.5h4" },
    mergeDown: { line: "M1.5 10.5l6.5 3.5l6.5-3.5 M8 1.5v7 M5 5.5l3 3l3-3" },
    magnifier: { line: "M10.5 10.5L14 14 M11 6.5a4.5 4.5 0 1 1-9 0a4.5 4.5 0 1 1 9 0z", fill: "M5 5h3v3h-3z" },
    // An eraser.
    clear: { line: "M5.5 13.5l-3-3l7-7l5 5l-5 5z M6 6.5l5 5 M5.5 13.5h9" },
    // Half filled, half empty: dots change places.
    invert: { line: "M2.5 2.5h11v11h-11z", fill: "M2.5 2.5h5.5v11H2.5z" },
    // Frames behind each other: the change is for all of them.
    allFrames: { line: "M5.5 1.5h9v9 M3.5 3.5h9v9 M1.5 5.5h9v9h-9z" },
    // Two sprites side by side, as one picture.
    join: { line: "M1.5 3.5h13v9h-13z M8 3.5v9", fill: "M4 6h2v4h-2z M10 6h2v4h-2z" },
    // A letter: text as a brush.
    text: { line: "M3.5 13.5l4.5-11l4.5 11 M5.2 9.5h5.6" },
    // The picture moves: four arrows.
    move: { line: "M8 1.5v13 M1.5 8h13 M6 3.5l2-2l2 2 M6 12.5l2 2l2-2 M3.5 6l-2 2l2 2 M12.5 6l2 2l-2 2" },
    // The bytes beside the dots.
    bytes: { line: "M1.5 3.5h5v9h-5z M9 4.5h5.5 M9 8h5.5 M9 11.5h5.5" },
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

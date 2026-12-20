<script lang="ts">
  import { onMount, tick } from "svelte";
  import { musicKeys, musicToolbar, refreshMidi } from "../lib/commands";
  import { keyText, plain, strokeOf } from "../lib/menu";
  import { KEY_GATE, KEY_OFF, options, orderText, parts, PIANO, sound, type MusicDesigner } from "../lib/music.svelte";
  import { t } from "../lib/strings";
  import Effects from "./Effects.svelte";
  import Icon from "./Icon.svelte";
  import Instrument from "./Instrument.svelte";
  import Piano from "./Piano.svelte";
  import SidView from "./SidView.svelte";

  let { d }: { d: MusicDesigner } = $props();
  let grid = $state<HTMLElement>();
  /** Mistakes of the orderlists and the tune, beside their fields. */
  /** For each voice's orderlist; the tune's and song's settings have their own. */
  let wrong = $state<(string | null)[]>([null, null, null, null, null, null]);
  let wrongSettings = $state<string | null>(null);

  const song = $derived(d.song);
  const tune = $derived(song?.tunes[d.tune]);
  const status = $derived(sound.owner === d ? sound.status : null);
  /** Where each voice is heard, if it is the pattern that is shown. */
  const voices = $derived(Array.from({ length: d.voices }, (_, v) => v));
  const heard = $derived(
    voices.map((v) => {
      const p = status?.tune === d.tune ? status.positions[v] : null;
      return p && p.pattern === d.patterns[v] ? p.row : -1;
    }),
  );

  onMount(() => {
    d.focus();
    void refreshMidi();
    grid?.focus();
  });

  // The cursor follows what plays.
  $effect(() => {
    void sound.status;
    d.follow();
  });

  // The row of the cursor stays in sight.
  $effect(() => {
    void d.row;
    void d.voice;
    void tick().then(() => grid?.querySelector(".row.cursor")?.scrollIntoView({ block: d.playing && options.follow ? "center" : "nearest" }));
  });

  /** The text of a row in the voice's pattern, or nothing behind its end. */
  const rowOf = (v: number, r: number) => {
    const p = d.patterns[v];
    return p === null || p === undefined ? null : (song?.patterns[p]?.[r] ?? null);
  };

  function key(e: KeyboardEvent) {
    const target = e.target as HTMLElement;
    if (target.matches("input, textarea, select")) return;
    const stroke = strokeOf(e);
    const onGrid = target === grid && d.view === "tracker";
    const plainKey = !e.ctrlKey && !e.altKey && !e.metaKey;
    let used = true;
    if (onGrid && plainKey && !e.shiftKey && d.column === 0 && PIANO[e.code] !== undefined) {
      if (!e.repeat) d.note(PIANO[e.code]!, e.code);
    } else if (onGrid && plainKey && !e.shiftKey && d.column === 0 && e.code === KEY_OFF) {
      d.keyOff();
    } else if (onGrid && plainKey && e.shiftKey && d.column === 0 && e.code === KEY_GATE) {
      d.keyOn();
    } else if (onGrid && plainKey && d.column > 0 && /^[0-9a-f]$/i.test(e.key)) {
      d.digit(e.key);
    } else if (onGrid && ["arrowup", "arrowdown", "shift+arrowup", "shift+arrowdown"].includes(stroke)) {
      d.move(stroke.endsWith("up") ? -1 : 1, e.shiftKey);
    } else if (onGrid && ["pageup", "pagedown", "shift+pageup", "shift+pagedown"].includes(stroke)) {
      d.move(stroke.endsWith("up") ? -16 : 16, e.shiftKey);
    } else if (onGrid && (stroke === "home" || stroke === "end")) {
      d.goTo(d.voice, stroke === "home" ? 0 : d.rows - 1);
    } else if (onGrid && (stroke === "arrowleft" || stroke === "arrowright")) {
      d.moveColumn(stroke === "arrowleft" ? -1 : 1);
    } else if (onGrid && (stroke === "tab" || stroke === "shift+tab")) {
      d.goTo((d.voice + (stroke === "tab" ? 1 : d.voices - 1)) % d.voices, d.row, 0);
    } else if (stroke === "escape" && d.mark !== null) {
      d.mark = null;
    } else if (target.matches("button") && (stroke === "enter" || stroke === " ")) {
      used = false;
    } else {
      // One key can mean two things, play and stop: only one is possible at a time.
      const found = musicKeys().filter((c) => c.keys?.includes(stroke));
      const c = found.find((c) => c.enabled?.() ?? true);
      if (c) void c.run();
      else used = found.length > 0;
    }
    if (!used) return;
    e.preventDefault();
    e.stopPropagation();
  }

  function keyUp(e: KeyboardEvent) {
    d.up(e.code);
  }

  function click(v: number, r: number, column: number) {
    d.goTo(v, r, column);
    grid?.focus();
  }

  function orderlist(v: number, text: string) {
    wrong[v] = d.setOrders(v, text);
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="designer" onkeydown={key} onkeyup={keyUp} onfocusin={() => d.focus()}>
  {#if !song || !tune}
    <div class="message">
      <p>{t.badSong}</p>
      <p><code>{d.problem?.line ? `${d.problem.line}: ` : ""}{d.problem?.message}</code></p>
      <p class="quiet">{t.viewCodeHint}</p>
    </div>
  {:else}
    <div class="bar" role="toolbar" aria-label={t.musicTools}>
      {#each musicToolbar() as c, i (i)}
        {#if c === "-"}<span class="gap"></span>{:else}
          {@const name = plain(c.label)}
          <button
            class="plain"
            title={c.keys?.[0] ? `${name} (${keyText(c.keys[0])})` : name}
            aria-label={name}
            aria-pressed={c.checked?.()}
            disabled={!(c.enabled?.() ?? true)}
            onpointerdown={(e) => e.preventDefault()}
            onclick={() => c.run()}
          ><Icon name={c.icon!} /></button>
        {/if}
      {/each}
      <span class="gap"></span>
      <span class="quiet small" title={t.octaveTip}>{t.octave} {options.octave}</span>
      <label class="small" title={t.stepTip}>{t.step} <input type="number" min="0" max="16" bind:value={options.step} /></label>
      <span class="views" role="tablist">
        <button role="tab" class="plain" aria-selected={d.view === "tracker"} onclick={() => (d.view = "tracker")}>{t.trackerView}</button>
        <button role="tab" class="plain" aria-selected={d.view === "effects"} onclick={() => (d.view = "effects")}>{t.effectsView}</button>
      </span>
    </div>

    {#if d.view === "tracker"}
      <div class="orders scroll">
        <label>{t.tune}
          <select value={d.tune} onchange={(e) => d.chooseTune(Number(e.currentTarget.value))}>
            {#each song.tunes as x, i (i)}<option value={i}>{i + 1}: {x.name}</option>{/each}
          </select>
        </label>
        <label>{t.name}
          <input value={tune.name} onchange={(e) => (wrongSettings = d.setTune({ name: e.currentTarget.value.trim().toUpperCase() }))} spellcheck="false" />
        </label>
        <label title={t.tempoTip}>{t.tempo}
          <input value={tune.groove?.length ? tune.groove.join(" ") : String(tune.tempo)} onchange={(e) => (wrongSettings = d.setTempo(e.currentTarget.value))} spellcheck="false" />
        </label>
        {#if wrongSettings}<p class="bad small">{wrongSettings}</p>{/if}
        <h3>{t.orderlists}</h3>
        {#each voices as v (v)}
          <div class="voice">
            <span class="quiet small">{t.voice(v + 1)}</span>
            <div class="entries">
              {#each d.orderlists[v] ?? [] as o, i (i)}
                <button
                  class={["plain", o.kind, d.entries[v] === i && "shown", status?.tune === d.tune && status.positions[v]?.entry === i && "heard"]}
                  title={o.kind === "pattern" ? t.showPattern : ""}
                  onclick={() => d.showEntry(v, i)}>{orderText(o)}</button
                >
              {/each}
            </div>
            <input
              class="mono"
              aria-label={t.orderlistOf(v + 1)}
              value={tune.voices[v]}
              spellcheck="false"
              onchange={(e) => orderlist(v, e.currentTarget.value)}
              onkeydown={(e) => e.key === "Enter" && orderlist(v, e.currentTarget.value)}
            />
            {#if wrong[v]}<p class="bad small">{wrong[v]}</p>{/if}
          </div>
        {/each}
        <p class="quiet small">{t.orderlistHelp}</p>
        {#if d.here}
          <label title={t.rowsTip}>{t.rowsOf(d.here.pattern.toString(16).toUpperCase().padStart(2, "0"))}
            <input type="number" min="1" max="256" value={d.here.rows.length} onchange={(e) => d.setLength(Number(e.currentTarget.value))} />
          </label>
        {/if}
        <h3>{t.songSettings}</h3>
        {#each ["title", "author", "released"] as const as k (k)}
          <label title={t.songInfoTip}>{t.songInfo[k]}
            <input value={song[k]} maxlength="32" spellcheck="false" onchange={(e) => (wrongSettings = d.setSong({ [k]: e.currentTarget.value }))} />
          </label>
        {/each}
        <label title={t.chipTip}>{t.chip}
          <select value={song.model} onchange={(e) => void d.setSong({ model: e.currentTarget.value as "Mos6581" })}>
            <option value="Mos6581">6581</option>
            <option value="Mos8580">8580</option>
          </select>
        </label>
        <label>{t.video}
          <select value={song.video} onchange={(e) => void d.setSong({ video: e.currentTarget.value as "Pal" })}>
            <option value="Pal">PAL, 50 Hz</option>
            <option value="Ntsc">NTSC, 60 Hz</option>
          </select>
        </label>
        <label title={t.speedTip}>{t.speed}
          <select value={song.speed} onchange={(e) => void d.setSong({ speed: Number(e.currentTarget.value) })}>
            {#each [1, 2, 3, 4, 5, 6, 7, 8] as n (n)}
              <option value={n}>{n === 1 ? t.speedOnce : t.speedTimes(n)}</option>
            {/each}
          </select>
        </label>
        <label title={t.secondSidTip}>{t.secondSid}
          <select
            value={song.secondSid ?? 0}
            onchange={(e) => {
              const a = Number(e.currentTarget.value);
              wrongSettings = d.setSong({ secondSid: a || null });
            }}
          >
            <option value={0}>{t.secondSidNone}</option>
            {#each [0xd420, 0xd500, 0xde00] as a (a)}
              <option value={a}>${a.toString(16).toUpperCase()}</option>
            {/each}
          </select>
        </label>
        <label title={t.hardRestartTip}>{t.hardRestartAdsr}
          <input
            class="mono"
            value={song.hardRestart.map((x) => x.toString(16).toUpperCase().padStart(2, "0")).join(" ")}
            spellcheck="false"
            onchange={(e) => {
              const [a, b] = e.currentTarget.value.trim().split(/\s+/).map((x) => parseInt(x, 16));
              if (a! >= 0 && a! < 256 && b! >= 0 && b! < 256) d.setSong({ hardRestart: [a!, b!] });
            }}
          />
        </label>
      </div>

      <div class="center">
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
      <div class="patterns scroll" bind:this={grid} tabindex="0" role="grid" aria-label={t.patterns}>
        <div class="head row" role="row">
          <span class="number" role="columnheader"></span>
          {#each voices as v (v)}
            {@const p = d.patterns[v]}
            <span role="columnheader"><button
              class={["plain", "cell", (d.mute >> v) & 1 && "muted"]}
              title={t.muteTip}
              onclick={(e) => d.toggleMute(v, e.ctrlKey)}
            >{t.voice(v + 1)} · {p === null || p === undefined ? "–" : p.toString(16).toUpperCase().padStart(2, "0")}</button></span>
          {/each}
        </div>
        {#each { length: d.rows } as _, r (r)}
          <div class={["row", r % 4 === 0 && "beat", r === d.row && "cursor"]} role="row">
            <span class="number" role="rowheader">{r.toString(16).toUpperCase().padStart(2, "0")}</span>
            {#each voices as v (v)}
              {@const text = rowOf(v, r)}
              {@const here = r === d.row && v === d.voice}
              {@const [a, b] = d.mark !== null && v === d.voice ? [Math.min(d.mark, d.row), Math.max(d.mark, d.row)] : [-1, -2]}
              <span role="gridcell" class={["cell", heard[v] === r && "heard", r >= a && r <= b && "marked", (d.mute >> v) & 1 && "muted"]}>
                {#if text !== null}
                  {@const [note, ins, cmd] = parts(text)}
                  {#each [note, ins.charAt(0), ins.charAt(1), cmd.charAt(0), cmd.charAt(1), cmd.charAt(2)] as piece, c (c)}
                    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
                    <span class={["c" + c, here && d.column === c && "at", piece.startsWith(".") && "empty", note === "===" && c === 0 && "off"]} onpointerdown={(e) => (e.preventDefault(), click(v, r, c))}
                      >{piece}</span
                    >{#if c === 0 || c === 2}&nbsp;{/if}
                  {/each}
                {/if}
              </span>
            {/each}
          </div>
        {/each}
      </div>

      <Piano {d} />
      </div>
      <div class="side scroll">
        <Instrument {d} />
        <SidView s={status} video={song.video} mute={d.mute} />
      </div>
    {:else}
      <Effects {d} />
    {/if}
    {#if sound.error}<p class="error bad small" role="alert">{sound.error}</p>{/if}
  {/if}
</div>

<style>
  .designer { position: absolute; inset: 0; background: var(--ground); display: grid; grid-template: auto minmax(0, 1fr) / 220px minmax(0, 1fr) 300px; }
  .bar { grid-column: 1 / -1; display: flex; gap: 1px; padding: 2px 8px; border-bottom: 1px solid var(--line); align-items: center; }
  .bar button { padding: 5px 6px; border-radius: 3px; }
  .bar button[aria-pressed="true"] { background: var(--hover); border-color: var(--accent); }
  .bar label { display: flex; align-items: center; gap: 4px; margin-left: 10px; }
  .bar input { width: 44px; }
  .gap { width: 1px; height: 18px; background: var(--line); margin: 0 5px; }
  .views { margin-left: auto; display: flex; gap: 2px; }
  .views button { padding: 3px 10px; color: var(--quiet); }
  .views button[aria-selected="true"] { color: var(--text); background: var(--hover); }
  .small { font-size: 12px; }
  .mono { font-family: var(--mono, monospace); }
  .orders { border-right: 1px solid var(--line); padding: 8px 10px; display: flex; flex-direction: column; gap: 6px; min-height: 0; }
  .orders > label { display: grid; grid-template-columns: 70px 1fr; align-items: center; gap: 6px; font-size: 13px; }
  .orders input, .orders select { min-width: 0; width: 100%; }
  h3 { margin: 8px 0 0; font-size: 12px; font-weight: 600; color: var(--quiet); text-transform: uppercase; letter-spacing: 0.04em; }
  .voice { display: grid; gap: 3px; }
  .entries { display: flex; flex-wrap: wrap; gap: 2px; }
  .entries button { font-family: var(--mono, monospace); font-size: 12px; padding: 1px 4px; border-radius: 2px; }
  .entries .transpose, .entries .loop, .entries .end { color: var(--quiet); }
  .entries .shown { background: var(--hover); outline: 1px solid var(--accent); }
  .entries .heard { color: var(--good); }
  .center { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  .patterns { flex: 1; min-width: 0; min-height: 0; overflow: auto; font-family: var(--mono, monospace); font-size: 13px; background: var(--field); outline: none; padding-bottom: 40vh; }
  .patterns:focus .row.cursor { background: #2a3a55; }
  .row { display: flex; white-space: pre; line-height: 19px; }
  .row.beat { background: #ffffff08; }
  .row.cursor { background: #ffffff14; }
  .head { position: sticky; top: 0; background: var(--raised); z-index: 1; border-bottom: 1px solid var(--line); }
  .head button { font-family: inherit; font-size: 12px; text-align: left; border-radius: 0; }
  .number { width: 34px; flex: none; text-align: right; padding-right: 8px; color: var(--quiet); }
  .cell { width: 118px; flex: none; padding: 0 8px; border-left: 1px solid var(--line); }
  .cell.heard { background: #2f6b3a66; }
  .cell.marked { background: #3d5f9955; }
  .cell.muted { opacity: 0.45; }
  .cell span { cursor: text; }
  .cell .empty { color: #ffffff40; }
  .cell .c1, .cell .c2 { color: #9cdcfe; }
  .cell .c3, .cell .c4, .cell .c5 { color: #dcdcaa; }
  .cell .off { color: var(--quiet); }
  .patterns:focus .cell .at { background: var(--accent); color: #fff; }
  .cell .at { outline: 1px solid var(--accent); }
  .side { border-left: 1px solid var(--line); padding: 8px 12px; display: flex; flex-direction: column; gap: 10px; min-height: 0; }
  .message { grid-column: 1 / -1; grid-row: 2; align-self: center; justify-self: center; text-align: center; display: grid; gap: 8px; padding: 20px; }
  .error { position: absolute; bottom: 4px; left: 230px; margin: 0; padding: 4px 8px; background: var(--raised); border: 1px solid var(--bad); }
  .bad { color: var(--bad); margin: 0; }
  p { margin: 0; }
</style>

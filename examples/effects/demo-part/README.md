# A demo part

Music from the tracker, two raster bars that swing against each other, a logo whose colours run, and a
scroller at the bottom: everything at once, 50 times a second. This is how the effects of the other
examples come together.

![What it shows](picture.png)

## How it works

Three things share each picture:

- **The music** runs in the SDK's background interrupt, 50 times a second, beside the raster list.
- **The copper list**: two bars, and the fine scrolling for the scroller's row, on and off.
- **The main program**, once per picture below the scroller: the bars' new lines, the scroller's next
  dot, and the logo's colours, one column further.

The bars move against each other, but they never cross: the copper needs 10 lines before a bar. So the
gold bar swings in the upper half (line 110 to 146), the sea bar in the lower one (205 up to 169).

## Timing

```text
line  67 ─── the logo, rows 2 to 6: colours from the colour RAM
line 110 ═══ gold bar, + 0 to 36
line 205 ═══ sea bar,  − 0 to 36
line 233 ─── $D016: the scroller's fine scrolling
line 235 ─── row 23: the scroller
line 245 ─── $D016: 0
line 251 ─── the main program: next lines, next dot, logo colours (160 bytes)
         ─── the music: once per picture, in its interrupt
```

## The code

```rust
static LIST: Copper<4> = Copper::new([
    copper::bar(GOLD_TOP, &GOLD),
    copper::bar(SEA_BOTTOM, &SEA),
    copper::scroll_x(ROW_LINE - 2, 7),
    copper::scroll_x(ROW_LINE + 10, 0),
]);

assets::music::TITLE.play();   // the tune runs by itself from now on
LIST.start();
loop {
    vic::wait_line(ROW_LINE + 16);
    let s = SWING[time % 64] as u16;
    LIST.set(0, copper::bar(GOLD_TOP + s, &GOLD));
    LIST.set(1, copper::bar(SEA_BOTTOM - s, &SEA));
    LIST.set(2, copper::scroll_x(ROW_LINE - 2, scroller.advance(2)));
    // ... the logo's colours
}
```

## Rust or assembly

| Part | In | Why |
|---|---|---|
| bars, fine scrolling | the SDK's assembly | colours and scrolling in exact cycles of their lines |
| the music player | assembly (`c64/cc64-player`, built with the song) | 50 times a second, as short as possible, in an interrupt |
| moving, the scroller's characters, the logo's colours | Rust | once per picture, after line 251 |

## Try this

- Write your own tune in the tracker: open `assets/music.song.ron`.
- A third bar: where is there room for it?
- Let the logo bounce with `fx::fld`, as in the example `fld`.

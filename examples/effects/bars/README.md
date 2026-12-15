# Raster bars

Bars of colour across the whole picture, colours that run through them, and a line of text that waves.
Nothing on the screen moves in memory: a list of changes tells the VIC new colours and a new scrolling
at certain lines, in every picture.

![What it shows](picture.png)

## How it works

The VIC draws the picture line by line, and it can interrupt the processor at a line. A **bar** is an
interrupt that waits for its line and then writes a new colour to the border and the background in each
of the following 13 lines, exactly when the VIC begins the line. **Colour cycling**: each bar shows 13
colours of a longer rainbow, beginning one further in each picture, so the colours run through it.
**The wave** writes the horizontal fine scrolling (`$D016`, 0 to 7 dots) in each line of two text rows:
each line is pushed by its own number of dots.

## Timing

```text
line  70 ═══ bar: 13 lines, a colour in each        ┐
line 100 ═══ bar: 13 lines                          │ the copper list, in interrupts
line 139 ~~~ wave: 16 lines, a $D016 value in each  │
line 200 ═══ bar: 13 lines                          ┘
line 215 ─── the main program: the next picture's colours (LIST.set)
line 311     the last line; then line 0 of the next picture
```

In each line of a bar the processor has 63 cycles, and it needs them: it waits for the line, writes
two registers, takes the next colour. Every eighth line of the text area is a **bad line**: the VIC
takes 40 of the 63 cycles to read the next row of characters. A routine that writes in each line has
to fit into what is left there too: that is why it is assembly with counted cycles.

## The code

```rust
// Sorted by line. Between two entries 8 lines, 10 before a bar or a wave: time to get ready.
static LIST: Copper<4> = Copper::new([
    copper::bar(70, &STEEL),
    copper::bar(100, &STEEL),
    copper::wave(TEXT_LINE, &WAVE),
    copper::bar(200, &STEEL),
]);

loop {
    vic::wait_line(215);                                  // below the last bar
    let colors = |from: usize| -> &'static [Color] { &RAINBOW[from % 16..][..13] };
    LIST.set(0, copper::bar(70, colors(time)));            // 13 colours from another place
    LIST.set(1, copper::bar(100, colors(time + 5)));
    LIST.set(2, copper::wave(TEXT_LINE, &WAVE[time / 2 % 16..][..16]));
}
```

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the bars and the wave, line by line | the SDK's assembly (`c64lib-copper64`) | a write in the wrong cycle moves the edge of a colour; compiled code can't promise cycles |
| the stable start of each interrupt | the SDK's assembly (`c64-irq`) | an interrupt begins up to 7 cycles late; it waits that out |
| which colours, where, how they move | Rust, once per picture | there is time: from line 215 to line 70 of the next picture |

## Try this

- A fourth bar: it needs 23 lines of room, 13 for itself and 10 before it.
- Let the bars move up and down, as in the basic example `raster`.
- Make the wave twice as high: 7 dots is the most `$D016` has.

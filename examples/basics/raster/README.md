# Raster interrupts

One screen in three parts with colours of their own, and two bars of colour that swing up and down and
stand still to the dot while they do.

![What it shows](picture.png)

## Why it works

The VIC draws the picture line by line, 312 lines 50 times a second on a European C64, and it knows
which line it is at. It can interrupt the processor when it reaches a line you choose: a **raster
interrupt**. The interrupt changes a colour, and from that line on the picture has the new one. The
border and the background have one colour each for the whole screen; with interrupts they have one
for each part.

`Copper` is a list of such changes, sorted by line (the name comes from the Amiga's chip that does the
same). A `bar` changes the colour in every line, 13 times: the processor does nothing else meanwhile.

For a bar to stand still, each change must come in the same **clock cycle** of its line in every
picture, or its edge flickers by a few dots. An interrupt can't start in the middle of an instruction,
so it begins up to 7 cycles late. The SDK makes it **stable**: it measures the delay and waits it out.

The list may change while it runs, but only where the beam isn't: the program waits for a line below
the bars (`vic::wait_line`) and then moves them.

## Timing

```text
line   0 ┬ top border                        light blue / blue (from line 295 of the last picture)
      51 ┼ text, row 0
     107 ┼ MIDDLE ─────────────────────────── black / black
     121 ┼ GOLD bar, 13 lines, + 0 to 24 ════ one colour per line
     148 ┼ ICE bar, 13 lines, + 0 to 24  ════ one colour per line
     195 ┼ BOTTOM ─────────────────────────── dark grey / black
     203 ┼ the program moves the bars here
     251 ┼ bottom border
     295 ┼ LAST ───────────────────────────── light blue / blue, for the next picture
     311 ┴ the last line; then line 0 again
```

Between two changes the copper needs 8 lines, and 10 before a bar: it has to be ready before its line
comes. That is why the bars swing by 24 lines, not more.

## Memory

| Address | What |
|---|---|
| `$D012`, `$D011` bit 7 | the line the VIC draws now, and the line for the interrupt |
| `$D019`, `$D01A` | the VIC's interrupt: what happened, what may interrupt |
| CIA 2, timer B | the SDK's clock for the stable interrupts |
| `$D020`, `$D021` | border, background |

## The SDK

| What | Does |
|---|---|
| `Copper::new([...])`, `.start()` | the list, and its interrupts from now on |
| `copper::border_and_background(line, a, b)` | from `line` on, these two colours |
| `copper::bar(line, &colors)` | one colour per line, border and background |
| `ZONES.set(i, entry)` | replaces an entry, also while the list runs |
| `vic::wait_line(n)` | waits until the beam is at line `n` |

## Try this

- Move `BOTTOM` up by a row, and make `SWING` smaller so that the ice bar still fits.
- Give the gold bar more lines: 21 colours instead of 13.
- Remove `MIDDLE`: what colour has the screen between the bars now?

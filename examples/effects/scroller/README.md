# Smooth scroller

One line of text glides from the right to the left, a dot in each picture, while the rest of the
screen stands still. The demo scene's oldest effect.

![What it shows](picture.png)

## How it works

The VIC can move the whole screen 0 to 7 dots to the side (`$D016`, bits 0 to 2). The scroller row
gets its own value with two raster interrupts: two lines above it the fine scrolling becomes the
scroller's, two lines below it 0 again. So only this row moves.

7, 6, 5 ... 0 dots: then the row's characters move one place to the left in memory, the next
character of the text comes in at the right, and the fine scrolling begins at 7 again. That is
`Scroller::advance`: it gives the fine scrolling, and moves the characters when it is time.

The colours don't move with the characters: they belong to the places. That is why the letters get
darker at both edges.

## Timing

```text
line 209 ─── $D016: the scroller's 0 to 7      (copper list)
line 211 ┬── row 20: the scroller
line 218 ┴
line 221 ─── $D016: 0, for the rest            (copper list)
line 227 ─── main program: the next value, and every 8th picture the characters move one place
```

## The code

```rust
static LIST: Copper<2> = Copper::new([
    copper::scroll_x(FIRST_LINE - 2, 7),
    copper::scroll_x(FIRST_LINE + 10, 0),
]);

loop {
    vic::wait_line(FIRST_LINE + 16);   // the beam is below the row
    let fine = scroller.advance(1);     // 1 dot; every 8th time the characters move
    LIST.set(0, copper::scroll_x(FIRST_LINE - 2, fine));
}
```

## Rust or assembly

| Part | In | Why |
|---|---|---|
| `$D016` at the row's lines | the SDK's assembly | within a line; a few cycles late would be all right here, but the copper is exact anyway |
| moving 39 characters | Rust (`Scroller::step`), with the SDK's copy routine | 39 bytes, once in 8 pictures: no hurry |
| the text, the speed | Rust | once per picture |

## Try this

- `scroller.advance(2)`: twice as fast. Up to 8 works.
- A second scroller in another row, the other way round: it needs its own two entries.
- Put the scroller in a raster bar: `copper::background_bar` behind its row.

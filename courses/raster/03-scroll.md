+++
id = "scroll"
title = "A smooth scroller"
sdk = "0.1"
requires = ["bars"]
minutes = 25
+++

Characters stand at 40 places in a row: text that moves a whole place at a time jumps 8 dots. The VIC can
move the whole screen by 0 to 7 dots to the right, the *fine scrolling* in the lowest 3 bits of $D016.
Together they make a line of text that runs smoothly: 7, 6, ... 0 dots, then the characters move by one
place, and it begins at 7 again.

## Only one row

The fine scrolling moves the whole screen. A scroller in one row needs it only there: a copper list sets it
for the row and back to 0 below:

```rust
static LIST: Copper<2> = Copper::new([
    copper::scroll_x(FIRST_LINE - 2, 7),
    copper::scroll_x(FIRST_LINE + 10, 0),
]);
```

The program changes the first entry in each frame with `LIST.set(0, ...)`, while the VIC is below the row.

```quiz
ask = "value"
question = "$D016 holds $C8, and the fine scrolling should become 3. Which value goes into $D016? The other bits stay."
code = "vic::CONTROL2 is $D016: $C8"
answer = 0xCB
why = "The fine scrolling is bits 0 to 2: $C8 has 0 there. $C8 with 3 in them is $CB."
```

## Your turn

The scroller runs, and the whole screen moves with it: `vic::set_scroll_x` sets it for everything. Make
**only row 20 move**, with the copper list in the program, which doesn't run yet.

```exercise
hints = [
    "LIST.start(); before the loop starts the list.",
    "In the loop: LIST.set(0, copper::scroll_x(FIRST_LINE - 2, fine)); instead of vic::set_scroll_x(fine);",
]
```

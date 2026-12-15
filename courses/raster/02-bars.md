+++
id = "bars"
title = "Raster bars"
sdk = "0.1"
requires = ["split"]
minutes = 20
+++

Waiting for lines in a loop leaves the processor no time for the game. A *raster interrupt* does it
better: the VIC interrupts the processor when it reaches a line, a short routine changes what it must,
and the program goes on where it was.

## The copper list

The SDK's `Copper` is a list of such changes, sorted by line, which the C64 then makes in every frame by
itself. Demos call such a list a copper, after the chip that did this in the Amiga. A *bar* is one colour
for each line, in the border and the background together:

```rust
static RED: [Color; 8] = [Red; 8];
static LIST: Copper<2> = Copper::new([copper::bar(80, &RED), copper::bar(180, &RED)]);
```

`LIST.start()` starts it. Two entries must be 8 lines apart at least, 10 before a bar.

```quiz
ask = "choice"
question = "A bar of 8 colours begins at line 80. What does the processor do in lines 80 to 87?"
choices = [
    "Nothing else: it writes a colour at the beginning of each line, at the right cycle",
    "The game, as usual: the VIC changes the colours by itself",
    "It waits for the next frame",
]
answer = 0
why = "The VIC has only one background colour register: for a new colour in each line the processor must write it in each line, at the right moment. During a bar it does only that."
```

## Your turn

The list has one bar at line 80. Add a **second red bar at line 180**: the list then has two entries.

```exercise
hints = [
    "Copper<1> becomes Copper<2>: the number of entries is part of the list's type.",
    "static LIST: Copper<2> = Copper::new([copper::bar(80, &RED), copper::bar(180, &RED)]);",
]
```

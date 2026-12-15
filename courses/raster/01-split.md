+++
id = "split"
title = "Line by line"
sdk = "0.1"
requires = ["frames"]
minutes = 25
+++

The VIC doesn't draw the picture at once. It draws it as a television did, one line after the other from
the top, 312 lines in each frame on a PAL C64, and each line in 63 of the processor's cycles. Which line it
draws now, the *raster line*, is in its registers, and a program can wait for a line.

## Changing colour in the middle

What the VIC draws depends on its registers at the moment it draws. A program that writes a new
background colour when the VIC is at line 150 changes the picture's lower part only:

```rust
        vic::wait_line(150);
        vic::BACKGROUND0.write(Color::Blue);
```

The screen with its 25 rows of text begins at line 51 and ends at line 250. Below and above, the border
is drawn, and the processor has time for the rest of the frame.

```quiz
ask = "value"
question = "In which raster line does row 10 of the text begin? The rows count from 0, and each is 8 lines high."
code = "The screen's first line: 51"
answer = 131
why = "The screen begins at line 51, and 10 rows of 8 lines come before row 10: 51 + 80 = 131."
```

## Twice in each frame

If the program changes the colour at line 150 and never back, it is blue from there to the next frame
and all through it: the whole screen is blue. For a split it must set the colour of the upper part, too,
in every frame, before the VIC draws it again.

## Your turn

The background turns blue at line 150, but the whole screen is blue. Make the **upper part black**: black
above line 150, blue below it, in every frame.

```exercise
hints = [
    "A line outside the screen is a good moment for the upper part's colour: vic::wait_line(0), or 251.",
    "In the loop: vic::wait_line(0); vic::BACKGROUND0.write(Color::Black); and then the two lines that are there.",
]
```

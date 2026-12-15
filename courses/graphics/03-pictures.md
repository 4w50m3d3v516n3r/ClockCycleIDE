+++
id = "pictures"
title = "A whole picture"
sdk = "0.1"
requires = ["first-program"]
minutes = 15
+++

Text mode shows characters, 8 × 8 dots each. In *bitmap mode* every dot of the screen can be set on its
own: 320 × 200 dots, or 160 × 200 in *multicolour*, where each dot is twice as wide and can have one of
four colours in each 8 × 8 cell. The IDE's image editor makes such pictures, and knows the rules of each
mode: it never lets you draw what the C64 can't show.

## From the image editor to the program

A picture in `assets/title.picture.ron` becomes `assets::title::PICTURE`. One call shows it: it copies the
dots and colours to where the VIC finds them and switches the VIC to the picture's mode.

```rust
    assets::title::PICTURE.show();
```

## What switches the mode

Two bits of the VIC say what it draws: bit 5 of $D011 for bitmap mode, bit 4 of $D016 for multicolour.

```quiz
ask = "choice"
question = "A multicolour picture: how many dots wide is it, as the VIC draws it?"
choices = ["320", "160", "40"]
answer = 1
why = "Each multicolour dot is two dots of the screen wide, so 160 of them fill the 320 dots of a line. In exchange each can have one of 4 colours in its cell instead of 2."
```

## Your turn

The program prints a line where the picture should be. Make it **show the picture**, the sunset in
`assets/title.picture.ron`, and then wait forever.

```exercise
hints = [
    "The picture is assets::title::PICTURE; it needs mod assets; at the top.",
    "assets::title::PICTURE.show(); and then loop {}",
]
```

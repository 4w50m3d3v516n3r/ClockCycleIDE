# A bitmap picture

A sunset in **multicolor**: 160 × 200 dots, each twice as wide as high, four colours in each block of
4 × 8 dots. It was made from a photo in the image editor; open `assets/title.picture.ron` to see it
there, paint on it and run it again.

![What it shows](picture.png)

## Why it works

In **bitmap mode** the VIC doesn't draw characters but 8000 bytes of dots. In multicolor mode two bits
make one dot, so it can have one of four colours:

| Bits | Colour from |
|---|---|
| `00` | the background, the same everywhere |
| `01`, `10` | the screen memory: two colours for each block |
| `11` | the colour RAM: one more for each block |

That makes four colours per block of 4 × 8 dots, out of 16, and a picture of 10,003 bytes: the format
of *Koala Painter*, which the image editor can import and export too.

The rules for each block are why the editor's converter dithers: where a photo has more than four
colours in a block, it mixes the four it may use.

## Memory

| Address | What |
|---|---|
| `$E000`–`$FF3F` | the dots, 8000 bytes, under the KERNAL |
| `$C000`–`$C3E7` | two colours for each block |
| `$D800`–`$DBE7` | the third colour of each block |
| `$D021` | the background, the fourth |

The picture also lies in the program; `show()` copies it to where the VIC sees it.

## The SDK and the IDE

| What | Does |
|---|---|
| `assets::title::PICTURE.show()` | copies the picture, switches the VIC to bitmap mode |
| the image editor | painting with the block rules, photos, Koala export |

## Try this

- Paint something into the sky in the image editor, then build again.
- Change the picture to **hires**: 320 × 200 dots, but two colours per block of 8 × 8.
- Export it as a Koala file and open it in another C64 painting program.

# A bitmap picture

A sunset in **multicolor**: 160 × 200 dots, each twice as wide as high, four colours in each field of
4 × 8 dots. It was made from a photo in the image editor; open `assets/title.picture.ron` to see it
there, paint on it and run it again.

![What it shows](picture.png)

**What you learn here:** what bitmap mode is, why a multicolor picture has four colours in each field
and where they come from, in which order the dots lie in memory, what a Koala Painter file is, and
where the SDK puts a picture so that the VIC sees it.

## Dots instead of characters

On the text screen the VIC draws characters: one byte for each of the 1000 places says which of 256
pictures of 8 × 8 dots to draw there. In **bitmap mode** it draws 8000 bytes of dots instead, one bit
or two for each dot, so every dot of the screen can be different.

The C64 has two bitmap modes, both 8000 bytes:

| Mode | Dots | Colours in each field |
|---|---|---|
| hires | 320 × 200, one bit each | 2 of 16 in each field of 8 × 8 |
| multicolor | 160 × 200, two bits each, twice as wide | the background and 3 of 16 in each field of 4 × 8 |

This picture is multicolor: wider dots, but more colours.

## Four colours in a field

In multicolor mode two bits make one dot, and the two bits say **where** its colour is, not which colour
it is:

![Part of the picture, one field of it large with the bits of each dot, and where each pair of bits takes its colour from](pictures/block.svg)

| Bits | Colour from |
|---|---|
| `00` | the background, `$D021`: the same everywhere |
| `01` | the upper half of the field's byte in the screen memory |
| `10` | the lower half of the same byte |
| `11` | the field's place in the colour RAM, `$D800` on |

That makes four colours per field of 4 × 8 dots, out of 16, and a picture of 10,003 bytes. The next field
can have three other colours: only the background is the same everywhere.

The rules for each field are why the editor's converter dithers: where a photo has more than four colours
in a field, it mixes the four it may use. The image editor marks each field with too many colours
(**Show Clashes**, C) and says how many there are; **Fix Colors** (Ctrl+Shift+F) gives their dots the
nearest colours that fit. The build stops at such a field, with its row.

## The order of the dots

The 8000 bytes don't lie row by row across the screen, but field by field, as the characters of the text
screen do: the 8 bytes of the top left field, top to bottom, then the 8 bytes of the field to its right.

![The first bytes of the picture, numbered, and the address of a row of dots](pictures/order.svg)

The byte of row `r` (0 to 7) of the field in field row `fy` and field `fx` is at
`$E000 + fy × 320 + fx × 8 + r`. You only need this to draw into a picture from the program; the image
editor and the SDK do it for you.

## From the program onto the screen

![The Koala file's parts, and where show() copies each of them](pictures/places.svg)

`PICTURE` is in the program as a **Koala Painter** file, the most common picture format of the C64:

| Bytes | What |
|---|---|
| 2 | the address the file was saved from (`$6000`); the SDK skips it |
| 8000 | the dots |
| 1000 | the screen memory: the colours for `01` and `10` |
| 1000 | the colour RAM: the colour for `11` |
| 1 | the background |

`show()` copies the parts to where the VIC looks for them, and switches it to bitmap mode. What was on the
screen before stays there while it copies, a fifth of a second.

## The program, piece by piece

```rust
mod assets;
```

`src/assets.rs`, which the IDE writes from `assets/` each time it builds. For a picture it makes a
module named like the file, `title`, with the picture in it as `PICTURE`. Don't change it by hand: the
next build writes it again.

```rust
assets::title::PICTURE.show();
loop {}
```

- `PICTURE.show()`: the border in the picture's colour (black), the dots, colours and background where the
  VIC sees them, and the VIC in multicolor bitmap mode.
- `loop {}`: the program has nothing more to do, and a C64 program never ends. The VIC draws the picture
  by itself, 50 times a second.

## The SDK's and the IDE's functions in this example

| Name | What it does here |
|---|---|
| `PICTURE.show()` | puts the picture where the SDK puts pictures (`gfx::PLACE`) and shows it |
| `PICTURE.show_at(place)` | the same in another place of the memory, for a program that needs `$C000` or `$E000` itself |
| `gfx::show_text()` | back to the text screen (not used here) |

`show` and `show_at` are in `src/assets.rs`; they use the SDK's `gfx::Picture`. In the editor, rest the
mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$E000`–`$FF3F` | the dots, 8000 bytes, under the KERNAL |
| `$C000`–`$C3E7` | the screen memory: two colours for each field |
| `$D800`–`$DBE7` | the colour RAM: the third colour of each field |
| `$D021` | the background, the fourth |
| `$D011` bit 5, `$D016` bit 4 | bitmap mode, multicolor mode |

The picture also lies in the program; `show()` copies it to where the VIC sees it.

## Try this

- **Paint something into the sky** in the image editor, then build again.
- **Too many colours**: paint a dot of a fifth colour into a field. What does the editor show, and what
  does the build say?
- **Hires**: change the picture to hires: 320 × 200 dots, but two colours per field of 8 × 8.
- **Another background**: change *Background* in the image editor. Which parts of the picture change,
  and why only those?
- **Koala**: export the picture as a Koala file and open it in another C64 painting program.

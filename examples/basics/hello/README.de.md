# Hallo C64

Das erste Programm: Text in Farben, und die zwei Farben, die alles einrahmen, der **Rahmen** und der
**Hintergrund**.

![Was es zeigt](picture.png)

**Was du hier lernst:** was der Textbildschirm ist (Speicher, 1000 Bytes), wo das Zeichen eines Platzes
und seine Farbe stehen, die 16 Farben und ihre Nummern, Text ausgeben und auf eine Taste warten.

## Der Bildschirm ist Speicher

Der Textbildschirm des C64 hat **40 Spalten und 25 Zeilen**: 1000 Plätze. Jeder Platz zeigt ein
Zeichen, und was er zeigt, ist ein Byte im Speicher:

- **Bildschirmspeicher**, ab `$0400`: ein Byte je Platz, die Nummer des **Zeichens**. Nicht der
  Buchstabe, wie man ihn tippt: 1 ist `a`, 32 ein Leerzeichen, 160 ein volles Quadrat.
- **Farbspeicher**, ab `$D800`: ein Byte je Platz, seine **Farbe**, 0 bis 15.

Die Plätze sind Zeile für Zeile nummeriert: Zeile 0 sind die Plätze 0 bis 39, Zeile 1 die Plätze 40
bis 79 und so weiter. Der Platz in Spalte `c` und Zeile `r` hat also die Nummer **r × 40 + c**, und er
liegt bei `$0400` plus dieser Nummer im Bildschirmspeicher und bei `$D800` plus dieser Nummer im
Farbspeicher.

![Der Bildschirm, wie dieses Programm ihn füllt, und Platz (2, 5): Nummer 202, bei $04CA im Bildschirmspeicher und bei $D8CA im Farbspeicher](pictures/de/places.svg)

`println!` und `print!` erledigen das alles für dich: Sie machen aus Buchstaben Zeichennummern,
schreiben sie dorthin, wo der Cursor steht, und geben ihnen die Textfarbe. Die Quadrate schreibt das
Programm selbst, damit man sieht, wie es geht.

## Die 16 Farben

Ein C64 hat 16 Farben, nummeriert von 0 bis 15. Das SDK benennt sie in `Color`: `Color::Black` ist 0,
`Color::LightGray` 15.

![Die 16 Farben mit ihren Nummern und Namen, und wie aus 15 + 1 wieder 0 wird](pictures/de/colours.svg)

**Rahmen** und **Hintergrund** sind kein Speicher, sondern Register des **VIC-II**, des Grafikchips des
C64: `$D020` und `$D021`. Schreibt man eines, ändert sich das ganze Bild auf einmal. Das Quadrat mit der
Nummer 6 ist auch auf dem Bildschirm: Blau auf blauem Hintergrund, das sieht niemand. Darum sind die
Namen hellblau.

## Das Programm, Stück für Stück

```rust
#![no_std]
#![no_main]
use c64::prelude::*;
c64::main!(start);
```

- `#![no_std]` und `#![no_main]`: Der C64 hat kein Betriebssystem, also gibt es keine Standardbibliothek
  und kein `main` von Rust selbst.
- `use c64::prelude::*`: die üblichen Namen des SDK, hier `vic`, `screen`, `mem`, `color_ram`,
  `keyboard`, `Color`, `print!` und `println!`.
- `c64::main!(start)`: Das Programm beginnt mit der Funktion `start`. Hält es mit einem Fehler an, zeigt
  das SDK die Meldung auf einem roten Bildschirm.

```rust
static NAMES: [&str; 16] = [ ... ];
const SCREEN: u16 = 0x0400;
const SQUARE: u8 = 160;
```

- `NAMES`: die 16 Namen in der Reihenfolge der Farbnummern, also ist `NAMES[n]` der Name der Farbe `n`.
- `SCREEN`: wo der Bildschirmspeicher beginnt. `0x0400` schreibt man in Rust für `$0400`, 1024.
- `SQUARE`: Zeichen 160. Die Zeichen 128 bis 255 sind 0 bis 127 in Revers, mit allen Punkten vertauscht;
  32 ist ein Leerzeichen, also ist 128 + 32 = 160 ein reverses Leerzeichen: ein volles Quadrat.

```rust
vic::BORDER.write(Color::LightBlue);
vic::BACKGROUND0.write(Color::Blue);
screen::set_text_color(Color::White);
screen::clear();
screen::move_to(14, 1);
println!("Hello, C64!");
```

- `vic::BORDER` ist `$D020`, `vic::BACKGROUND0` ist `$D021`. `.write` schreibt eine Farbe hinein.
- `set_text_color` wählt die Farbe dessen, was ab jetzt ausgegeben wird; `clear` füllt den Bildschirm
  mit Leerzeichen in dieser Farbe und setzt den Cursor nach links oben.
- `move_to(14, 1)`: Spalte 14, Zeile 1. „Hello, C64!“ hat 11 Zeichen: 14 + 11 + 15 = 40, fast die Mitte.
- `println!` gibt aus und setzt den Cursor danach an den Anfang der nächsten Zeile.

```rust
for n in 0..16u8 {
    let (column, row) = (2 + n / 8 * 19, 5 + n % 8 * 2);
    let place = screen::cell(column, row);
    mem::ram_write(SCREEN + place, SQUARE);
    mem::ram_write(SCREEN + place + 1, SQUARE);
    color_ram::write(place, Color::from_nibble(n));
    color_ram::write(place + 1, Color::from_nibble(n));
```

- `0..16u8`: `n` geht von 0 bis 15. Das `u8` sagt, was für eine Zahl es ist: ein Byte.
- `n / 8` ist 0 für die Farben 0 bis 7 und 1 für 8 bis 15: Die linke Spalte ist 2, die rechte 2 + 19 = 21.
  `n % 8` ist der Rest, 0 bis 7, mal 2: die Zeilen 5, 7, 9 … 19, mit einer leeren Zeile dazwischen.
- `screen::cell(column, row)` ist die Nummer des Platzes, `row * 40 + column`.
- `mem::ram_write(address, byte)` schreibt ein Byte in den Speicher: das Quadrat, zweimal nebeneinander.
- `color_ram::write(place, colour)` schreibt die Farbe eines Platzes. `Color::from_nibble(n)` macht aus
  der Zahl `n` die Farbe mit dieser Nummer.

```rust
    screen::move_to(column + 3, row);
    if n < 10 {
        print!(" ");
    }
    print!("{n} {}", NAMES[n as usize]);
}
```

- Die Nummer und der Name, einen Platz nach den Quadraten. Zahlen unter 10 bekommen vorher ein
  Leerzeichen, damit die Namen in einer geraden Linie stehen.
- `print!("{n} {}", …)`: `{n}` gibt `n` aus, `{}` den nächsten Wert, den Namen. `n as usize`: Ein Index in
  ein Array muss ein `usize` sein.

```rust
loop {
    keyboard::wait_key();
    let next = vic::BORDER.read() as u8 + 1;
    vic::BORDER.write(Color::from_nibble(next));
}
```

- `loop` wiederholt für immer: Ein C64-Programm endet nicht.
- `keyboard::wait_key()` wartet, bis eine Taste gedrückt wird. Es gibt zurück, welche; das Programm
  braucht es nicht zu wissen.
- `vic::BORDER.read()` gibt die Farbe des Rahmens, `as u8` ihre Nummer. Plus 1 ist die nächste Farbe;
  nach 15 ist das 16, und `from_nibble` behält davon nur die unteren 4 Bits: 0, Schwarz.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `c64::main!` | das Programm beginnt mit `start` |
| `vic::BORDER`, `vic::BACKGROUND0` | die Register der Rahmen- und der Hintergrundfarbe, `$D020` und `$D021`; `.write`, `.read` |
| `screen::clear` | füllt den Bildschirm mit Leerzeichen, der Cursor geht nach links oben |
| `screen::set_text_color` | die Farbe dessen, was ab jetzt ausgegeben wird |
| `screen::move_to` | setzt den Cursor auf eine Spalte (0 bis 39) und eine Zeile (0 bis 24) |
| `print!`, `println!` | geben Text und Zahlen am Cursor aus; `println!` geht danach in die nächste Zeile |
| `screen::cell` | die Nummer eines Platzes: Zeile × 40 + Spalte |
| `mem::ram_write` | schreibt ein Byte in den Speicher |
| `color_ram::write` | schreibt die Farbe eines Platzes |
| `Color::from_nibble` | die Farbe mit einer Nummer; nur die unteren 4 Bits zählen |
| `keyboard::wait_key` | wartet auf eine Taste und gibt sie zurück |

Im Editor zeigt die Maus auf einem Namen die Beschreibung des SDK, F12 springt dorthin.
**Hilfe > SDK-Referenz** hat sie alle.

## Speicher

| Adresse | Was |
|---|---|
| `$0400`–`$07E7` | der Textbildschirm: 1000 Zeichen |
| `$D800`–`$DBE7` | die Farbe jedes Zeichens |
| `$D020`, `$D021` | Rahmen, Hintergrund |

## Probier das

- **Ein schwarzer Hintergrund**: `vic::BACKGROUND0.write(Color::Black)`. Welchen Farbnamen kannst du
  nicht mehr lesen?
- **Namen in ihrer eigenen Farbe**: vor dem `print!` in der Schleife `screen::set_text_color(Color::from_nibble(n))`.
  Welche Namen verschwinden jetzt, und warum?
- **Ein Rahmen, der sich von selbst ändert**: Ersetze `keyboard::wait_key()` durch `vic::wait_frames(50)`,
  das 50 Bilder wartet: eine Sekunde auf einem europäischen C64.
- **Dein Name in der Mitte des Bildschirms**: Zeile 12, und die Spalte so, dass er mittig steht: (40 minus
  die Zahl der Buchstaben) / 2.
- **Der ganze Zeichensatz**: `for i in 0..256u16 { mem::ram_write(SCREEN + i, i as u8); }` schreibt die
  Zahlen 0 bis 255 in die ersten 256 Plätze: die Zeichen des C64, eins nach dem anderen.

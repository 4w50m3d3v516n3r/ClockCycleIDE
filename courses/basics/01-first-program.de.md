+++
id = "first-program"
title = "Dein erstes Programm"
sdk = "0.1"
minutes = 15
+++

Ein C64-Programm in Rust ist eine Funktion, die der C64 aufruft, wenn er startet. Spiele und Demos lassen sie nie enden:
Wenn sie zurückkehrt, ist das Programm vorbei, und BASIC kommt mit seinem `READY.` zurück. Das SDK gibt dir `c64::main!`, um
diese Funktion zu benennen, und Module für jeden Teil der Maschine: `vic` für den Videochip, `screen` für Text, `sid` für Klang.

## Das ganze Programm

Das ist alles. **Als Projekt öffnen**, unten, macht ein Projekt daraus und startet es in VICE.

```rust program
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

fn start() {
    vic::BORDER.write(Color::LightBlue);
    vic::BACKGROUND0.write(Color::Blue);
    screen::clear();
    println!("Hello, C64!");
    loop {}
}
```

- `#![no_std]` und `#![no_main]`: Unter dem Programm liegt kein Betriebssystem, also gibt es keine Standardbibliothek
  und kein übliches `main`.
- `c64::main!(start)` macht `start` zu der Funktion, die zuerst läuft.
- `loop {}` wartet für immer. Ohne die Schleife würde `start` zurückkehren, BASIC käme zurück, und sein `READY.`
  erschiene unter deinem Text.

## Farben

Der VIC kennt 16 Farben, nummeriert von 0 bis 15. Das SDK gibt ihnen Namen: `Color::Black` ist 0, `Color::White` 1,
`Color::Red` 2, und so weiter bis `Color::LightGray`, 15.

| Register | Im SDK | Was es färbt |
|---|---|---|
| $D020 | `vic::BORDER` | den Rahmen um den Bildschirm |
| $D021 | `vic::BACKGROUND0` | das Papier hinter dem Text |

Ein Register ist ein Byte im Chip, das das Programm wie Speicher beschreibt: `vic::BORDER.write(Color::Red)`
schreibt 2 nach $D020, und ab diesem Moment ist der Rahmen rot.

## Welcher Teil?

```quiz
ask = "choice"
question = "Was macht vic::BACKGROUND0.write(Color::Black) schwarz?"
choices = ["Den Rahmen um den Bildschirm", "Das Papier hinter dem Text", "Die Buchstaben"]
answer = 1
why = "BACKGROUND0 ist $D021, die Farbe hinter dem Text. Der Rahmen ist $D020; die Buchstaben haben eigene Farben, im Farb-RAM."
```

## Wohin der Text kommt

`screen::clear()` leert den Bildschirm und setzt den Cursor in seine linke obere Ecke. `println!` schreibt
dorthin, wie in einem Terminal auf dem PC, und geht in die nächste Zeile. `screen::move_to(column, row)` setzt den Cursor
woandershin: Der Bildschirm hat 40 Spalten und 25 Zeilen, beide ab 0 gezählt.

```rust
    screen::move_to(0, 2);
```

## Du bist dran

Ändere das Programm so, dass

1. der Rahmen rot ist,
2. der Hintergrund schwarz ist und
3. `I can code` am Anfang von Zeile 2 steht, der dritten.

Dann wähle **Erstellen > Übung prüfen**. Der Prüfer erstellt dein Programm, führt es in einem C64 aus, den du nicht
siehst, und schaut eine Sekunde nach dem Start deines Programms in seinen Speicher.

```exercise
hints = [
    "Der Rahmen ist vic::BORDER, der Hintergrund vic::BACKGROUND0. Color::Red und Color::Black sind ihre Farben.",
    "screen::move_to(0, 2) vor println! setzt den Text an den Anfang von Zeile 2.",
]
```

+++
id = "screen-memory"
title = "Der Bildschirm ist Speicher"
sdk = "0.1"
requires = ["first-program"]
minutes = 20
+++

Was du auf dem Bildschirm des C64 siehst, sind 1000 Bytes Speicher ab $0400: ein Byte für jede der
40 × 25 Stellen, Zeile für Zeile. Der VIC liest sie 50-mal pro Sekunde und zeichnet das Zeichen, das jedes Byte
nennt. Schreib ein anderes Byte dorthin, und das nächste Bild zeigt ein anderes Zeichen.

## Stellen und ihre Adressen

Die Stelle in Spalte `c` von Zeile `r` ist Byte `r × 40 + c` des Bildschirms. `screen::cell(column, row)` rechnet
das für dich aus, und die Adresse ist der Anfang des Bildschirms plus diese Stelle:

```rust
    let place = screen::cell(0, 5);
    mem::ram_write(SCREEN + place, SQUARE);
```

Die Bytes sind keine Buchstaben, wie ein PC sie kennt, sondern *Bildschirmcodes*: 1 ist A, 2 ist B, 32 ein Leerzeichen und 160 ein
volles Quadrat, also ein Leerzeichen, umgekehrt dargestellt.

## Wo ist es?

```quiz
ask = "value"
question = "Bei welcher Adresse ist die Stelle in Spalte 3 von Zeile 2? Zeilen und Spalten zählen ab 0."
code = "SCREEN = $0400, 40 places in a row"
answer = 0x0453
why = "Zeile 2 beginnt 2 × 40 = 80 Stellen nach dem Anfang des Bildschirms, und Spalte 3 ist 3 Stellen weiter: $0400 + 83 = $0453, also 1107."
```

## Eigene Farben

Jede Stelle hat auch eine Farbe, im *Farb-RAM* ab $D800, in derselben Reihenfolge wie der Bildschirm. Dort gibt es
nur die unteren 4 Bits jedes Bytes: eine Farbe von 0 bis 15. `color_ram::write(place, colour)` schreibt
sie, mit derselben Stelle wie für den Bildschirm:

```rust
    color_ram::write(place, Color::White);
```

## Du bist dran

Das Programm zeichnet ein weißes Quadrat an den Anfang von Zeile 5. Ändere es so, dass **zehn gelbe Quadrate**
in Zeile 5 stehen, in den Spalten 0 bis 9, und sonst nichts in dieser Zeile.

Eine `for`-Schleife über die Spalten macht das: `for column in 0..10 { ... }` führt ihren Rumpf für 0, 1, ... 9 aus.

```exercise
hints = [
    "Setz die drei Zeilen, die das Quadrat zeichnen, in eine Schleife: for column in 0..10 { ... }, mit screen::cell(column, 5).",
    "Color::Yellow ist die Farbe; color_ram::write braucht dieselbe Stelle wie der Bildschirm.",
]
```

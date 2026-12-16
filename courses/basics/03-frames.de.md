+++
id = "frames"
title = "Fünfzigmal pro Sekunde"
sdk = "0.1"
requires = ["screen-memory"]
minutes = 20
+++

Der VIC zeichnet auf einem europäischen C64 (PAL) 50-mal pro Sekunde ein neues Bild, auf einem amerikanischen 60-mal.
Spiele und Demos halten mit diesen Bildern Takt, den *Frames*: Die Hauptschleife eines Spiels macht einen Schritt pro
Frame, so bewegt sich alles auf jedem C64 gleich schnell.

## Auf den nächsten Frame warten

`vic::wait_frames(n)` wartet, bis der VIC `n` neue Bilder begonnen hat. Dieses Programm ändert die Farbe des Rahmens
in jedem Frame. Öffne es als Projekt und schau zu: Der Rahmen flackert durch alle 16 Farben, mehr als dreimal pro
Sekunde.

```rust program
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

fn start() {
    let mut color = 0u8;
    loop {
        vic::wait_frames(1);
        color = (color + 1) % 16;
        vic::BORDER.write(Color::from_nibble(color));
    }
}
```

`Color::from_nibble(n)` gibt die Farbe mit der Nummer `n`, 0 bis 15. `% 16` macht aus 16 wieder 0.

## Finde den Fehler

Diese Schleife soll dem Rahmen jede Sekunde eine andere Farbe geben, aber sie zeigt eine Farbe und nie eine andere.

```quiz
ask = "line"
question = "Welche Zeile hat den Fehler?"
code = """
let mut color = 0u8;
loop {
    vic::wait_frames(50);
    let color = color + 1;
    vic::BORDER.write(Color::from_nibble(color % 16));
}"""
answer = 4
why = "`let color = ...` legt in der Schleife eine neue Variable an, die am Ende der Schleife wieder weg ist: Das äußere color bleibt 0, also ist das neue immer 1. Ohne `let` ändert `color = color + 1;` das äußere."
```

## Du bist dran

Das Programm ändert die Farbe des Rahmens in jedem Frame. Lass sie **einmal pro Sekunde** wechseln, und nur
dann. Der Hintergrund bleibt schwarz.

```exercise
hints = [
    "Eine Sekunde hat 50 Frames.",
    "vic::wait_frames(50) wartet eine Sekunde; sonst muss sich in der Schleife nichts ändern.",
]
```

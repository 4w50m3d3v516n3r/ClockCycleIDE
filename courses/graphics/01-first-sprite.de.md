+++
id = "first-sprite"
title = "Dein erstes Sprite"
sdk = "0.1"
requires = ["first-program"]
minutes = 20
+++

Ein Sprite ist ein kleines Bild, 24 Punkte breit und 21 hoch, das der VIC über alles andere zeichnet, an jedem
Punkt des Bildschirms. Es gibt acht davon, nummeriert von 0 bis 7. Spiele nutzen sie für alles, was sich bewegt:
den Spieler, die Gegner, die Schüsse.

## Vom Sprite-Editor ins Programm

Zeichne Sprites im Sprite-Editor der IDE: Sie werden in einer Datei in `assets/` gespeichert, hier `game.sprites.ron`
mit einem Vogel, einem Ball und einem Knall. Die IDE schreibt daraus `src/assets.rs`, mit einem Namen für jedes, also
schreibt das Programm:

```rust
mod assets;

use assets::game::{BALL, BIRD};
```

`BIRD.load()` legt die Formen des Vogels in den Speicher, und `.figure(Sprite::S1)` lässt Sprite 1 sie zeigen.
`show_at(x, y)` stellt die Figur dorthin und macht sie sichtbar:

```rust
    let mut bird = BIRD.load().figure(Sprite::S1);
    bird.show_at(40, 30);
```

## Zwei Arten zu zählen

Das SDK zählt wie der Bildschirm: 0, 0 ist die linke obere Ecke der 320 × 200 Punkte, in denen Text stehen kann.
Der VIC zählt von weiter außen, wo der Rahmen beginnt: Für ihn beginnt der Bildschirm bei X 24 und Y 50. Also
schreibt `show_at(40, 30)` 64 in das X-Register von Sprite 1, $D002, und 80 in sein Y-Register, $D003.

```quiz
ask = "value"
question = "Eine Figur von Sprite 0 wird mit show_at(10, 0) gezeigt. Was steht im X-Register des VIC für Sprite 0, $D000?"
code = "figure.show_at(10, 0)"
answer = 34
why = "Für den VIC beginnt der Bildschirm bei X 24: 10 + 24 = 34."
```

## Du bist dran

Der Vogel ist Sprite 1. Füg den **Ball als Sprite 0** hinzu, bei **100, 80** auf dem Bildschirm. Der Vogel bleibt, wo er ist.

```exercise
hints = [
    "BALL.load().figure(Sprite::S0) macht die Figur; vergiss BALL in der Zeile use assets::game::{...} nicht.",
    "show_at(100, 80) stellt sie dorthin. Der Prüfer liest die Register des VIC: X 124 und Y 130.",
]
```

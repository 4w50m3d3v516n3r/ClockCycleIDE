+++
id = "bars"
title = "Rasterbalken"
sdk = "0.1"
requires = ["split"]
minutes = 20
+++

In einer Schleife auf Zeilen zu warten lässt dem Prozessor keine Zeit für das Spiel. Ein *Raster-Interrupt* macht es
besser: Der VIC unterbricht den Prozessor, wenn er eine Zeile erreicht, eine kurze Routine ändert, was sie muss,
und das Programm macht weiter, wo es war.

## Die Copper-Liste

Der `Copper` des SDK ist eine Liste solcher Änderungen, nach Zeilen sortiert, die der C64 dann in jedem Frame von
selbst macht. Demos nennen so eine Liste Copper, nach dem Chip, der das im Amiga tat. Ein *Balken* ist eine Farbe
für jede Zeile, im Rahmen und im Hintergrund zugleich:

```rust
static RED: [Color; 8] = [Red; 8];
static LIST: Copper<2> = Copper::new([copper::bar(80, &RED), copper::bar(180, &RED)]);
```

`LIST.start()` startet sie. Zwei Einträge müssen mindestens 8 Zeilen auseinander sein, 10 vor einem Balken.

```quiz
ask = "choice"
question = "Ein Balken aus 8 Farben beginnt bei Zeile 80. Was tut der Prozessor in den Zeilen 80 bis 87?"
choices = [
    "Nichts anderes: Er schreibt am Anfang jeder Zeile eine Farbe, im richtigen Takt",
    "Das Spiel, wie sonst: Der VIC wechselt die Farben von selbst",
    "Er wartet auf den nächsten Frame",
]
answer = 0
why = "Der VIC hat nur ein Register für die Hintergrundfarbe: Für eine neue Farbe in jeder Zeile muss der Prozessor sie in jeder Zeile schreiben, im richtigen Moment. Während eines Balkens tut er nur das."
```

## Du bist dran

Die Liste hat einen Balken bei Zeile 80. Füg einen **zweiten roten Balken bei Zeile 180** hinzu: Die Liste hat dann zwei Einträge.

```exercise
hints = [
    "Copper<1> wird zu Copper<2>: Die Zahl der Einträge ist Teil des Typs der Liste.",
    "static LIST: Copper<2> = Copper::new([copper::bar(80, &RED), copper::bar(180, &RED)]);",
]
```

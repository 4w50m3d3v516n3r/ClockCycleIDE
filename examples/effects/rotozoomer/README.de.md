# Rotozoomer

Ein gekacheltes Muster dreht sich, kommt näher und entfernt sich wieder, über 18 Zeilen des Bildschirms, 25 Bilder in der Sekunde.

![Was es zeigt](picture.png)

## Wie es funktioniert

Das Muster ist eine Kachel aus 16 × 16 Texeln. Für jede Zelle des Bildschirms geht der Rotozoomer schräg durch die
Kachel: ein Schritt `(du, dv)` von Zelle zu Zelle entlang einer Zeile, ein Schritt im rechten Winkel von Zeile zu Zeile. Die Größe des
Schritts ist der Zoom: Kleine Schritte zeigen die Kachel groß, große Schritte zeigen sie klein, wiederholt.

`fx::Rotozoomer` schreibt am Anfang eine Routine für seinen Bereich, mit der Adresse jeder Zelle darin: 33 Zyklen pro Zelle.
Am Anfang jedes Bilds rechnet es die Schritte für Winkel und Zoom in Assembler aus, mit einer Tabelle von
Quadraten statt Multiplikation. Ein Texel ist ein Zeichen: 4 Zeichen, jedes ganz in einer Farbe des Multicolor-Modus.

## Zeiten

Ein Bild aus 40 × 18 Zellen braucht etwa 30.000 Zyklen, mehr als ein Bild hat. Deshalb gibt es zwei Bildschirme, und das
Programm zeichnet in den, den der VIC nicht zeigt:

```text
          ░░░ Hauptprogramm: das nächste Bild in den verborgenen Bildschirm (etwa anderthalb Bilder)
Zeile 251 ─── unter dem Bildschirm: ihn zeigen ($D018), der andere wird verborgen
```

## Der Code

```rust
        let mut r = fx::Rotozoomer::new(SCREENS[k] + 40 * ROW, 40, ROWS, mem::Region { start: AREAS[k], len: 0x1000 });
        r.texture().copy_from_slice(&TILE);

        rotos[hidden].draw(angle, step, angle, 0x80);
        vic::wait_line(251);
        vic::MEMORY.write(MemoryPointers::new(SCREENS[hidden] - 0x8000, CHARSET - 0x8000));
```

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| die Zellen | einer Routine, die das SDK am Anfang schreibt, eine für jeden Bildschirm | keine Schleife: 33 Zyklen pro Zelle |
| die Schritte für Winkel und Zoom | dem Assembler des SDK | 2.700 Zyklen in Rust, viel weniger mit Quadraten |
| die Kachel, der Winkel, das Tauschen der Bildschirme | Rust | einmal pro Bild |

Nach dem Beispiel `rotozoomer` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/rotozoomer.md`.

## Probier das

- Deine eigene Kachel: 256 Werte von 0 bis 3 in `TILE`, ein Buchstabe oder ein Gesicht.
- Weniger Zeilen (`ROWS`): Mit 12 Zeilen läuft es mit 50 Bildern in der Sekunde.
- Das dritte Argument von `draw` schiebt die Kachel unter dem Bildschirm: ein Boden, über den du fliegst.

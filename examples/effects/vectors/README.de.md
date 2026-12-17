# Vektorwürfel

Ein Würfel aus Linien taumelt in Perspektive, seine verdeckten Kanten weggelassen, damit er massiv aussieht, 25 Bilder in der Sekunde.

![Was es zeigt](picture.png)

## Wie es funktioniert

**Die Leinwand.** Ein Zeichensatz, dessen Codes die Spalten hinablaufen: 14 × 14 Zeichen, 112 × 112 Punkte. Das Byte eines Punkts
ist dann `column × 112 + y`, also geht eine Linie mit einem einzigen Befehl von Punkt zu Punkt. `fx::Lines` zeichnet nach
dem Verfahren von Bresenham, ausgerollt: etwa 23 Zyklen pro Punkt, 10,5 auf einer flachen Linie, die die Punkte eines Bytes sammelt.

**3D ohne Multiplizieren.** Der 6502 kann nicht multiplizieren. `fx::Matrix::turn` macht die Drehung für zwei Winkel aus Tabellen,
und `fx::Projection` dreht die 8 Ecken und setzt sie in Perspektive auf die Leinwand, mit einer Tabelle von Quadraten:
`a × b = g(a + b) − g(a − b)`. Eine Ecke weiter weg wird zur Mitte gezogen.

**Verdeckte Linien.** `fx::facing` erkennt an den Ecken auf der Leinwand, welche Flächen zum Auge schauen: Eine Fläche, die es ansieht,
dreht sich im Uhrzeigersinn. Nur ihre Kanten werden gezeichnet, aus einer Tabelle, die beim Kompilieren entsteht: 3 bis 5 Linien weniger.

## Zeiten

Zwei Leinwände in zwei Zeichensätzen, mit denselben Codes auf dem Bildschirm: Nur `$D018` ändert sich.

```text
          ░░░ Hauptprogramm: drehen, projizieren, die verborgene Leinwand löschen, ihre Kanten zeichnen
Zeile 251 ─── unter dem Bildschirm: sie zeigen ($D018), die andere wird verborgen
```

## Der Code

```rust
static VIEW: fx::Projection = fx::Projection::new(200, [56, 56]);

        let turn = fx::Matrix::turn(a, b, 0);
        VIEW.project(&turn, &CUBE, &mut points);
        canvases[hidden].clear();
        canvases[hidden].edges(&points, shown(&points));
        vic::wait_line(251);
        vic::MEMORY.write(MemoryPointers::new(SCREEN - 0x8000, SETS[hidden] - 0x8000));
```

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| Linien und Löschen | dem Assembler des SDK (`c64-fx`, `asm/lines.s`) | ein paar Dutzend Zyklen pro Punkt |
| Drehen und Projizieren | dem Assembler des SDK, mit Tabellen von Quadraten | der 6502 kann nicht multiplizieren |
| welche Kanten sichtbar sind | Rust, aus einer Tabelle, die beim Kompilieren entsteht | ein Nachschlagen pro Bild |
| die Winkel, das Tauschen der Leinwände | Rust | einmal pro Bild |

Nach dem Beispiel `vectors` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/lines.md`.

## Probier das

- Ein anderer Körper: Eine Pyramide hat 5 Ecken, 8 Kanten und 5 Flächen. Ändere `CUBE`, `EDGES`, `FACES` und `SIDES`.
- Alle 12 Kanten statt `shown(&points)`: ein Drahtgitter, und langsamer.
- Das Auge näher, `fx::Projection::new(120, [56, 56])`: stärkere Perspektive. Halte die Ecken auf der Leinwand.

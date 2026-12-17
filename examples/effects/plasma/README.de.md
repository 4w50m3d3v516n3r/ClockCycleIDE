# Plasma

Feuer fließt über den ganzen Bildschirm, 50 Bilder in der Sekunde: Hügel und Täler aus drei Wellen, in Tönen von Schwarz
über Rot und Orange bis Gelb.

![Was es zeigt](picture.png)

## Wie es funktioniert

Jede Zelle bekommt einen Wert, `xs[column + shifts[row]] + ys[row] + cycle`, und der Wert ist das Zeichen der Zelle. Der
Zeichensatz hat 256 Töne, am Anfang aus den Farben des Multicolor-Modus gemacht (Schwarz, Rot, Orange, Gelb)
und einem Raster von 4 × 4: Ein Ton zwischen zwei Farben zeigt ein paar Punkte der nächsten.

Eine Schleife über 1.000 Zellen würde von jeder 7 Zyklen für ihre Zähler ausgeben. `fx::Plasma` schreibt stattdessen eine Routine ohne Schleifen,
ein Stück für jede Zelle mit ihren Adressen darin: 11 Zyklen pro Zelle, 11.500 Zyklen für den Bildschirm. Die
Routine und ihre Tabellen liegen unter dem BASIC-ROM, das das Programm ausschaltet.

## Zeiten

```text
Zeile 251 ─── unter dem Bildschirm: alle 1.000 Zellen schreiben, etwa 12.000 Zyklen
          ░░░ dann die Wellen des nächsten Bilds mit fx::sample, etwa 3.000 Zyklen
Zeile  51 ▓▓▓ der VIC zeigt den Bildschirm: Jede Zeile wurde geschrieben, nachdem er sie zuletzt gezeigt hat
```

Unter dem Bildschirm gestartet, schreibt die Routine jede Zeile, nachdem der VIC sie in diesem Bild gezeigt hat und bevor er
sie im nächsten zeigt: Kein Bild zeigt die Hälfte von zweien.

## Der Code

```rust
    let mut plasma = fx::Plasma::new(SCREEN, 40, 25, None, AREA);

        vic::wait_line(251);
        plasma.draw(d);
        fx::sample(&WAVE, a, 5, &mut plasma.xs()[..56]);
        fx::sample(&WAVE, b, 7, plasma.ys());
        fx::sample(&BEND, c, 9, plasma.shifts());
```

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| die 1.000 Zellen | einer Routine, die das SDK am Anfang schreibt | keine Schleife: 11 Zyklen pro Zelle |
| die Wellen | dem Assembler des SDK (`fx::sample`) | 25 Zyklen pro Wert |
| der Zeichensatz der Töne | Rust, einmal | vor dem ersten Bild |

Die ganze Schleife braucht höchstens 15.200 Zyklen der 19.656 eines PAL-Bilds: 50 Bilder in der Sekunde, und 60 auf NTSC.

Nach dem Beispiel `plasma` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/plasma.md`.

## Probier das

- Andere Farben: `BACKGROUND1`, `BACKGROUND2` und das Farb-RAM sind die drei Farben neben Schwarz.
- `fx::sample_add` legt eine zweite Welle auf die Zeilen: reicher, und etwa 1.000 Zyklen mehr.
- Eine Palette (das vierte Argument von `Plasma::new`), um die Zellen über das Farb-RAM zu färben statt über Zeichen.

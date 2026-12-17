# Tech-Tech

Ein großes Logo weht wie eine Fahne im Wind: Jede seiner 64 Zeilen gleitet für sich zur Seite, 50-mal in der
Sekunde, und kein Byte des Bildschirms bewegt sich.

![Was es zeigt](picture.png)

## Wie es funktioniert

Der VIC liest die Zeichen einer Textzeile einmal, in ihrer ersten Rasterzeile, aber die **Punkte** jedes Zeichens in jeder Zeile, aus
dem Zeichensatz, den `$D018` in diesem Moment nennt. `fx::TechTech` schreibt das Logo in 7 Zeichensätze, jeden
8 Punkte weiter rechts. Wähl den Satz für eine Zeile, und die Zeile rückt um 8 Punkte; nimm das feine Scrollen (`$D016`) dazu, und
sie rückt um einzelne Punkte: 0 bis 55 Punkte, jede Zeile für sich.

Das Logo ist „C64“ in den eigenen Buchstaben des C64, jeder ihrer Punkte ein Zeichen: ein Ball. Die Sätze und der Bildschirm füllen die
letzte Bank des VIC, `$C000` bis `$FFFF`, deshalb beginnt der Stack des Programms darunter, und das KERNAL ist ausgeschaltet.

## Zeiten

```text
Zeile 102 ─── der Interrupt, 13 Zeilen früher: Wo sind die Bad Lines?
Zeile 115 ▓▓▓ das Band, 64 Zeilen: in jeder Zeile $D016 in Zyklus 2 und $D018 in Zyklus 10, 22 Zyklen pro Zeile
Zeile 179 ─── wieder der alte Satz und das alte Scrollen
          ░░░ Hauptprogramm: die 64 Stellen des nächsten Bilds
```

Beide Schreibzugriffe müssen kommen, bevor der VIC die ersten Punkte der Zeile liest, in Zyklus 15. In einer Bad Line ist das gerade noch rechtzeitig:
Ab Zyklus 11 hat der VIC den Prozessor.

## Der Code

```rust
static LIST: Copper<1> = Copper::new([fx::tech_tech(51 + 8 * ROW as u16, LINES)]);

    let mut tech = fx::TechTech::new(&SETS, SCREEN);
    tech.show(&FONT, &logo, 24, ROW, 5);

        fx::sample(&WAVE, angle, 2, &mut places);
        tech.set(&places);
```

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| Satz und Scrollen in jeder Zeile | dem Assembler des SDK (`c64-fx`, `asm/techtech.s`) | zwei Schreibzugriffe vor Zyklus 15 jeder Zeile |
| die 64 Stellen in die Tabelle der Routine | dem Assembler des SDK | 33 Zyklen pro Zeile statt 100 in Rust |
| die Welle | Rust und `fx::sample` | einmal pro Bild |

Nach dem Beispiel `tech_tech` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/techtech.md`.

## Probier das

- `angle, 4` statt `angle, 2`: eine ganze Welle über dem Logo statt einer halben.
- Weniger Sätze: 4 Sätze reichen 32 Punkte weit. Mach die Welle auch kleiner: `fx::sine(16, 15)`.
- Sprites über dem Logo: Jedes nimmt 2 Zyklen der Zeilen, in denen es ist. Die Routine misst und wartet weniger.

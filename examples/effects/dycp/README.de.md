# DYCP: different Y character position

Ein Lauftext reitet auf einer Welle: jeder Buchstabe auf seiner eigenen Höhe, die Welle rollt durch sie, der Text
gleitet weiter, 50-mal in der Sekunde. Kein Register ändert sich in einem genauen Zyklus: Der VIC zeigt einen Zeichensatz, den
das Programm in jedem Bild neu zeichnet.

![Was es zeigt](picture.png)

## Wie es funktioniert

Ein Buchstabe sind 8 Bytes, eines für jede Zeile. Um 3 Zeilen tiefer zu stehen, müsste er über zwei
Zeichen verteilt gezeichnet werden. DYCP macht das einfach mit einem Band von 6 Zeilen, in dem jede Stelle ein eigenes Zeichen hat:
Spalte `c` zeigt die Zeichen `6c` bis `6c + 5`, eines unter dem anderen. Im Zeichensatz folgen sie aufeinander,
also ist eine Spalte ein Streifen von 48 Bytes, und ein Buchstabe, der zu Byte `y` seines Streifens kopiert wird, steht `y` Zeilen
tiefer, irgendwo von 0 bis 40.

Für jede Spalte löscht `fx::Dycp::draw` nur die Bytes der alten Stelle, die die neue nicht bedeckt, und
kopiert die 8 Bytes des Buchstabens: 13 Zyklen pro Byte. Das feine Scrollen (`$D016`) verschiebt das Band um Punkte; alle 8
Punkte rückt der Text um einen Buchstaben weiter. Der Rest des Bildschirms zeigt Zeichen 255, das das Band nie nutzt.

## Zeiten

```text
Zeile   0 ─── die nächsten Buchstaben und Höhen (fx::sample)
Zeile 115 ▓▓▓ das Band, Zeilen 8 bis 13: der VIC liest den Zeichensatz
Zeile 163 ─── das Band ist vorbei: alle 40 Spalten zeichnen, 9.500 bis 11.500 Zyklen
Zeile  54 ─── (des nächsten Bilds) fertig, lange bevor das Band wiederkommt
```

Das Programm darf den Zeichensatz nicht ändern, während der Strahl das Band zeigt: Ein halber Buchstabe wäre alt,
halb neu. Also bereitet es das nächste Bild vor, während das Band gezeigt wird, und zeichnet danach.

## Der Code

```rust
let mut dycp = fx::Dycp::new(SET, 6, 0x8000);
dycp.show(SCREEN, 8);

        fx::sample(&WAVE, phase.wrapping_sub(fine), 8, &mut heights);
        vic::wait_line(163);
        dycp.draw(text, &heights);
        vic::set_scroll_x(7 - fine);
```

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| die Buchstaben löschen und kopieren | dem Assembler des SDK (`c64-fx`, `asm/dycp.s`) | 40 Spalten in weniger als einem Bild |
| die Höhen aus der Welle | dem Assembler des SDK (`fx::sample`) | 1.100 Zyklen statt 3.000 in Rust |
| der Text, die Phase der Welle, das Scrollen | Rust | einmal pro Bild |

Eine sanfte Welle ist eine schnelle Welle: Wenn der Text um eine Spalte weiterrückt, springt jede Höhe um den Schritt einer Spalte auf der
Welle, und ein großer Sprung heißt mehr zu löschen. 8 Schritte pro Spalte und 3 pro Bild halten das Zeichnen unter 11.500 Zyklen.

Der 60-Hz-Takt des KERNAL ist ausgeschaltet (`irq::set_kernal_tick(false)`): Er würde dem Zeichnen Zeit nehmen.

Nach dem Beispiel `dycp` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/dycp.md`.

## Probier das

- `fx::sine(20, 20)` ist die Welle: Probier `fx::sine(10, 10)` für eine flachere, und weniger Zeilen in `Dycp::new`.
- 16 Schritte pro Spalte statt 8: eine kürzere Welle, und schau, ob das Zeichnen noch rechtzeitig endet.
- Farben, die mit den Buchstaben wandern, statt stillzustehen.

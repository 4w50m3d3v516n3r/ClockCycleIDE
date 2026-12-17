# Eine Demo

Drei Teile und ein Stück: Farbbalken im Rahmen, ein Lauftext auf einer Welle, und das Ende. Die Teile wechseln nach der
Uhr der Musik, und jeder blendet nach Schwarz ab, bevor der nächste beginnt. Was eine Demo fertig wirken lässt, sind die Übergänge.

![Was es zeigt](picture.png)

## Wie es funktioniert

`c64::demo` führt eine Liste von Teilen aus. Ein Teil hat bis zu fünf Schritte, nach dem „effect linking framework“ von Spindle, einem
bekannten Rahmenwerk der Demoszene:

| Schritt | Wann | Was er darf |
|---|---|---|
| `prepare` | während der Teil davor noch zu sehen ist | Tabellen bauen, Speicher füllen, den der Teil auf dem Bildschirm nicht nutzt; keine Register des VIC |
| `start` | beim Wechsel, mit gesperrten Interrupts | Register des VIC, Farben, die Rastertabelle: alles, was der Teil davor hinterlassen haben kann |
| `run` | immer wieder, solange der Teil zu sehen ist | im Hauptprogramm zeichnen (hier: die Welle) |
| `fade` | nach dem Ende des Teils, bis es true zurückgibt | dunklere Farben, Schritt für Schritt (`demo::darker`) |

Jeder Teil ist zu sehen `Until` etwas: `Until::Music(200)` ist der Moment 200 des Stücks, 4 Sekunden nach Beginn. Die Musik hat ihre
eigene Uhr (`sound::music_time`), die weiterzählt, während ein Teil sich vorbereitet oder zeichnet, also kommt nichts zu spät.

Die Schrift und der Zeichensatz der Welle werden vorbereitet, während die Balken bei ausgeschaltetem Bildschirm zu sehen sind: Wenn die Welle beginnt,
schaltet sie nur noch den VIC um.

## Zeiten

```text
Moment    0 ─── das Stück beginnt; Teil 1: 16 Balken von 12 Zeilen im Rahmen, der Bildschirm aus
             ░░░ Teil 2 bereitet sich vor: die Schrift, das Band, die Farben
Moment  200 ─── die Balken blenden ab, 4 Schritte zu 8 Bildern; Teil 2 beginnt: die Welle
Moment 1000 ─── die Welle blendet ab, während sie weiterläuft; Teil 3 beginnt: das Ende, für immer
```

## Der Code

```rust
    demo::run(
        &mut [
            demo::Step::new(&mut Bars, Until::Music(200)),
            demo::Step::new(&mut wave, Until::Music(1000)),
            demo::Step::new(&mut End, Until::Done),
        ],
        None,
    );
```

## Speicher

Speicher ist das, was einer Demo zuerst ausgeht. Das Stück liegt bei `$A000` bis `$BFFF`; das Programm muss darunter enden, deshalb
wird es mit `small = true` erstellt. Bildschirm, Schrift und Zeichensatz der Welle sind in der letzten Bank des VIC, `$C000` bis
`$CFFF`, und der Stack des Programms beginnt darunter: `c64::main!(start, stack_top = 0xC000)`.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| die Reihenfolge der Teile, die Übergänge | Rust (`c64::demo`) | ein paar Entscheidungen pro Bild |
| die Balken | Rust, in Raster-Interrupts | eine Farbe alle 12 Zeilen braucht keinen genauen Zyklus |
| die Welle | dem Assembler des SDK (`fx::Dycp`, `fx::sample`) | siehe das Beispiel DYCP |
| die Musik und ihre Uhr | dem Player in 6502-Assembler | 50-mal in der Sekunde, was die Teile auch tun |

Nach dem Beispiel `little_demo` des SDK, ohne sein Laden von der Diskette. Mehr im SDK: `docs/effects/demo.md`.

## Probier das

- `Until::Space` für die Welle: Sie ist zu sehen, bis jemand die Leertaste drückt.
- Ein vierter Teil: das Plasma oder der Würfel der anderen Beispiele, als `Part` mit `run`.
- Ein anderes Stück: Öffne `assets/music.song.ron` im Tracker und leg die Momente auf seine Schläge.

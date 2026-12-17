# Sinus-Scroller

Eine Textzeile läuft eine Welle entlang, und die Buchstaben biegen sich mit ihr: Jede der 320 Punktspalten reitet auf ihrer
eigenen Höhe. Weicher als [DYCP](../dycp/README.de.md), wo ein Buchstabe sich als Ganzes bewegt.

![Was es zeigt](picture.png)

## Wie es funktioniert

Das Band ist dasselbe wie bei DYCP: 6 Zeilen, in denen jede Stelle ein eigenes Zeichen hat, also ist eine Spalte des
Bildschirms ein Streifen von 48 Bytes. Aber jetzt geht jede der 8 Punktspalten eines Buchstabens auf ihre eigene Höhe.

Am Anfang schreibt `fx::SineScroller` ein kleines Programm für jeden Buchstaben der Nachricht: für jeden Punkt, den der
Buchstabe hat, ein Speichern an die richtige Stelle des Streifens, etwa 420 Zyklen pro Buchstabe, was die Welle auch tut. Die Programme
wohnen in den 8 KB RAM unter dem KERNAL, das das Programm ausschaltet (`mem::prepare!(mem::Config::Io)`).

## Zeiten

Ein Bild zu zeichnen braucht 16.000 bis 27.000 Zyklen; ein PAL-Bild hat 19.656. Deshalb hat der Scroller **zwei Zeichensätze**:
Er zeichnet in den einen, während der VIC den anderen zeigt.

```text
          ░░░ Hauptprogramm: das nächste Bild in den verborgenen Satz zeichnen (den größten Teil von zwei Bildern)
Zeile 252 ─── Raster-Interrupt: Wenn ein neues Bild fertig ist und zwei Bilder vergangen sind,
              seinen Satz ($D018) und sein feines Scrollen ($D016) zeigen
```

25 Bilder in der Sekunde, gleichmäßig, auf PAL und NTSC: Der Interrupt wartet auch dann auf das zweite Bild, wenn das Zeichnen
schneller war.

## Der Code

```rust
let mut scroller = fx::SineScroller::new(SETS, 6, 0x8000, &WAVE, MESSAGE, area);

        scroller.draw(text, along.wrapping_add(scroll));
        NEXT.set(VideoLayout::text(SCREEN, scroller.flip()).pointers());
        READY.set(1);
        while READY.get() != 0 {}
```

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| ein Programm für jeden Buchstaben | vom SDK am Anfang geschrieben, ins RAM | nur die Punkte, die ein Buchstabe hat, keine Masken |
| ein Bild zeichnen | diesen Programmen | 16.000 bis 27.000 Zyklen: ein Bild in zweien |
| die Sätze tauschen | Rust, in einem Raster-Interrupt | unter dem Bildschirm, damit der VIC nie ein halbes Bild zeigt |
| der Text und die Welle | Rust | einmal pro Bild |

Nach dem Beispiel `sine_scroller` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/sine.md`.

## Probier das

- Eine Welle statt zwei: `WAVE` als `fx::sine(20, 20)` selbst.
- 4 Punkte pro Bild statt 2: schnellere Buchstaben, dieselbe Arbeit.
- Den Takt des KERNAL wieder an (`irq::set_kernal_tick(true)`), und schau, ob 25 Bilder in der Sekunde noch halten.

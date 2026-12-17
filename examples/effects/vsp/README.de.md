# VSP: variable screen position

Der ganze Bildschirm gleitet nach links, weich und ohne Ende, und kein Byte davon wird kopiert: Dem VIC wird gesagt,
den Bildschirm weiter hinten in seinem Speicher zu beginnen.

![Was es zeigt](picture.png)

## Wie es funktioniert

Der VIC beginnt eine Textzeile in einer *Bad Line*, einer Rasterzeile, deren unterste drei Bits dem senkrechten Scrollen
gleichen (`$D011`): Dort liest er die 40 Zeichen der Zeile. `fx::vsp` macht die Rasterzeile direkt über der ersten Textzeile zu einer Bad Line,
**in ihrer Mitte**, im richtigen von 40 Zyklen. Der VIC beginnt spät zu lesen, bekommt weniger als 40 Zeichen, bevor
die Rasterzeile endet, und die nächste Textzeile beginnt dort, wo er aufgehört hat: Der ganze Bildschirm beginnt 0 bis 39 Zeichen weiter hinten.
Das ist „DMA Delay“. Das feine Scrollen (`$D016`) verschiebt ihn dazwischen um einzelne Punkte.

Jede Textzeile fließt in die darüber: Wo eine Zeile endet, zeigt sich der Anfang der nächsten. Deshalb haben hier alle 25 Zeilen
dieselben 40 Zeichen und Farben, und der Schritt von 39 zurück auf 0 sieht aus wie ein weiterer Schritt.
[AGSP](../agsp/README.de.md) nimmt Line Crunch dazu und scrollt eine eigene Welt.

**Auf manchen C64 verändert VSP den Speicher**: In jeder Seite können die Bytes bei `$xx07`, `$xx0F`, ... `$xxFF` Bits voneinander
annehmen. Hier würde nur der Bildschirm leiden. Nutze es in einer Demo, nicht in einem Programm, dessen Daten überleben müssen.

## Zeiten

```text
Zeile  40 ─── der Interrupt: die Routine wartet mit dem Timer auf ihren Zyklus
Zeile  50 ─── die VSP-Zeile: $D011 in Zyklus 53 − chars geschrieben, die Zeile zeigt Schwarz
Zeile  51 ▓▓▓ die Textzeilen, chars Zeichen weiter hinten beginnend
Zeile 251 ─── Hauptprogramm: chars und das feine Scrollen für das nächste Bild
```

## Der Code

```rust
static LIST: Copper<1> = Copper::new([fx::vsp(0)]);

        vic::wait_line(251);
        LIST.set(0, fx::vsp(chars));
        vic::set_scroll_x(fine);
```

Den Bildschirm und seine Farben für jeden Schritt zu kopieren würde etwa 20.000 Zyklen brauchen, mehr als ein Bild: Hier sind es
zwei Schreibzugriffe.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| das Schreiben in der Mitte der Zeile | dem Assembler des SDK (`c64-fx`, `asm/vsp.s`) | der richtige von 40 Zyklen |
| wo der Bildschirm beginnt, das feine Scrollen | Rust | einmal pro Bild, unter dem Bildschirm |

Nach dem Bildtest `fx_vsp` des SDK. Mehr im SDK: `docs/effects/vsp.md`.

## Probier das

- Zeilen, die sich unterscheiden: Schreib einen anderen Text in Zeile 5 und sieh, wie sein Anfang am Ende von Zeile 4 erscheint.
- Zwei Punkte pro Bild statt einem.
- In VICE emuliert `-VICIIvspbug` einen C64, auf dem VSP den Speicher verändert.

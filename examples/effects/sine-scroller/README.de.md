# Sinus-Scroller

Eine Textzeile läuft eine Welle entlang, und die Buchstaben biegen sich mit ihr: Jede der 320 Punktspalten reitet auf ihrer
eigenen Höhe. Weicher als [DYCP](../dycp/README.de.md), wo ein Buchstabe sich als Ganzes bewegt.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie sich ein Buchstabe biegen kann, Punktspalte für Punktspalte; warum das SDK für jeden
Buchstaben ein kleines Programm schreibt, statt Bytes zu kopieren; wie zwei Zeichensätze ein Zeichnen erlauben, das
länger dauert als ein Bild; und wie ein Raster-Interrupt und das Hauptprogramm ein Bild übergeben.

## Wie es funktioniert

Das Band ist dasselbe wie bei DYCP: 6 Zeilen, in denen jede Stelle ein eigenes Zeichen hat, also ist eine Spalte des
Bildschirms ein Streifen von 48 Bytes. Aber jetzt geht jede der 8 Punktspalten eines Buchstabens auf ihre eigene Höhe.

![Dieselben vier Buchstaben auf derselben Welle, wie ein DYCP sie zeichnet und wie der Sinus-Scroller, und der Code für ein T](pictures/de/bend.svg)

Am Anfang schreibt `fx::SineScroller` ein kleines Programm für jeden verschiedenen Buchstaben der Nachricht: für jeden
Punkt, den der Buchstabe hat, ein Speichern an die richtige Stelle des Streifens, etwa 420 Zyklen pro Buchstabe, was die
Welle auch tut. Die Programme wohnen in den 8 KB RAM unter dem KERNAL, das das Programm ausschaltet
(`mem::prepare!(mem::Config::Io)`). Ein Programm braucht etwa 200 Bytes, die Tabellen 1.288: Etwa 34 verschiedene
Buchstaben passen hinein. Nur Großbuchstaben lassen Platz für eine lange Nachricht; Kleinbuchstaben, Ziffern und Zeichen
brauchen jedes einen eigenen Platz.

> [!NOTE]
> Mit zu vielen Buchstaben hält das Programm an. Das SDK nach seiner v0.1.1 sagt, warum: "fx::SineScroller: the work
> area is too small for the letters (about 200 bytes each)". Seine v0.1.1 hält stattdessen mit "attempt to subtract
> with overflow" in `sine_scroll.rs` an.

## Zeiten

Ein Bild zu zeichnen braucht 16.000 bis 27.000 Zyklen; ein PAL-Bild hat 19.656. Deshalb hat der Scroller **zwei
Zeichensätze**: Er zeichnet in den einen, während der VIC den anderen zeigt.

```text
          ░░░ Hauptprogramm: das nächste Bild in den verborgenen Satz zeichnen (den größten Teil von zwei Bildern)
Zeile 252 ─── Raster-Interrupt: Wenn ein neues Bild fertig ist und zwei Bilder vergangen sind,
              seinen Satz ($D018) und sein feines Scrollen ($D016) zeigen
```

25 Bilder in der Sekunde, gleichmäßig, auf PAL und NTSC: Der Interrupt wartet auch dann auf das zweite Bild, wenn das
Zeichnen schneller war.

![Sechs Bilder: der Satz, den der VIC zeigt, das Programm, das in den anderen zeichnet, das Tauschen bei Zeile 252, und der Arbeitsbereich unter dem KERNAL](pictures/de/sets.svg)

## Das Programm, Stück für Stück

```rust
c64::main!(start);
// The KERNAL off: 8 KB of RAM under it for the letters' code.
mem::prepare!(mem::Config::Io);
```

`Config::Io`: Die Chips bleiben bei `$D000`, die ROMs von BASIC und KERNAL gehen. Das RAM unter dem KERNAL, `$E000`
bis `$FFFF`, ist dann frei für das Programm.

```rust
static WAVE: [u8; 256] = {
    let sine = fx::sine(20, 20);
    let mut w = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        w[i] = sine[2 * i % 256];
        i += 1;
    }
    w
};
```

Jeder zweite Schritt eines Sinus, zweimal herum: zwei Wellen über die 256 Punkte der Tabelle, Höhen 0 bis 40.

```rust
static NEXT: mem::ZeroPage<MemoryPointers> = mem::ZeroPage::new(MemoryPointers::new(0x0800, 0x2000));
static SCROLL: mem::ZeroPage<u8> = mem::ZeroPage::new(0);
static READY: mem::ZeroPage<u8> = mem::ZeroPage::new(0);
static SINCE: mem::ZeroPage<u8> = mem::ZeroPage::new(0);
```

Was sich Hauptprogramm und Interrupt teilen, in der Zeropage: der nächste Wert für `$D018`, das nächste feine Scrollen,
ob sie bereit sind, und die Bilder seit dem letzten Tausch.

```rust
extern "C" fn below_screen() {
    let n = SINCE.get().saturating_add(1);
    if READY.get() != 0 && n >= 2 {
        vic::MEMORY.write(NEXT.get());
        vic::set_scroll_x(SCROLL.get());
        READY.set(0);
        SINCE.set(0);
    } else {
        SINCE.set(n);
    }
}
```

- Der Raster-Interrupt bei Zeile 252, unter dem Band, in jedem Bild.
- Ein Bild ist bereit und zwei sind vergangen: der neue Satz und das feine Scrollen, beide zugleich, damit der VIC nie
  die Hälfte von jedem zeigt. `READY.set(0)` sagt es dem Hauptprogramm.
- Sonst zählt er. `saturating_add` bleibt bei 255 stehen, statt herumzugehen.

```rust
let area = mem::claim_under_kernal().region();
let mut scroller = fx::SineScroller::new(SETS, 6, 0x8000, &WAVE, MESSAGE, area);
```

- `claim_under_kernal`: die 8 KB unter dem KERNAL, für den Scroller.
- `SineScroller::new`: ein Band von 6 Zeilen in den zwei Sätzen, die Buchstaben aus dem Font bei `$8000`, die Welle, und
  ein Programm für jedes Zeichen von `MESSAGE`. Sie zu schreiben dauert etwa 20.000 Zyklen pro Buchstabe, eine drittel
  Sekunde.

```rust
let text: &[u8; 40] = LOOPED[first..first + 40].try_into().unwrap();
let scroll = 7 - fine;
scroller.draw(text, along.wrapping_add(scroll));
NEXT.set(VideoLayout::text(SCREEN, scroller.flip()).pointers());
SCROLL.set(scroll);
READY.set(1);
while READY.get() != 0 {}
```

- `draw`: die 40 Buchstaben in den Satz, den der VIC nicht zeigt, Punktspalte `k` von Spalte `c` bei
  `wave[phase + 8c + k]`. `+ scroll` hält die Welle an ihrem Platz, während die Buchstaben wandern.
- `flip`: Der gerade gezeichnete Satz ist der nächste, der gezeigt wird; `pointers()` macht den Wert für `$D018`.
- `READY.set(1)`, dann warten, bis der Interrupt getauscht hat: Dann ist der andere Satz frei zum Zeichnen.

```rust
fine += 2;
if fine == 8 {
    fine = 0;
    first = if first + 1 == MESSAGE.len() { 0 } else { first + 1 };
}
along = along.wrapping_sub(1);
```

- 2 Punkte pro Bild, ein Buchstabe alle 4 Bilder.
- `along` lässt die Welle einen Schritt pro Bild wandern; ein `u8` geht bei 256 herum, wie die Tabelle.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| ein Programm für jeden Buchstaben | vom SDK am Anfang geschrieben, ins RAM | nur die Punkte, die ein Buchstabe hat, keine Masken |
| ein Bild zeichnen | diesen Programmen | 16.000 bis 27.000 Zyklen: ein Bild in zweien |
| die Sätze tauschen | Rust, in einem Raster-Interrupt | unter dem Bildschirm, damit der VIC nie ein halbes Bild zeigt |
| der Text und die Welle | Rust | einmal pro Bild |

Nach dem Beispiel `sine_scroller` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/sine.md`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `mem::prepare!(mem::Config::Io)` | die ROMs weg, die Chips da: RAM unter dem KERNAL |
| `mem::claim_under_kernal()` | dieses RAM, für den Arbeitsbereich des Scrollers |
| `fx::SineScroller::new(sets, rows, font, &wave, letters, area)` | das Band in zwei Sätzen, und der Code der Buchstaben |
| `scroller.show(screen, row)`, `shown()` | die Codes des Bands in den Bildschirm; der Satz, der jetzt gezeigt wird |
| `scroller.draw(&text, phase)`, `flip()` | ein Bild in den verborgenen Satz; dieser Satz soll gezeigt werden |
| `fx::sine(middle, amplitude)` | ein Sinus von 256 Schritten, gemacht beim Übersetzen |
| `mem::ZeroPage` | eine Variable in der Zeropage, für Interrupt und Hauptprogramm |
| `Raster::new(line, f)`, `irq::set_rasters` | die Rastertabelle mit `below_screen` |
| `vic::MEMORY`, `vic::set_scroll_x` | `$D018` und das feine Scrollen |
| `irq::install`, `irq::set_kernal_tick(false)` | der Interrupt des SDK, ohne den Takt des KERNAL |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$8000`–`$87FF` | der Font: eine Kopie der Zeichen des C64 |
| `$8800`–`$8BE7` | der Bildschirm: das Band in den Zeilen 9 bis 14, sonst Zeichen 255 |
| `$A000`–`$A7FF` | Zeichensatz A |
| `$A800`–`$AFFF` | Zeichensatz B |
| `$E000`–`$FFFF` | unter dem KERNAL: Tabellen, die Welle, der Code der Buchstaben |

## Probier das

- **Eine Welle** statt zwei: `WAVE` als `fx::sine(20, 20)` selbst.
- **Schnellere Buchstaben**: 4 Punkte pro Bild statt 2: dieselbe Arbeit.
- **Der Takt des KERNAL** wieder an (`irq::set_kernal_tick(true)`): Halten 25 Bilder in der Sekunde noch?
- **Kleinbuchstaben** im Text: Wie viele verschiedene Buchstaben passen, bevor das Programm anhält?

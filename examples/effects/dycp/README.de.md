# DYCP: different Y character position

Ein Lauftext reitet auf einer Welle: jeder Buchstabe auf seiner eigenen Höhe, die Welle rollt durch sie, der Text
gleitet weiter, 50-mal in der Sekunde. Kein Register ändert sich in einem genauen Zyklus: Der VIC zeigt einen Zeichensatz, den
das Programm in jedem Bild neu zeichnet.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie ein Band von Zeichen, jeder Platz mit einem eigenen Zeichen, einen Buchstaben in
jeder Höhe stehen lässt; wie eine Wellentabelle 40 Höhen in wenigen Zyklen gibt; warum das Zeichnen geschehen
muss, während der Strahl woanders ist; und wie feines Scrollen und das Weiterrücken des Texts um einen
Buchstaben ein weiches Gleiten ergeben.

## Wie es funktioniert

Ein Buchstabe sind 8 Bytes, eines für jede Zeile. Um 3 Zeilen tiefer zu stehen, müsste er über zwei
Zeichen verteilt gezeichnet werden. DYCP macht das einfach mit einem Band von 6 Zeilen, in dem jede Stelle ein
eigenes Zeichen hat: Spalte `c` zeigt die Zeichen `6c` bis `6c + 5`, eines unter dem anderen. Im Zeichensatz
folgen sie aufeinander, also ist eine Spalte ein Streifen von 48 Bytes, und ein Buchstabe, der zu Byte `y`
seines Streifens kopiert wird, steht `y` Zeilen tiefer, irgendwo von 0 bis 40.

![Spalte 2 des Bands: ihre Codes auf dem Bildschirm, ihre 48 Bytes im Zeichensatz und ein Buchstabe 13 Zeilen tiefer](pictures/de/strips.svg)

Für jede Spalte löscht `fx::Dycp::draw` nur die Bytes der alten Stelle, die die neue nicht bedeckt, und
kopiert die 8 Bytes des Buchstabens: 13 Zyklen pro Byte. Das feine Scrollen (`$D016`) verschiebt das Band um
Punkte; alle 8 Punkte rückt der Text um einen Buchstaben weiter. Der Rest des Bildschirms zeigt Zeichen 255,
das das Band nie nutzt.

![Ein Bild des Bands, jeder Buchstabe in der Höhe seiner Spalte, und wann das Programm zeichnet, über zwei Bilder](pictures/de/wave.svg)

## Zeiten

```text
Zeile 115 ▓▓▓ das Band, Zeilen 8 bis 13: der VIC liest den Zeichensatz
Zeile 163 ─── das Band ist vorbei: alle 40 Spalten zeichnen, 9.500 bis 11.500 Zyklen
Zeile  54 ─── (des nächsten Bilds) fertig, lange bevor das Band wiederkommt;
              dann das feine Scrollen und die nächsten Buchstaben und Höhen (fx::sample)
```

Das Programm darf den Zeichensatz nicht ändern, während der Strahl das Band zeigt: Ein halber Buchstabe wäre
alt, halb neu. Also zeichnet es nach dem Band und bereitet das nächste Bild vor, wenn das Zeichnen fertig ist.

## Das Programm, Stück für Stück

```rust
static LOOPED: [u8; MESSAGE.len() + 40] = {
    let mut looped = [0u8; MESSAGE.len() + 40];
    let mut i = 0;
    while i < looped.len() {
        looped[i] = MESSAGE[i % MESSAGE.len()];
        i += 1;
    }
    looped
};
```

Der Text mit seinen ersten 40 Buchstaben noch einmal am Ende: 40 Buchstaben ab jeder Stelle sind ein Stück
Speicher, ohne Kopieren. Gemacht, während das Programm übersetzt wird.

```rust
static WAVE: [u8; 256] = fx::sine(20, 20);

const SCREEN: u16 = 0x8800;
const SET: u16 = 0xA000;
```

- `fx::sine(20, 20)`: 256 Schritte eines Sinus um 20, 20 hinauf und hinunter: Höhen 0 bis 40.
- Die Bank des VIC von `$8000` bis `$BFFF`: der Bildschirm bei `$8800`, die Zeichen des Bands bei `$A000` und
  der Font bei `$8000`.

```rust
mem::copy_char_rom(mem::CharSet::LowerUpper, 0x8000);
VideoLayout::text(SCREEN, SET).apply();
vic::CONTROL2.modify(|c| c - vic::Control2::COLS40);
let mut dycp = fx::Dycp::new(SET, 6, 0x8000);
dycp.show(SCREEN, 8);
```

- `copy_char_rom`: die eigenen Zeichen des C64, mit Kleinbuchstaben, ins RAM bei `$8000`: der Font, aus dem die
  Buchstaben kommen.
- `VideoLayout::text`: Der VIC zeigt den Bildschirm bei `$8800` mit den Zeichen bei `$A000`.
- `- COLS40`: 38 Spalten. Der Rahmen verdeckt die Spalten, in denen Buchstaben kommen und gehen, während das Band
  scrollt.
- `Dycp::new(SET, 6, 0x8000)`: ein Band von 6 Zeilen. `show(SCREEN, 8)`: seine Codes in die Zeilen 8 bis 13,
  alle leer.

```rust
irq::install();
irq::set_kernal_tick(false);
```

Der 60-Hz-Takt des KERNAL (Tastatur, Uhr) wird ausgeschaltet: Er würde dem Zeichnen Zeit nehmen.

```rust
let text: &[u8; 40] = LOOPED[first..first + 40].try_into().unwrap();
fx::sample(&WAVE, phase.wrapping_sub(fine), 8, &mut heights);
vic::wait_line(163);
dycp.draw(text, &heights);
vic::set_scroll_x(7 - fine);
```

- `text`: die 40 Buchstaben ab `first`.
- `fx::sample`: `heights[k] = WAVE[phase - fine + 8k]`. 8 Schritte pro Spalte ergeben eine Welle über 32 Spalten.
  `- fine` hält die Welle an ihrem Platz auf dem Bildschirm, während sich das Band bewegt.
- `wait_line(163)`: unter dem Band. Dann `draw`, und das Band 7 − `fine` Punkte nach rechts.

```rust
fine += 1;
if fine == 8 {
    fine = 0;
    first = if first + 1 == MESSAGE.len() { 0 } else { first + 1 };
}
phase = phase.wrapping_add(3);
```

- Nach 8 Punkten rückt der Text um einen Buchstaben weiter, und das feine Scrollen beginnt von vorn.
- `first` geht am Ende des Texts zurück auf 0; `phase` ist ein `u8` und geht bei 256 herum, wie die Welle.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| die Buchstaben löschen und kopieren | dem Assembler des SDK (`c64-fx`, `asm/dycp.s`) | 40 Spalten in weniger als einem Bild |
| die Höhen aus der Welle | dem Assembler des SDK (`fx::sample`) | 1.100 Zyklen statt 3.000 in Rust |
| der Text, die Phase der Welle, das Scrollen | Rust | einmal pro Bild |

Eine sanfte Welle ist eine schnelle Welle: Wenn der Text um eine Spalte weiterrückt, springt jede Höhe um den
Schritt einer Spalte auf der Welle, und ein großer Sprung heißt mehr zu löschen. 8 Schritte pro Spalte und 3 pro
Bild halten das Zeichnen unter 11.500 Zyklen.

Nach dem Beispiel `dycp` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/dycp.md`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `fx::Dycp::new(chars, rows, font)` | ein Band von 2 bis 6 Zeilen, seine Zeichen bei `chars`, Buchstaben aus `font` |
| `dycp.show(screen, row)` | löscht die Zeichen des Bands, schreibt seine Codes ab Zeile `row` in den Bildschirm |
| `dycp.draw(&text, &heights)` | 40 Buchstaben, jeder in seiner Höhe: löscht die alten Plätze, kopiert die neuen |
| `fx::sine(middle, amplitude)` | eine Tabelle von 256 Schritten eines Sinus, gemacht beim Übersetzen |
| `fx::sample(&table, angle, step, &mut out)` | `out[k] = table[angle + k × step]` |
| `mem::copy_char_rom` | die Zeichen des C64 ins RAM |
| `VideoLayout::text(screen, chars).apply()` | wo der VIC den Bildschirm und die Zeichen findet |
| `irq::install`, `irq::set_kernal_tick(false)` | der Interrupt des SDK, ohne den Takt des KERNAL |
| `vic::wait_line`, `vic::set_scroll_x` | wartet auf eine Zeile; das feine Scrollen, 0 bis 7 Punkte |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$8000`–`$87FF` | der Font: eine Kopie der Zeichen des C64 |
| `$8800`–`$8BE7` | der Bildschirm: Codes 0 bis 239 in den Zeilen 8 bis 13, sonst 255 |
| `$A000`–`$A77F` | die Zeichen des Bands, 40 Streifen zu 48 Bytes |
| `$A7F8`–`$A7FF` | Zeichen 255: leer |
| `$D800`–`$DBE7` | das Farb-RAM: der Regenbogen, 5 Spalten je Farbe |

## Probier das

- **Eine flachere Welle**: `fx::sine(10, 10)`, und weniger Zeilen in `Dycp::new`.
- **Eine kürzere Welle**: 16 Schritte pro Spalte statt 8, und schau, ob das Zeichnen noch rechtzeitig endet.
- **Farben, die mitwandern** mit den Buchstaben, statt stillzustehen.
- **Schneller**: `phase.wrapping_add(6)`: Die Welle rollt doppelt so schnell. Endet das Zeichnen noch rechtzeitig?

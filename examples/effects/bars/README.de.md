# Rasterbalken

Farbbalken quer über das ganze Bild, Farben, die durch sie hindurchlaufen, und eine Textzeile, die
sich wellt. Nichts auf dem Bildschirm bewegt sich im Speicher: Eine Liste von Änderungen gibt dem VIC
an bestimmten Zeilen neue Farben und ein neues Scrolling, in jedem Bild.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie der C64 sein Bild Zeile für Zeile zeichnet, wie Textzeilen und Zeilen des
Bildes zusammenhängen (und warum das Programm `51 + TEXT_ROW * 8` schreibt), was eine Copper-Liste ist
und welche Regeln sie hat, und wie ein Programm so eine Liste 50-mal in der Sekunde ändert.

## Wie das Bild gezeichnet wird

Der VIC, der Grafikchip des C64, zeichnet das Bild als 312 waagrechte **Rasterzeilen**, eine nach der
anderen, von oben nach unten, und fängt wieder an: 50 Bilder in der Sekunde auf einem PAL-C64. Der
Prozessor kann fragen, bei welcher Zeile der VIC gerade ist, und der VIC kann ihn unterbrechen, wenn er
eine bestimmte Zeile erreicht.

Mehr braucht dieses Beispiel nicht. Ändert sich die Farbe des Rahmens, während der VIC in Zeile 70 ist,
hat alles ab Zeile 70 die neue Farbe, bis zur nächsten Änderung. Ändert man sie in jeder Zeile, hat
jede Zeile ihre eigene Farbe: ein **Rasterbalken**.

![Ein Bild, Zeile für Zeile: die Balken bei den Zeilen 70, 100 und 200, der wellende Text bei 139 bis 154, und wo die Hauptschleife arbeitet](pictures/de/frame.svg)

Jede Zeile dauert 63 Takte des Prozessors (64 Mikrosekunden). Das ist wenig: Eine Routine, die in jeder
Zeile eine Farbe schreibt, muss jedes Mal rechtzeitig für die nächste Zeile bereit sein. Das SDK hat
solche Routinen, in Assembler geschrieben, und eine **Copper-Liste** sagt, welche davon bei welcher
Zeile läuft.

## Textzeilen und Zeilen des Bildes

Zwei Arten von Zahlen treffen in diesem Programm aufeinander, und man verwechselt sie leicht:

| | zählt | von | bis | benutzt von |
|---|---|---|---|---|
| **Textzeile** (row) | Zeilen Text, je 8 Rasterzeilen hoch | 0 (oben) | 24 (unten) | `screen::move_to(column, row)` |
| **Rasterzeile** (line) | Zeilen des Bildes | 0 (Oberkante des Bildes) | 311 (unten) | die Copper-Liste, `vic::wait_line` |

Der Bildschirm mit seinen 25 Textzeilen beginnt nicht bei Rasterzeile 0: Darüber liegt der Rahmen, die
Zeilen 0 bis 50. Textzeile 0 sind die Rasterzeilen 51 bis 58, Textzeile 1 die Rasterzeilen 59 bis 66
und so weiter: Jede Textzeile hat 8 Rasterzeilen, weil ein Zeichen 8 Punkte hoch ist und jede Reihe von
Punkten eine Rasterzeile ist.

![Ein Zeichen ist 8 Punkte hoch; Textzeile r beginnt bei Rasterzeile 51 + 8 × r; die Textzeilen 11 und 12 sind die Rasterzeilen 139 bis 154](pictures/de/rows.svg)

Die erste Rasterzeile einer Textzeile ist also **51 + 8 × Textzeile**. Genau das schreibt das Programm:

```rust
const TEXT_ROW: u8 = 11;                            // die Textzeile, in die der Text kommt
const TEXT_LINE: u16 = 51 + TEXT_ROW as u16 * 8;    // dieselbe Stelle in Rasterzeilen: 139
```

- **51**: die erste Rasterzeile des Bildschirms. Die Zeilen 0 bis 50 sind der Rahmen darüber. (Man kann
  den VIC auf 24 Textzeilen stellen oder den Bildschirm nach oben und unten scrollen; dann beginnt er
  woanders. Dieses Programm behält die übliche Einstellung, wie fast jedes Programm.)
- **8**: Rasterzeilen je Textzeile.
- **`as u16`**: Das Bild hat 312 Zeilen, mehr als ein `u8` (0 bis 255) fassen kann. `TEXT_ROW` ist ein
  `u8`, weil Textzeilen nur bis 24 gehen; es wird zum `u16` gemacht, bevor es malgenommen wird.
- `TEXT_ROW` wird zweimal benutzt: von `screen::move_to`, um den Text dorthin zu schreiben, und über
  `TEXT_LINE` von der Welle, damit die Welle genau dort ist, wo der Text steht.

## Ein Balken

`copper::bar(70, colours)` ist ein Eintrag der Liste: Bei Zeile 70 beginnt ein Interrupt, und in jeder
der folgenden Zeilen schreibt er die nächste der Farben in den Rahmen (`$D020`) und den Hintergrund
(`$D021`), genau dann, wenn der VIC diese Zeile beginnt. Mit 13 Farben ist der Balken 13 Zeilen hoch,
die Zeilen 70 bis 82. Nach der letzten haben beide wieder ihre Farbe von vorher: Schwarz.

**Farbzyklen**: Die Hauptschleife gibt jedem Balken in jedem Bild 13 neue Farben aus den 28 Farben von
`RAINBOW`, jedes Mal eine Stelle weiter. Die Farben scheinen durch den Balken zu laufen.

![Der Regenbogen aus 28 Farben, das Fenster aus 13, das ein Balken zeigt, und wie es in jedem Bild eine Stelle weiterrückt](pictures/de/bar.svg)

```rust
let colors = |from: usize| -> &'static [Color] { &RAINBOW[from % 16..][..13] };
```

- `colors` ist eine Closure: eine kleine Funktion innerhalb von `start`, die die Stelle bekommt, an der
  sie beginnt.
- `from % 16`: der Rest der Division durch 16; die Stelle geht also 0, 1, 2 … 15 und dann wieder 0, wie
  groß `time` auch wird.
- `[from % 16..]` ist der Regenbogen ab dieser Stelle, `[..13]` die ersten 13 davon. Die größte Stelle
  ist 15, und 15 + 13 = 28: Der Regenbogen ist genau lang genug.
- `&'static [Color]`: ein Slice von Farben, der so lange lebt wie das Programm. Die Copper-Liste behält
  den Slice und liest ihn in jedem Bild, also darf er auf nichts zeigen, das später fort ist; `RAINBOW`
  ist ein `static`, also sind auch seine Teile `'static`.

Die drei Balken bekommen `colors(time)`, `colors(time + 5)` und `colors(time + 10)`: denselben
Regenbogen, jeweils fünf Stellen weiter, damit sie nicht gleich aussehen.

## Die Welle

`copper::wave(TEXT_LINE, dots)` ändert in jeder Zeile das **Feinscrolling** des VIC: `$D016`, Bits 0
bis 2, sagt, um wie viele Punkte (0 bis 7) der VIC das Bild nach rechts schiebt. In jeder Zeile neu
geschrieben, hat jede Zeile der beiden Textzeilen ihren eigenen Platz, und der Text wellt sich.

![Die Tabelle WAVE mit 32 Zahlen, die 16, die jedes Bild nimmt, und die 16 Rasterzeilen des Textes, um sie verschoben](pictures/de/wave.svg)

- `WAVE` enthält 32 Zahlen, zwei Wellen hintereinander. Ein Bild nimmt 16 davon, eine für jede
  Rasterzeile zweier Textzeilen (2 × 8).
- `&WAVE[time / 2 % 16..][..16]`: wie bei den Farben, ab einer Stelle, die wandert. `time / 2` rückt sie
  nur jedes zweite Bild weiter, 25-mal in der Sekunde, so läuft die Welle ruhig den Text hinunter.
- Jede Zahl muss 0 bis 7 sein. `copper::wave` prüft das: in der Liste beim Übersetzen, in `LIST.set`
  während das Programm läuft.

## Die Copper-Liste und ihre Regeln

```rust
static LIST: Copper<4> = Copper::new([
    copper::bar(70, &STEEL),
    copper::bar(100, &STEEL),
    copper::wave(TEXT_LINE, &WAVE),
    copper::bar(200, &STEEL),
]);
```

- `Copper<4>`: eine Liste aus vier Einträgen. `static`: Sie lebt so lange wie das Programm; die
  Interrupts lesen sie in jedem Bild.
- Die Einträge beginnen mit `STEEL`, grauen Farben, und dem ganzen `WAVE`: das, was das erste Bild zeigt,
  bevor die Schleife den Regenbogen setzt.
- Ein Interrupt kann eine Routine nicht im letzten Moment starten: Er braucht ein paar Zeilen, um sich
  vorzubereiten. Darum hat die Liste **Regeln**, und `Copper::new` prüft sie beim Übersetzen:

![Die Liste, wie das Beispiel sie hat, dieselbe mit TEXT_ROW = 1, die die Regeln bricht, und eine Liste, die sie mit dem Text in Zeile 1 einhält](pictures/de/list.svg)

1. Die Einträge gehen in der Reihenfolge der Liste das Bild hinunter.
2. Von einem Eintrag zum nächsten liegen mindestens 8 Zeilen, eine Textzeile.
3. Vor einem Balken oder einer Welle liegen mindestens 10 Zeilen, gezählt vom Ende des vorigen Eintrags.

Eine Liste, die eine Regel bricht, lässt sich nicht übersetzen: Die Meldung sagt, welcher Eintrag zu
nahe ist. Darum kann es das Programm scheitern lassen, wenn man nur `TEXT_ROW` ändert (siehe
„Probier das“).

## Das Programm, Stück für Stück

```rust
#![no_std]
#![no_main]
use c64::prelude::*;
use Color::*;
c64::main!(start);
```

- `#![no_std]` und `#![no_main]`: Der C64 hat kein Betriebssystem, also gibt es keine Standardbibliothek
  und kein `main` von Rust selbst.
- `use c64::prelude::*`: die üblichen Namen des SDK, hier `vic`, `screen`, `copper`, `Copper` und `Color`.
- `use Color::*`: die Farben nur mit ihrem Namen, `Blue` statt `Color::Blue`.
- `c64::main!(start)`: Das Programm beginnt mit der Funktion `start`. Hält es je mit einem Fehler an
  (einer Panic), zeigt das SDK die Meldung auf einem roten Bildschirm.

```rust
fn start() {
    vic::BORDER.write(Black);
    vic::BACKGROUND0.write(Black);
    screen::clear();
    screen::set_text_color(White);
    screen::move_to(9, TEXT_ROW);
    screen::print("Rust on the Commodore 64");
    ...
    LIST.start();
```

- `vic::BORDER` ist das Farbregister des Rahmens (`$D020`), `vic::BACKGROUND0` das des Hintergrunds
  (`$D021`). Beide schwarz: Die Balken sind die einzige Farbe.
- `screen::clear()` füllt den Bildschirm mit Leerzeichen; `set_text_color` wählt die Farbe dessen, was
  als Nächstes geschrieben wird; `move_to(9, TEXT_ROW)` setzt den Cursor in Spalte 9 (von 0 bis 39) und
  Textzeile 11; `print` schreibt den Text dorthin. Die zweite Zeile kommt nach `TEXT_ROW + 1`, in Hellblau.
- `LIST.start()`: Ab jetzt arbeitet der C64 die Liste in jedem Bild ab, von selbst. Beim ersten Mal
  vermisst er den C64 eine Zehntelsekunde lang, damit die Interrupts genau sind.

```rust
let mut time = 0usize;
loop {
    vic::wait_line(215);
    time = (time + 1) % 32;
    LIST.set(0, copper::bar(70, colors(time)));
    LIST.set(1, copper::bar(100, colors(time + 5)));
    LIST.set(2, copper::wave(TEXT_LINE, &WAVE[time / 2 % 16..][..16]));
    LIST.set(3, copper::bar(200, colors(time + 10)));
}
```

- `time` zählt die Bilder: 0, 1, 2 … 31, dann wieder 0. Die Farben wiederholen sich nach 16 Bildern
  (`% 16`), die Welle nach 32 (`/ 2 % 16`), also genügt 32. Endlos weiterzuzählen ginge schief: Auf dem
  C64 hat ein `usize` 16 Bits, und die Projekte des SDK halten mit einer Meldung an, wenn eine Zahl zu
  groß wird (`overflow-checks` in der `Cargo.toml`). Nach 65.536 Bildern, 22 Minuten, täte
  `time += 1` genau das.
- `vic::wait_line(215)` wartet, bis der VIC Zeile 215 erreicht: unter dem letzten Balken (200 bis 212).
  Von hier bis Zeile 59 des nächsten Bildes läuft kein Eintrag der Liste, also kann die Schleife sie
  ändern, ohne dass ein Bild je die halbe Änderung zeigt.
- `LIST.set(index, entry)` ersetzt den Eintrag Nummer `index` (der erste ist 0), während die Liste läuft.
  Die Zeilen bleiben dieselben; nur die Farben und der Anfang der Welle sind neu. Auch `set` prüft die
  Regeln.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `vic::BORDER`, `vic::BACKGROUND0` | die Register der Rahmen- und der Hintergrundfarbe, `$D020` und `$D021` |
| `screen::clear` | füllt den Bildschirm mit Leerzeichen, der Cursor geht nach links oben |
| `screen::set_text_color` | die Farbe dessen, was ab jetzt geschrieben wird |
| `screen::move_to` | setzt den Cursor auf eine Spalte (0 bis 39) und eine Textzeile (0 bis 24) |
| `screen::print` | schreibt Text an den Cursor |
| `Copper::new` | eine Copper-Liste; prüft ihre Regeln beim Übersetzen |
| `copper::bar` | ein Eintrag: eine Farbe je Zeile für Rahmen und Hintergrund, ab einer Zeile |
| `copper::wave` | ein Eintrag: ein Feinscrolling (0 bis 7 Punkte) je Zeile, ab einer Zeile |
| `Copper::start` | der C64 arbeitet die Liste ab jetzt in jedem Bild ab |
| `Copper::set` | ersetzt einen Eintrag, während die Liste läuft |
| `vic::wait_line` | wartet, bis der VIC eine bestimmte Zeile zeichnet |

Im Editor zeigt die Maus auf einem Namen die Beschreibung des SDK, F12 springt dorthin.
**Hilfe > SDK-Referenz** hat sie alle.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| die Balken und die Welle, Zeile für Zeile | Assembler des SDK (`c64lib-copper64`) | ein Schreiben im falschen Takt verschiebt die Kante einer Farbe; übersetzter Code kann keine Takte versprechen |
| der stabile Beginn jedes Interrupts | Assembler des SDK (`c64-irq`) | ein Interrupt beginnt bis zu 7 Takte zu spät; er wartet das aus |
| welche Farben, wo, wie sie sich bewegen | Rust, einmal je Bild | dafür ist Zeit: von Zeile 215 bis Zeile 59 des nächsten Bildes |

Jede achte Zeile des Bildschirms ist eine **Bad Line**: Der VIC nimmt sich 40 ihrer 63 Takte, um die
nächste Textzeile zu lesen, und dem Prozessor bleiben nur 23. Die Routinen des SDK sind auf den Takt
genau abgezählt, damit sie auch in diese Zeilen passen.

## Probier das

- **Den Text nach oben schieben, in Textzeile 1.** Ändere `TEXT_ROW` auf `1` und übersetze: Es geht
  nicht. Die Welle läge jetzt bei den Zeilen 59 bis 74, aber sie ist der dritte Eintrag, nach dem Balken
  bei Zeile 100 (Regel 1), und sie läuft in den Balken bei Zeile 70 (Regel 3). Stell die Welle an den
  Anfang der Liste und die Balken darunter, zum Beispiel auf die Zeilen 100, 130 und 200, und passe die
  Nummern in `LIST.set` an: Eintrag 0 ist jetzt die Welle, die Einträge 1 bis 3 sind die Balken.
- **Ein vierter Balken.** Er braucht 23 Zeilen Platz: 13 für sich und 10 davor. Mach daraus `Copper<5>`,
  gib ihm einen Platz zwischen zwei anderen und ein `LIST.set` in der Schleife.
- **Schnellere oder langsamere Farben.** `colors(time * 2)` lässt sie doppelt so schnell laufen,
  `colors(time / 4)` ein Viertel so schnell; dann muss `time` weiter zählen, bevor es wieder bei 0
  beginnt, bis 64 (`% 64`), sonst springen die Farben.
- **Ein glatterer Regenbogen.** Nach Stelle 15 springt der Balken zurück auf Stelle 0, und man sieht einen
  kleinen Sprung. Er verschwindet, wenn sich die Farben nach 16 Stellen wiederholen: `RAINBOW[i]` gleich
  `RAINBOW[i + 16]` für jedes `i`. Entwirf so einen Regenbogen aus 28 Farben.
- **Eine andere Welle.** Die Zahlen in `WAVE` dürfen nicht größer als 7 sein; probier eine steilere Welle
  von 0 bis 7 und zurück, oder eine, die nur in eine Richtung geht: Das macht den Text schräg.
- **Balken, die sich auf und ab bewegen**, wie im Grundlagen-Beispiel `raster`: Ändere in der Schleife
  die Zeile in `copper::bar`. Halte die Regeln ein: `set` hält das Programm an, wenn zwei Einträge zu nahe
  kommen.

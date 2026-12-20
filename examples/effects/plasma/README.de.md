# Plasma

Feuer fließt über den ganzen Bildschirm, 50 Bilder in der Sekunde (60 auf NTSC): Hügel und Täler aus drei Wellen, in
Tönen von Schwarz über Rot und Orange bis Gelb.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie eine Summe aus drei Wellen Wolken macht; wie ein Zeichensatz aus Schattierungen Zahlen zu
Farben macht; warum eine Routine ohne Schleifen ein Drittel schneller ist; und wie ein Start unter dem Bildschirm
verhindert, dass ein Bild die Hälfte von zweien zeigt.

## Wie es funktioniert

Jede Zelle bekommt einen Wert, `xs[column + shifts[row]] + ys[row] + cycle`, und der Wert ist das Zeichen der Zelle.
Der Zeichensatz hat 256 Schattierungen, am Anfang gemacht aus den Farben des Multicolor-Modus (Schwarz, Rot, Orange,
Gelb) und einem 4 × 4-Dither: Eine Schattierung zwischen zwei Farben zeigt einige Punkte der nächsten.

![Ein Bild des Programms: seine 1.000 Zellen, die Wellen darüber und daneben, eine Zelle ausgerechnet, und die 49 Schattierungen](pictures/de/sum.svg)

- `xs`: 56 Werte entlang der Zeile, jeder fünfte Schritt eines Sinus.
- `ys`: ein Wert für jede Zeile, jeder siebte Schritt. Allein würde es jede Zeile zur selben Linie machen, heller oder
  dunkler.
- `shifts`: wo jede Zeile in `xs` zu lesen beginnt, 0 bis 16. Zeilen, die gegeneinander gleiten, biegen das Plasma:
  Wolken, kein gewebtes Tuch.
- `cycle`: zu allem addiert, damit die Farben durch das Plasma laufen.

Eine Schleife über 1.000 Zellen würde 7 Zyklen jeder Zelle für ihre Zähler brauchen. `fx::Plasma` schreibt
stattdessen eine Routine ohne Schleifen, ein Stück für jede Zelle mit eingebauten Adressen: 11 Zyklen pro Zelle,
11.500 Zyklen für den Bildschirm. Die Routine und ihre Tabellen liegen unter dem BASIC-ROM, das das Programm
ausschaltet.

## Zeiten

```text
Zeile 251 ─── unter dem Bildschirm: alle 1.000 Zellen schreiben, etwa 12.000 Zyklen
          ░░░ dann die Wellen des nächsten Bilds mit fx::sample, etwa 3.000 Zyklen
Zeile  51 ▓▓▓ der VIC zeigt den Bildschirm: Jede Zeile wurde geschrieben, nachdem er sie zuletzt gezeigt hat
```

Unter dem Bildschirm gestartet, schreibt die Routine jede Zeile, nachdem der VIC sie in diesem Bild gezeigt hat und
bevor er sie im nächsten zeigt: Kein Bild zeigt die Hälfte von zweien.

![Der Code, den das SDK für eine Zeile und eine Zelle schreibt, und ein Diagramm der Routine, die die Zeilen vor dem Strahl schreibt](pictures/de/race.svg)

Die ganze Schleife braucht höchstens 15.200 Zyklen der 19.656 eines PAL-Bilds: 50 Bilder in der Sekunde, und 60 auf
NTSC (17.095 Zyklen pro Bild).

## Das Programm, Stück für Stück

```rust
c64::main!(start);
mem::prepare!(mem::Config::Io);
```

`Config::Io`: die ROMs von BASIC und KERNAL aus. Die Routine und ihre Tabellen kommen nach `$9000` bis `$B2AD`: ab
`$A000` dorthin, wo das BASIC-ROM war.

```rust
const SCREEN: u16 = 0x8400;
const CHARSET: u16 = 0x8800;
const AREA: mem::Region = mem::Region { start: 0x9000, len: 0x2400 };
```

- Der Bildschirm und der Zeichensatz in der Bank `$8000` bis `$BFFF` des VIC.
- `AREA`: 9 KB bei einem Vielfachen von 256. Das Plasma braucht 8.877 Bytes davon: 576 für die Tabellen, 12 pro Zeile
  und 8 pro Zelle an Code (`fx::Plasma::needs`).

```rust
static WAVE: [u8; 256] = fx::sine(64, 63);
static BEND: [u8; 256] = fx::sine(8, 8);
```

`WAVE` geht von 1 bis 127: `xs` + `ys` bleibt unter 256, und der Zyklus schiebt es herum. `BEND` geht von 0 bis 16:
die Versätze.

```rust
const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

fn shade(level: u8, row: usize) -> u8 {
    let (colour, step) = (level / 16, level % 16);
    let mut byte = 0;
    for x in 0..4 {
        byte = byte << 2 | if BAYER[row][x] < step { colour + 1 } else { colour };
    }
    byte
}
```

- Ein Byte eines Multicolor-Zeichens sind 4 Punkte von 2 Bits: `00` Schwarz, `01` Rot, `10` Orange, `11` Gelb.
- Schattierung `level` 0 bis 48: `colour = level / 16`, und `step = level % 16` Punkte der 16 in einem 4 × 4-Quadrat
  zeigen schon die nächste Farbe. `BAYER` sagt, welche Punkte zuerst kommen, gleichmäßig verteilt.

```rust
for v in 0..256u16 {
    let up = if v < 128 { v } else { 255 - v };
    let level = (up * 49 / 128) as usize;
    for row in 0..8 {
        mem::ram_write(CHARSET + 8 * v + row, rows[level][row as usize & 3]);
    }
}
```

Zeichen `v` bekommt Schattierung `up × 49 / 128`: heller bis 127, wieder dunkler bis 255. So sehen der Wert 255 und
der Wert 0 gleich aus, und die Wellen gehen bei 256 ohne Naht herum. Jedes Zeichen wiederholt seine 4 Zeilen Dither
zweimal.

```rust
vic::BACKGROUND1.write(Color::Red);
vic::BACKGROUND2.write(Color::Orange);
mem::fill(0xD800, 1000, 8 | Color::Yellow as u8);
```

Die Farben von `01` und `10` (`$D022`, `$D023`), und von `11`: das Farb-RAM, Gelb, mit Bit 3 für Multicolor.

```rust
let mut plasma = fx::Plasma::new(SCREEN, 40, 25, None, AREA);
```

Die Routine für 40 × 25 Zellen des Bildschirms; `None`: keine Palette, die Werte sind die Bildschirmcodes. Sie zu
schreiben dauert etwa 150.000 Zyklen, einmal.

```rust
vic::wait_line(251);
plasma.draw(d);
fx::sample(&WAVE, a, 5, &mut plasma.xs()[..56]);
fx::sample(&WAVE, b, 7, plasma.ys());
fx::sample(&BEND, c, 9, plasma.shifts());
a = a.wrapping_add(2);
b = b.wrapping_sub(3);
c = c.wrapping_add(1);
d = d.wrapping_add(1);
```

- `draw(d)`: die 1.000 Zellen mit dem Zyklus `d`, ab Zeile 251.
- Dann die Tabellen des nächsten Bilds: `fx::sample(&table, angle, step, &mut out)` gibt
  `out[k] = table[angle + k × step]`. `xs` braucht 40 Werte und 16 mehr für den größten Versatz.
- `a`, `b`, `c` und `d` rücken um verschiedene Schritte weiter, und die Wellen treiben gegeneinander: Das Bild
  wiederholt sich erst nach 256 Bildern. Jedes ist ein `u8`, das bei 256 herumgeht, wie die Tabellen.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| die 1.000 Zellen | einer Routine, die das SDK am Anfang schreibt | keine Schleife: 11 Zyklen pro Zelle |
| die Wellen | dem Assembler des SDK (`fx::sample`) | 25 Zyklen pro Wert |
| der Zeichensatz der Schattierungen | Rust, einmal | vor dem ersten Bild |

Nach dem Beispiel `plasma` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/plasma.md`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `mem::prepare!(mem::Config::Io)` | die ROMs weg, die Chips da: RAM bei `$A000` und `$E000` |
| `fx::Plasma::new(target, columns, rows, palette, area)` | schreibt die Routine für die Zellen |
| `plasma.draw(cycle)` | alle Zellen, einmal |
| `plasma.xs()`, `ys()`, `shifts()` | die drei Tabellen der Routine, zum Füllen |
| `fx::sine(middle, amplitude)`, `fx::sample(&table, angle, step, &mut out)` | die Wellen, und Werte daraus |
| `mem::ram_write(address, value)` | ein Byte des Zeichensatzes |
| `mem::fill(address, len, value)` | das Farb-RAM |
| `VideoLayout::text(screen, set).apply()` | Bank, Bildschirm und Zeichensatz des VIC |
| `vic::BACKGROUND1`, `vic::BACKGROUND2`, `Control2::MULTICOLOR` | die Farben des Multicolor-Modus, und der Modus |
| `vic::wait_line(line)` | wartet, bis der Strahl diese Zeile erreicht |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$8400`–`$87E7` | der Bildschirm |
| `$8800`–`$8FFF` | die 256 Schattierungen |
| `$9000`–`$B2AD` | die Routine und ihre Tabellen |

## Probier das

- **Andere Farben**: `BACKGROUND1`, `BACKGROUND2` und das Farb-RAM sind die drei Farben neben Schwarz.
- **Feinere Wolken**: ein größerer Schritt für `xs` als 5. Ein größerer Schritt für die Versätze als 9 lässt sie wirbeln.
- **Eine zweite Welle** in den Zeilen: `fx::sample_add` addiert eine, reicher, und etwa 1.000 Zyklen mehr.
- **Eine Palette** (das vierte Argument von `Plasma::new`), um die Zellen über das Farb-RAM zu färben statt über Zeichen.

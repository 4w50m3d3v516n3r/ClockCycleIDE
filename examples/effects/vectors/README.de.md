# Vektorwürfel

Ein Würfel aus Linien taumelt in Perspektive, seine verdeckten Kanten weggelassen, damit er massiv aussieht, 25 Bilder
in der Sekunde.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie ein Zeichensatz zur Leinwand für Linien wird; wie Bresenhams Verfahren eine Linie ohne
Multiplizieren zeichnet; wie ein 6502 Punkte in 3D mit Tabellen von Quadraten dreht; wie die Flächen gefunden werden,
die zum Auge schauen; und wie zwei Leinwände in zwei Zeichensätzen mit einem einzigen Register tauschen.

## Wie es funktioniert

**Die Leinwand.** Ein Zeichensatz, dessen Codes die Spalten hinunterlaufen: 14 × 14 Zeichen, 112 × 112 Punkte. Das Byte
eines Punkts ist dann `column × 112 + y`, also tritt eine Linie mit einem einzigen Befehl von Punkt zu Punkt.
`fx::Lines` zeichnet mit Bresenhams Verfahren, ausgerollt: etwa 23 Zyklen pro Punkt, 10,5 auf einer flachen Linie, die
die Punkte eines Bytes sammelt.

![Die Codes der Leinwand die Spalten hinunter, die Bytes einer Spalte, die Punkte einer Linie in vier Spalten aus Zeichen, und der Code für einen Punkt](pictures/de/canvas.svg)

**3D ohne Multiplizieren.** Der 6502 kann nicht multiplizieren. `fx::Matrix::turn` macht die Drehung für zwei Winkel
aus Tabellen, und `fx::Projection` dreht die 8 Ecken und setzt sie in Perspektive auf die Leinwand, mit einer Tabelle
von Quadraten: `a × b = f(a + b) − f(a − b)` mit `f(x) = x² / 4`. Eine Ecke weiter weg wird zur Mitte gezogen.

**Verdeckte Linien.** `fx::facing` erkennt an den Ecken auf der Leinwand, welche Flächen zum Auge schauen: Eine Fläche,
die es tut, läuft im Uhrzeigersinn. Nur ihre Kanten werden gezeichnet, aus einer Tabelle, die beim Übersetzen entsteht:
3 bis 5 Linien weniger.

![Der Würfel eines Bilds mit nummerierten Ecken und gestrichelten verdeckten Kanten, die Schritte eines Bilds mit ihren Zyklen, und vier weitere Bilder](pictures/de/cube.svg)

## Zeiten

Zwei Leinwände in zwei Zeichensätzen, mit denselben Codes auf dem Bildschirm: Nur `$D018` ändert sich.

```text
          ░░░ Hauptprogramm: drehen, projizieren, die verborgene Leinwand löschen, ihre Kanten zeichnen
Zeile 251 ─── unter dem Bildschirm: sie zeigen ($D018), die andere wird verborgen
```

Die Arbeit braucht höchstens 28.702 Zyklen auf PAL und 29.252 auf den alten NTSC-Maschinen: Zwei Bilder haben 39.312
und 33.536. 25 Bilder in der Sekunde auf PAL, 30 auf NTSC.

## Das Programm, Stück für Stück

```rust
const SCREEN: u16 = 0x8400;
const SETS: [u16; 2] = [0x8800, 0xA000];
const SIZE: u8 = 14;
```

- Der Bildschirm und zwei Zeichensätze in der Bank `$8000` bis `$BFFF` des VIC. Nicht `$9000` bis `$9FFF`: Dort sieht
  der VIC das Zeichen-ROM.
- Der zweite Satz bei `$A000`, wo das BASIC-ROM war: `mem::prepare!(mem::Config::Io)` schaltet es aus, damit das
  Programm seine eigenen Linien zurücklesen kann.
- `SIZE`: 14 × 14 Zeichen, 196 der 255, die eine Leinwand haben darf.

```rust
const CUBE: [[i8; 3]; 8] = [
    [-26, -26, -26], [26, -26, -26], [-26, 26, -26], [26, 26, -26],
    [-26, -26, 26], [26, -26, 26], [-26, 26, 26], [26, 26, 26],
];
const EDGES: [[u8; 2]; 12] = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
```

- Die Ecken, 26 Punkte von der Mitte in jede Richtung: x nach rechts, y nach unten, z in den Bildschirm hinein.
- Ecke `i` hat x in Bit 0, y in Bit 1, z in Bit 2 von `i`. Eine Kante verbindet zwei Ecken, die sich in einem Bit
  unterscheiden.

```rust
static VIEW: fx::Projection = fx::Projection::new(200, [56, 56]);
```

Das Auge 200 Punkte vor dem Würfel, die Mitte bei (56, 56), der Mitte der Leinwand. Ein Punkt kommt nach
`56 + x × 200 / (200 + z)`: weiter weg, näher an der Mitte. Die Tabelle für die Division entsteht beim Übersetzen.

```rust
const FACES: [[u8; 3]; 6] = [[0, 2, 6], [1, 5, 7], [0, 4, 5], [2, 3, 7], [0, 1, 3], [4, 6, 7]];
const SIDES: [[u8; 2]; 12] = [[2, 4], [3, 4], [2, 5], [3, 5], [0, 4], [1, 4], [0, 5], [1, 5], [0, 2], [1, 2], [0, 3], [1, 3]];
```

- Jede Fläche durch drei ihrer Ecken, im Uhrzeigersinn von außen gesehen: −x, +x, −y, +y, −z, +z.
- `SIDES`: die zwei Flächen an jeder Kante von `EDGES`.

```rust
static SHOWN: [([[u8; 2]; 12], u8); 64] = {
```

Für jede der 64 Mengen von Flächen, die zum Auge schauen (6 Bits), die Kanten zum Zeichnen: Eine Kante zeigt sich, wenn
eine ihrer zwei Flächen es tut. Beim Übersetzen gemacht: In der Schleife ist es ein Nachschlagen.

```rust
let mut canvases = SETS.map(|set| fx::Lines::new(set, SIZE, SIZE));
mem::fill(SCREEN, 1000, 255);
canvases[0].show(SCREEN, 5, 13);
```

- Eine Leinwand in jedem Satz.
- Code 255 ist leer: der Rest des Bildschirms.
- `show` schreibt die Codes der Leinwand in die Zeilen 5 bis 18, Spalten 13 bis 26. Beide Leinwände haben dieselben
  Codes, also wird der Bildschirm einmal geschrieben.

```rust
for (r, c) in SHINE.into_iter().enumerate() {
    mem::fill(0xD800 + 40 * (5 + r as u16) + 13, SIZE as u16, c as u8);
}
```

Eine Farbe für jede Zeile der Leinwand im Farb-RAM: Blau an den Rändern, Weiß in der Mitte. Eine Linie nimmt die Farbe
der Zeilen an, die sie kreuzt.

```rust
let turn = fx::Matrix::turn(a, b, 0);
let mut points = [[0u8; 2]; 8];
VIEW.project(&turn, &CUBE, &mut points);
canvases[hidden].clear();
canvases[hidden].edges(&points, shown(&points));
vic::wait_line(251);
vic::MEMORY.write(MemoryPointers::new(SCREEN - 0x8000, SETS[hidden] - 0x8000));
hidden ^= 1;
a = a.wrapping_add(2);
b = b.wrapping_add(3);
```

- `turn(a, b, 0)`: `a` um die x-Achse, `b` um die y-Achse; 256 sind eine ganze Drehung.
- `project`: die 8 Ecken auf der Leinwand.
- `clear` löscht nur das Rechteck, das die letzten Linien in dieser Leinwand genommen haben; `edges` zeichnet die Kanten,
  die sich zeigen.
- Bei Zeile 251: `$D018` zeigt die neue Leinwand; die andere ist die nächste.
- `a` und `b` wachsen um 2 und 3 pro Bild: Der Würfel taumelt, und nach 256 Bildern ist er, wo er begann. Ein `u8` geht
  bei 256 herum, wie die Winkel.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| Linien und Löschen | dem Assembler des SDK (`c64-fx`, `asm/lines.s`) | ein paar Dutzend Zyklen pro Punkt |
| Drehen und Projizieren | dem Assembler des SDK, mit Tabellen von Quadraten | der 6502 kann nicht multiplizieren |
| welche Kanten sich zeigen | dem Assembler des SDK (`facing`), dann Rust, aus einer Tabelle vom Übersetzen | ein Nachschlagen pro Bild |
| die Winkel, das Tauschen der Leinwände | Rust | einmal pro Bild |

Nach dem Beispiel `vectors` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/lines.md`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `mem::prepare!(mem::Config::Io)` | die ROMs weg, die Chips da: RAM bei `$A000` |
| `fx::Lines::new(set, columns, rows)` | eine Leinwand aus Zeichen in einem Zeichensatz |
| `canvas.show(screen, row, column)` | ihre Codes in den Bildschirm |
| `canvas.clear()` | löscht das Rechteck, das die letzten Linien genommen haben |
| `canvas.edges(&points, &edges)` | zeichnet Linien zwischen Punkten |
| `fx::Matrix::turn(x, y, z)` | eine Drehung aus drei Winkeln |
| `fx::Projection::new(distance, middle)`, `VIEW.project(&turn, &points, &mut out)` | Ecken gedreht und in Perspektive |
| `fx::facing(&points, &faces)` | welche Flächen zum Auge schauen, ein Bit für jede |
| `mem::fill(address, len, value)` | der Bildschirm und das Farb-RAM |
| `VideoLayout::text(screen, set).apply()` | Bank des VIC, der Bildschirm und der erste Satz |
| `vic::MEMORY`, `MemoryPointers::new(screen, set)` | `$D018`: welche Leinwand der VIC zeigt |
| `vic::wait_line(line)` | wartet, bis der Strahl diese Zeile erreicht |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$8400`–`$87E7` | der Bildschirm |
| `$8800`–`$8E1F` | Leinwand A: 196 Zeichen |
| `$A000`–`$A61F` | Leinwand B, wo das BASIC-ROM war |

## Probier das

- **Ein anderer Körper**: Eine Pyramide hat 5 Ecken, 8 Kanten und 5 Flächen. Ändere `CUBE`, `EDGES`, `FACES` und `SIDES`.
- **Ein Drahtgitter**: alle 12 Kanten statt `shown(&points)`, und langsamer.
- **Stärkere Perspektive**: das Auge näher, `fx::Projection::new(120, [56, 56])`. Halte die Ecken auf der Leinwand.

# Rotozoomer

Ein gekacheltes Muster dreht sich, kommt näher und entfernt sich wieder, über 18 Zeilen des Bildschirms, 25 Bilder in
der Sekunde.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie Drehen und Skalieren eines Bildes zu zwei Additionen pro Zelle wird; warum Positionen Bytes
in Sechzehnteln eines Texels sind; wie eine Routine, die das SDK schreibt, 720 Zellen zeichnet; und wie zwei
Bildschirme im Wechsel ein Bild länger dauern lassen, als der VIC braucht, um eines zu zeigen.

## Wie es funktioniert

Das Muster ist eine Kachel aus 16 × 16 Texeln. Für jede Zelle des Bildschirms geht der Rotozoomer schräg durch die
Kachel: ein Schritt `(du, dv)` von Zelle zu Zelle entlang einer Zeile, ein Schritt im rechten Winkel dazu, `(-dv, du)`,
von Zeile zu Zeile. Die Größe des Schritts ist der Zoom: Kleine Schritte zeigen die Kachel groß, große Schritte zeigen
sie klein, wiederholt.

![Die Kachel mit den Punkten, die die Zellen um die Mitte lesen, das Bild daraus, und drei weitere Bilder der Schleife](pictures/de/walk.svg)

Eine Position ist ein Byte: Die oberen 4 Bits sind das Texel, die unteren 4 Bits Sechzehntel davon. Ein Byte geht bei
256 herum wie die Kachel bei 16 Texeln, also wiederholen sich die Kacheln in jede Richtung ohne einen einzigen
Vergleich.

`fx::Rotozoomer` schreibt am Anfang eine Routine für seinen Bereich, mit der Adresse jeder Zelle eingebaut: 33 Zyklen
pro Zelle. Am Anfang jedes Bilds rechnet es die Schritte für Winkel und Zoom in Assembler aus, mit einer Tabelle von
Quadraten statt Multiplikationen. Ein Texel ist ein Zeichen: 4 Zeichen in voller Farbe im Multicolor-Modus.

## Zeiten

Ein Bild aus 40 × 18 Zellen braucht etwa 30.000 Zyklen, mehr als ein Bild hat. Deshalb gibt es zwei Bildschirme, und das
Programm zeichnet in den, den der VIC nicht zeigt:

```text
          ░░░ Hauptprogramm: das nächste Bild in den verborgenen Bildschirm (etwa anderthalb Bilder)
Zeile 251 ─── unter dem Bildschirm: ihn zeigen ($D018), der andere wird verborgen
```

![Der Code einer Zelle, ein Zeitstrahl von vier Bildern mit den zwei Bildschirmen, und die Bank des VIC mit den Routinen](pictures/de/buffers.svg)

Die Schleife brauchte höchstens 29.692 Zyklen auf PAL und 30.208 auf den alten NTSC-Maschinen: je zwei Bilder, 25 Bilder
in der Sekunde auf PAL und 30 auf NTSC, mit mehr als 3.000 Zyklen übrig.

## Das Programm, Stück für Stück

```rust
const SCREENS: [u16; 2] = [0x8000, 0x8400];
const CHARSET: u16 = 0x8800;
const AREAS: [u16; 2] = [0xA000, 0xB000];
const ROW: u16 = 3;
const ROWS: u8 = 18;
```

- Zwei Bildschirme und der Zeichensatz in der Bank `$8000` bis `$BFFF` des VIC.
- Die zwei Routinen bei `$A000` und `$B000`, je 4 KB, wo das BASIC-ROM war: `mem::prepare!(mem::Config::Io)` schaltet es
  aus.
- Zeilen 3 bis 20: 18 Zeilen zu 40 Zellen, 720 Zellen.

```rust
static TILE: [u8; 256] = {
    // ...
        let (du, dv) = (2 * u - 15, 2 * v - 15);
        let d = du * du + dv * dv;
        t[i] = if d >= 14 * 14 && d < 19 * 19 { 3 } else if ((u >> 2) ^ (v >> 2)) & 1 == 0 { 1 } else { 2 };
    // ...
};
```

- Die Kachel, beim Übersetzen berechnet: Texel `(u, v)` bei `16 v + u`.
- `(du, dv)` ist der doppelte Weg von der Mitte der Kachel, 7,5: ganze Zahlen, und `d` ist sein Quadrat. Zwischen 14²
  und 19², 7 bis 9,5 Texel von der Mitte, der Ring: 3, Weiß.
- Sonst ein Schachbrett aus 4 × 4 Texeln: `(u >> 2) ^ (v >> 2)` wechselt alle 4 Texel; 1 Blau, 2 Hellblau.

```rust
for (code, byte) in [0x00u8, 0x55, 0xAA, 0xFF].into_iter().enumerate() {
    mem::fill(CHARSET + 8 * code as u16, 8, byte);
}
```

Vier Zeichen, jedes ein voller Block: In Multicolor ist `$55` gleich `01 01 01 01`, vier Punkte der Farbe 1. So sind die
Werte 0 bis 3 der Textur Bildschirmcodes und Farben zugleich.

```rust
let mut r = fx::Rotozoomer::new(SCREENS[k] + 40 * ROW, 40, ROWS, mem::Region { start: AREAS[k], len: 0x1000 });
r.texture().copy_from_slice(&TILE);
```

Ein Rotozoomer für jeden Bildschirm, ab Zeile 3: 40 × 18 Zellen. `new` schreibt die Routine in seinen Bereich;
`texture()` ist die Kachel, die er liest.

```rust
let step = SINE[angle.wrapping_mul(2) as usize] / 16 + 3;
rotos[hidden].draw(angle, step, angle, 0x80);
vic::wait_line(251);
vic::MEMORY.write(MemoryPointers::new(SCREENS[hidden] - 0x8000, CHARSET - 0x8000));
hidden ^= 1;
angle = angle.wrapping_add(3);
```

- `step`: 3 bis 18 Sechzehntel eines Texels pro Zelle, zweimal in einer Drehung. Bei 3 ist eine Kachel 85 Zellen
  breit, bei 18 nur 14.
- `draw(angle, step, u, v)`: gedreht um `angle` (256 für eine Drehung), die mittlere Zelle bei `u = angle`, `v = 128`:
  Der Boden gleitet, während er sich dreht.
- Bei Zeile 251, unter dem Bildschirm: `$D018` zeigt den neuen Bildschirm. Die Adressen des VIC zählen ab seiner Bank,
  `$8000`.
- `hidden ^= 1`: Der andere Bildschirm ist der nächste. `angle` wächst um 3 pro Bild: eine Drehung in 85 Bildern, etwa
  3,4 Sekunden.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| die Zellen | einer Routine, die das SDK am Anfang schreibt, eine für jeden Bildschirm | keine Schleife: 33 Zyklen pro Zelle |
| die Schritte für Winkel und Zoom | dem Assembler des SDK | 2.700 Zyklen in Rust, etwa 1.050 in Assembler |
| die Kachel, der Winkel, das Tauschen der Bildschirme | Rust | einmal pro Bild |

Nach dem Beispiel `rotozoomer` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/rotozoomer.md`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `mem::prepare!(mem::Config::Io)` | die ROMs weg, die Chips da: RAM bei `$A000` |
| `fx::Rotozoomer::new(target, columns, rows, area)` | schreibt die Routine für die Zellen |
| `r.texture()` | die 256 Texel, zum Füllen |
| `r.draw(angle, step, u, v)` | alle Zellen, gedreht und skaliert |
| `fx::sine(middle, amplitude)` | die Welle des Zooms |
| `mem::fill(address, len, value)` | die Zeichen, die Bildschirme, das Farb-RAM |
| `VideoLayout::text(screen, set).apply()` | Bank des VIC, der erste Bildschirm und die Zeichen |
| `vic::MEMORY`, `MemoryPointers::new(screen, set)` | `$D018`: welchen Bildschirm der VIC zeigt |
| `vic::BACKGROUND1`, `vic::BACKGROUND2`, `Control2::MULTICOLOR` | die Farben des Multicolor-Modus, und der Modus |
| `vic::wait_line(line)` | wartet, bis der Strahl diese Zeile erreicht |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$8000`–`$83E7` | Bildschirm A |
| `$8400`–`$87E7` | Bildschirm B |
| `$8800`–`$881F` | die 4 Zeichen |
| `$A000`–`$AFFF` | die Routine und die Tabellen für Bildschirm A |
| `$B000`–`$BFFF` | dasselbe für Bildschirm B |

## Probier das

- **Deine eigene Kachel**: 256 Werte von 0 bis 3 in `TILE`, ein Buchstabe oder ein Gesicht.
- **Schneller**: weniger Zeilen (`ROWS`): Mit 12 Zeilen läuft es mit 50 Bildern in der Sekunde.
- **Ein Boden, über den du fliegst**: Das dritte und vierte Argument von `draw` bewegen die Kachel unter dem Bildschirm.

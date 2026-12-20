# Tech-Tech

Ein großes Logo weht wie eine Fahne im Wind: Jede seiner 64 Zeilen gleitet für sich zur Seite, 50-mal in der
Sekunde, und kein Byte des Bildschirms bewegt sich.

![Was es zeigt](picture.png)

**Was du hier lernst:** wann der VIC Codes liest und wann Punkte; wie sieben Zeichensätze und das feine Scrollen
jede Zeile eines Logos an ihren eigenen Platz stellen, während der Bildschirm bleibt, wie er ist; warum beide
Schreibzugriffe vor Zyklus 15 kommen müssen; und wie eine Welle, in jedem Bild neu abgetastet, durch das Logo läuft.

## Wie es funktioniert

Der VIC liest die Zeichen einer Textzeile einmal, in ihrer ersten Rasterzeile, aber die **Punkte** jedes Zeichens in
jeder Zeile, aus dem Zeichensatz, den `$D018` in diesem Moment nennt. `fx::TechTech` schreibt das Logo in 7
Zeichensätze, jeden 8 Punkte weiter rechts. Wähl den Satz für eine Zeile, und die Zeile rückt um 8 Punkte; nimm das
feine Scrollen (`$D016`) dazu, und sie rückt um einzelne Punkte: 0 bis 55 Punkte, jede Zeile für sich.

![Zeile 3 des Logos: die Codes des Bildschirms, dieselben Codes in den sieben Sätzen, eine Zeile bei Platz 21, und die zwei Schreibzugriffe in einer Bad Line](pictures/de/sets.svg)

Das Logo ist „C64“ in den eigenen Buchstaben des C64, jeder ihrer Punkte ein Zeichen: ein Ball. Die Sätze und der
Bildschirm füllen die letzte Bank des VIC, `$C000` bis `$FFFF`, deshalb beginnt der Stack des Programms darunter, und
das KERNAL ist ausgeschaltet.

![Das Logo, wie das Band es zeigt, jede Zeile an ihrem Platz, schwingend](pictures/de/wave.svg)

## Zeiten

```text
Zeile 102 ─── der Interrupt, 13 Zeilen früher: Wo sind die Bad Lines?
Zeile 115 ▓▓▓ das Band, 64 Zeilen: in jeder Zeile $D016 in Zyklus 2 und $D018 in Zyklus 10, 22 Zyklen pro Zeile
Zeile 179 ─── wieder der alte Satz und das alte Scrollen
          ░░░ Hauptprogramm: die 64 Stellen des nächsten Bilds
```

Beide Schreibzugriffe müssen kommen, bevor der VIC die ersten Punkte der Zeile liest, in Zyklus 15. In einer Bad Line
ist das gerade noch rechtzeitig: Ab Zyklus 11 hat der VIC den Prozessor.

Von Zeile 102 bis zum Ende des Bands gehört der Prozessor der Routine: 77 der 312 Zeilen. `tech.set` füllt die
Tabelle der Routine für das nächste Bild, 33 Zyklen pro Zeile, und wartet auf das Band: einmal pro Bild.

## Das Programm, Stück für Stück

```rust
c64::main!(start, stack_top = 0xC000);
mem::prepare!(mem::Config::Io);
```

- Die Sätze und der Bildschirm nehmen ganz `$C000` bis `$FFFF`: Der Stack muss darunter beginnen.
- `Config::Io`: das KERNAL aus, also ist das RAM darunter bei `$E000` bis `$FFFF` frei für drei der Sätze und den
  Bildschirm. Der VIC sieht auch bei `$D000` bis `$DFFF` RAM, unter den Chips.

```rust
const SETS: [u16; 7] = [0xC000, 0xC800, 0xD000, 0xD800, 0xE000, 0xE800, 0xF000];
const SCREEN: u16 = 0xF800;
static WAVE: [u8; 256] = fx::sine(28, 27);
```

- 7 Sätze reichen 7 × 8 = 56 Punkte weit: Plätze 0 bis 55. `fx::sine(28, 27)` bleibt zwischen 1 und 55.
- `ROW = 8` und `LINES = 64`: Die 8 Zeilen Bälle des Logos sind die Textzeilen 8 bis 15, Rasterzeilen 115 bis 178.

```rust
static FONT: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0x3C, 0x7E, 0xFF, 0xFF, 0xFF, 0xFF, 0x7E, 0x3C];
```

Zwei Zeichen von 8 Bytes: 0 ist leer, 1 ein Ball (`$3C` ist `..####..`, `$7E` ist `.######.`, `$FF` ist `########`).

```rust
mem::copy_char_rom(mem::CharSet::UpperGraphics, 0x8000);
let mut logo = [0u8; 8 * 24];
for (l, code) in [3u16, 54, 52].into_iter().enumerate() {
    for r in 0..8 {
        let dots = mem::ram_read(0x8000 + 8 * code + r as u16);
        for b in 0..8 {
            logo[24 * r + 8 * l + b] = dots >> (7 - b) & 1;
        }
    }
}
```

Die Buchstaben C, 6 und 4 des C64 (Bildschirmcodes 3, 54 und 52) aus einer Kopie des Zeichen-ROMs: Jeder ihrer 8 × 8
Punkte wird ein Code des Logos, 1 für einen Ball, 0 für nichts. Das Logo ist 24 Codes breit und 8 hoch.

```rust
let mut tech = fx::TechTech::new(&SETS, SCREEN);
mem::fill(SCREEN, 1000, 0);
tech.show(&FONT, &logo, 24, ROW, 5);
```

- `show` zeichnet das Logo in jeden Satz, von Satz zu Satz ein Zeichen weiter rechts, und gibt jeder Zeile des
  Bildschirms ihre eigenen Codes: 24 + 6 = 30 pro Zeile, von Spalte 5 bis 34, Codes 1 bis 240 für die 8 Zeilen.
- Code 0 ist in jedem Satz leer, also bleibt der Rest des Bildschirms schwarz.

```rust
for r in 0..8u16 {
    mem::fill(0xD800 + 40 * (ROW as u16 + r), 40, RAINBOW[r as usize] as u8);
}
```

Eine Farbe für jede Zeile Bälle im Farb-RAM. Die Farben bleiben, wo sie sind, während die Punkte wandern.

```rust
loop {
    fx::sample(&WAVE, angle, 2, &mut places);
    tech.set(&places);
    angle = angle.wrapping_add(2);
}
```

- `fx::sample(&WAVE, angle, 2, &mut places)`: `places[l] = WAVE[angle + 2l]`, jeder zweite Schritt für die 64 Zeilen:
  eine halbe Welle über das Logo.
- `tech.set`: die 64 Plätze in die andere Tabelle der Routine; es wartet, bis das Band die letzten genommen hat.
- `angle` wächst um 2 pro Bild: Zeile `l` tut, was Zeile 0 vor `l` Bildern tat, und die Welle läuft durch das Logo nach
  unten. Nach 128 Bildern ist sie herum. Ein `u8` geht bei 256 herum, wie die Tabelle.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| Satz und Scrollen in jeder Zeile | dem Assembler des SDK (`c64-fx`, `asm/techtech.s`) | zwei Schreibzugriffe vor Zyklus 15 jeder Zeile |
| die 64 Stellen in die Tabelle der Routine | dem Assembler des SDK | 33 Zyklen pro Zeile statt 100 in Rust |
| die Welle | Rust und `fx::sample` | einmal pro Bild |

Nach dem Beispiel `tech_tech` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/techtech.md`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `c64::main!(start, stack_top = 0xC000)` | der Start des Programms, mit dem Stack unter der Bank des VIC |
| `mem::prepare!(mem::Config::Io)` | die ROMs weg, die Chips da: RAM unter dem KERNAL |
| `fx::tech_tech(line, lines)` | der Rastereintrag: Satz und Scrollen in jeder Zeile des Bands |
| `Copper::new`, `LIST.start()` | die Rastertabelle, beim Übersetzen geprüft, und gestartet |
| `fx::TechTech::new(&sets, screen)` | das Tech-Tech mit seinen Sätzen und seinem Bildschirm |
| `tech.show(&font, &logo, width, row, column)` | das Logo in die Sätze, seine Codes in den Bildschirm |
| `tech.set(&places)` | die Plätze des nächsten Bilds; wartet auf das Band |
| `fx::sine(middle, amplitude)`, `fx::sample(&table, angle, step, &mut out)` | die Welle, und 64 Werte daraus |
| `mem::copy_char_rom(set, to)`, `mem::ram_read(address)` | eine Kopie der Buchstaben des C64, und ein Byte daraus |
| `mem::fill(address, len, value)` | der Bildschirm und das Farb-RAM |
| `VideoLayout::text(screen, set).apply()` | Bank, Bildschirm und Satz des VIC außerhalb des Bands |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$8000`–`$87FF` | eine Kopie der Buchstaben des C64, einmal gelesen |
| `$C000`–`$F7FF` | die 7 Zeichensätze, je 2 KB; das Logo nimmt 1.928 Bytes von jedem |
| `$F800`–`$FBE7` | der Bildschirm |

## Probier das

- **Eine ganze Welle**: `angle, 4` statt `angle, 2`: Das Logo dreht sich zur Kursivschrift. Mit 1 biegt es sich wie
  ein Schilfrohr.
- **Weniger Sätze**: 4 Sätze reichen 32 Punkte weit. Mach die Welle auch kleiner: `fx::sine(16, 15)`.
- **Sprites über dem Logo**: Jedes nimmt 2 Zyklen der Zeilen, in denen es ist. Die Routine misst und wartet weniger,
  aber halte sie aus den ersten Zeilen des Bands heraus.

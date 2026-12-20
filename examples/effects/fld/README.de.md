# Flexible Zeilenabstände

Ein Logo hüpft, und kein Byte davon bewegt sich im Speicher: Der VIC bekommt gesagt, seine Textzeilen
später zu beginnen.

![Was es zeigt](picture.png)

**Was du hier lernst:** wann der VIC eine Textzeile beginnt (die Bad Line), wie das Ändern des vertikalen
Scrollens in jeder Zeile das verhindert und eine Lücke lässt, wie zwei Lücken einen Teil des Bildschirms
verschieben und den Rest an seinem Platz halten, und warum das Scrollen für das nächste Bild
zurückgestellt werden muss.

## Wie es funktioniert

Der VIC beginnt eine neue Textzeile in einer Rasterzeile, deren unterste 3 Bits gleich dem feinen
vertikalen Scrollen sind (`$D011`, Bits 0 bis 2). Ändere das Scrollen in jeder Zeile, bevor das passiert,
und der VIC beginnt überhaupt keine Textzeile: Er zeichnet leere Zeilen, eine **Lücke**, und alle Zeilen
darunter kommen später.

![Zwölf Zeilen um Zeile 51: ohne FLD beginnt eine Textzeile bei 51 und 59; mit einer Lücke von 6 Zeilen erst bei 57](pictures/de/lines.svg)

Zwei Lücken: eine über dem Logo, 0 bis 40 Zeilen, und eine darunter, 40 Zeilen weniger die erste. Zusammen
sind sie immer 40 Zeilen, also beginnen die Textzeilen unter dem Logo dort, wo sie in diesem Programm
immer beginnen, 40 Zeilen tiefer als ohne die Lücken. Nach den Lücken ist das Scrollen für den Rest des
Bildes falsch; ein Eintrag bei Zeile 258 stellt es wieder auf 3.

![Das Bild mit dem hüpfenden Logo: Lücke 1 darüber, Lücke 2 darunter, die Zeilen darunter an ihrem Platz](pictures/de/gaps.svg)

## Das Programm, Stück für Stück

```rust
static LOGO: [&str; 5] = [
    "#### #   #  #### #####",
    "#  # #   # #       #  ",
    "#### #   #  ###    #  ",
    "# #  #   #     #   #  ",
    "#  #  ###  ####    #  ",
];
```

Die Buchstaben R, U, S und T, als Text gezeichnet: Jedes `#` wird ein volles Kästchen auf dem Bildschirm,
in den Zeilen 0 bis 4.

```rust
const GAPS: u8 = 40;
const ROW_0: u16 = 51;
const LOGO_LINES: u16 = 40;
```

- `GAPS`: beide Lücken zusammen, 40 Zeilen.
- `ROW_0`: die Rasterzeile, in der Textzeile 0 beginnt, mit dem üblichen vertikalen Scrollen von 3.
- `LOGO_LINES`: die Höhe des Logos, 5 Textzeilen zu 8 Rasterzeilen.

```rust
static HEIGHT: [u8; 32] = [0, 0, 1, 3, 5, 8, 11, 15, 19, 23, 28, 33, 38, 40, 38, 33, 28, 23, 19, 15, 11, 8, 5, 3, 1, 0, 0, 0, 0, 0, 0, 0];
```

Die Lücke über dem Logo in 32 Bildern: Sie fällt immer schneller (1, 2, 2, 3, 3, 4 ... Zeilen mehr je
Bild), prallt bei 40 ab und steigt immer langsamer, dann ruht sie 7 Bilder lang.

```rust
static LIST: Copper<3> = Copper::new([
    fx::fld(ROW_0, 0),
    fx::fld(ROW_0 + LOGO_LINES, GAPS),
    copper::scroll_y(258, 3),
]);
```

- `fx::fld(line, lines)`: eine Lücke von `lines` Zeilen ab `line`. 0 Zeilen tut nichts: die erste Lücke am
  Anfang.
- Die zweite Lücke beginnt unter dem Logo und ist 40 Zeilen groß.
- `copper::scroll_y(258, 3)`: unter dem Bild das vertikale Scrollen wieder auf 3, für das nächste.

```rust
for (row, (text, color)) in LOGO.iter().zip(LOGO_COLORS).enumerate() {
    for (column, c) in text.bytes().enumerate() {
        if c == b'#' {
            let place = screen::cell(9 + column as u8, row as u8);
            mem::ram_write(0x0400 + place, 160);
            color_ram::write(place, color);
        }
    }
}
```

- `zip` stellt jede Zeile Text neben ihre Farbe; `enumerate` zählt die Zeilen.
- `text.bytes()`: die Zeichen der Zeile als Bytes; `enumerate` zählt die Spalten.
- `160` ist ein volles Kästchen, ab Spalte 9: Das Logo ist 22 breit und steht in der Mitte.

```rust
let mut time = 0usize;
loop {
    vic::wait_line(251);
    time = (time + 1) % HEIGHT.len();
    let gap = HEIGHT[time];
    LIST.set(0, fx::fld(ROW_0, gap));
    LIST.set(1, fx::fld(ROW_0 + gap as u16 + LOGO_LINES, GAPS - gap));
}
```

- Unter dem Bild die Lücken des nächsten Bildes.
- `time` zählt 0 bis 31 und wieder von vorn; `% HEIGHT.len()` hält es in der Tabelle. (Endlos
  weiterzuzählen ginge schief: Auf dem C64 hat ein `usize` 16 Bits, und nach 22 Minuten hielte `time + 1`
  das Programm an.)
- Die erste Lücke ist `gap` Zeilen groß; das Logo beginnt `gap` Zeilen später, ebenso sein Ende, wo die
  zweite Lücke beginnt, `40 - gap` Zeilen.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| das Scrollen in jeder Zeile einer Lücke | Assembler des SDK (`c64-fx`, `asm/fld.s`) | jeder Schreibzugriff muss vor dem Vergleich des VIC kommen, in jeder Zeile |
| wie groß die Lücken sind | Rust | einmal pro Bild |

FLD braucht keinen exakten Zyklus: Irgendwo in der Zeile vor dem Vergleich des VIC reicht. Sprites stören
nicht.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `fx::fld(line, lines)` | ein Eintrag: eine Lücke von `lines` leeren Zeilen ab `line` |
| `copper::scroll_y(line, value)` | ein Eintrag: das vertikale Scrollen ab dieser Zeile |
| `Copper::new`, `start`, `set` | die Liste der Änderungen, siehe das Beispiel *bars* |
| `vic::wait_line` | wartet, bis der VIC eine bestimmte Zeile zeichnet |
| `screen::cell`, `mem::ram_write`, `color_ram::write` | die Kästchen des Logos |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$D011` Bits 0–2 | das vertikale Scrollen: wo der VIC seine Textzeilen beginnt |
| `$0400`–`$04DB` | die Zeilen 0 bis 4 des Bildschirms: das Logo, nie bewegt |
| `$3FFF` | dieses Byte zeigt der VIC in einer Lücke, als Muster schwarzer Punkte: auf Schwarz sieht sie niemand (`fx::clean_gaps` macht es 0) |

## Probier das

- **Eine Lücke**: Nimm die zweite heraus (`Copper<2>`, und das `set(1, …)` und den Index von `scroll_y`):
  Der Text darunter hüpft mit dem Logo.
- **Line Crunch**: `fx::line_crunch` ist das Gegenteil, Textzeilen auf je eine Rasterzeile gequetscht, und
  der Bildschirm rückt nach oben.
- **Ein jedes Mal niedrigerer Sprung**, wie bei einem Ball: ein längeres `HEIGHT` mit kleineren Sprüngen.
- **Eine Lücke mitten im Text**: Leg das Logo in die Zeilen 10 bis 14 und seine Lücken mit ihm.

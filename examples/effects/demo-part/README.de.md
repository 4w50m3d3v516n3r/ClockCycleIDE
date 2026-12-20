# Ein Demo-Teil

Musik aus dem Tracker, zwei Rasterbalken, die gegeneinander schwingen, ein Logo, dessen Farben laufen, und ein
Scroller unten: alles auf einmal, 50-mal in der Sekunde. So kommen die Effekte der anderen
Beispiele zusammen.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie sich mehrere Effekte ein Bild teilen, wie eine Copper-Liste Balken und feines
Scrollen zusammen hält, warum ihre Einträge Platz zwischen sich brauchen und wie ein Stück aus dem Tracker
neben allem spielt.

## Wie es funktioniert

Drei Dinge teilen sich jedes Bild:

- **Die Musik** läuft im Hintergrund-Interrupt des SDK, 50-mal in der Sekunde, neben der Rasterliste.
- **Die Copper-Liste**: zwei Balken, und das feine Scrollen für die Zeile des Scrollers, an und aus.
- **Das Hauptprogramm**, einmal pro Bild unter dem Scroller: die neuen Zeilen der Balken, die nächsten Punkte
  des Scrollers, und die Farben des Logos, jedes zweite Bild eine Spalte weiter.

![Das ganze Bild: das Logo, die zwei schwingenden Balken, der Scroller und die Zeile, in der das Hauptprogramm arbeitet](pictures/de/frame.svg)

Die Balken bewegen sich gegeneinander, aber sie kreuzen sich nie: Der Copper braucht 10 Zeilen vor einem
Balken. Also schwingt der Goldbalken in der oberen Hälfte (Zeile 110 bis 146), der Meerbalken in der unteren
(205 hinauf bis 169).

![Die Zeilen 100 bis 250 in allen 64 Bildern des Schwingens: Die Balken kommen sich bis auf 10 Zeilen nah](pictures/de/swing.svg)

## Zeiten

```text
Zeile  67 ─── das Logo, Textzeilen 2 bis 6: Farben aus dem Farb-RAM
Zeile 110 ═══ Goldbalken, + 0 bis 36
Zeile 205 ═══ Meerbalken, − 0 bis 36
Zeile 233 ─── $D016: das feine Scrollen des Scrollers
Zeile 235 ─── Textzeile 23: der Scroller
Zeile 245 ─── $D016: 0
Zeile 251 ─── das Hauptprogramm: nächste Zeilen, nächste Punkte, die Farben des Logos (63 Blöcke)
          ─── die Musik: einmal pro Bild, in ihrem Interrupt
```

Das Hauptprogramm hat Zeit, bis Zeile 251 wiederkommt: Braucht es länger, verpasst die Schleife ein Bild, und
Balken, Logo und Scroller ruckeln. In VICE gemessen, mit den Interrupts, die dazwischenkommen, braucht eine Runde
186 bis 213 der 312 Zeilen. Die erste Fassung gab allen 160 Zellen der 32 × 5 des Logos ihre Farbe: Das brauchte
fast ein ganzes Bild, und in jedem vierten, in dem der Scroller seine Zeile um ein ganzes Zeichen schiebt, mehr.
Die Schleife verpasste eines von vier Bildern.

## Das Programm, Stück für Stück

```rust
const ROW: u8 = 23;
const ROW_LINE: u16 = 51 + ROW as u16 * 8;
const GOLD_TOP: u16 = 110;
const SEA_BOTTOM: u16 = 205;
```

- Der Scroller in Textzeile 23, Rasterzeilen 235 bis 242, wie im Beispiel *scroller*.
- `GOLD_TOP` und `SEA_BOTTOM`: wo die Balken beginnen, wenn sie am weitesten auseinander sind.

```rust
static SWING: [u8; 64] = [
    0, 0, 0, 1, 1, 2, 3, 4, 5, 7, 8, 10, 11, 13, 14, 16, 18, 20, 22, 23, 25, 26, 28, 29, 31, 32, 33, 34, 35, 35, 36, 36,
    36, 36, 36, 35, 35, 34, 33, 32, 31, 29, 28, 26, 25, 23, 22, 20, 18, 16, 14, 13, 11, 10, 8, 7, 5, 4, 3, 2, 1, 1, 0, 0,
];
```

0 bis 36 Zeilen und zurück, langsam an beiden Enden. 36 ist das Meiste: Der Goldbalken endet dann bei Zeile
158, der Meerbalken beginnt bei 169, 10 Zeilen dazwischen. Mit 37 wären es 8, und `LIST.set` hielte das
Programm an.

```rust
static LIST: Copper<4> = Copper::new([
    copper::bar(GOLD_TOP, &GOLD),
    copper::bar(SEA_BOTTOM, &SEA),
    copper::scroll_x(ROW_LINE - 2, 7),
    copper::scroll_x(ROW_LINE + 10, 0),
]);
```

- `copper::bar(line, &colors)`: ein Balken über das ganze Bild, eine Farbe für jede Zeile. `GOLD` und `SEA`
  haben je 13. Der Prozessor kann nichts anderes tun, während ein Balken gezeichnet wird.
- Die zwei `scroll_x`-Einträge geben Textzeile 23 ihr eigenes feines Scrollen, wie im Beispiel *scroller*.
- Die Einträge in der Reihenfolge ihrer Zeilen: `Copper::new` prüft das, während das Programm übersetzt wird.

```rust
static CELLS: [(u8, u16); BLOCKS] = {
    let mut cells = [(0u8, 0u16); BLOCKS];
    let (mut i, mut row) = (0, 0);
    while row < LOGO.len() {
        let text = LOGO[row].as_bytes();
        let mut column = 0;
        while column < text.len() {
            if text[column] == b'#' {
                cells[i] = (column as u8, screen::cell(4 + column as u8, 2 + row as u8));
                i += 1;
            }
            column += 1;
        }
        row += 1;
    }
    cells
};
```

Die Blöcke des Logos, beim Übersetzen gemacht: jedes `#` von `LOGO` mit seiner Spalte im Logo (0 bis 31) und seiner
Zelle auf dem Bildschirm (Zeilen 2 bis 6, ab Spalte 4). `BLOCKS` zählt sie auf dieselbe Weise: 63. Nur sie brauchen
eine Farbe: Auf einem Leerzeichen zeigt sich keine. `LOGO` ist eine `const`, damit der Compiler es hier lesen kann.

```rust
for &(_, cell) in CELLS.iter() {
    mem::ram_write(0x0400 + cell, 160);
    color_ram::write(cell, LightGray);
}
for column in 0..40u8 {
    color_ram::write(screen::cell(column, ROW), if column < 3 || column > 36 { DarkGray } else { White });
}
let mut scroller = screen::Scroller::new(TEXT, ROW);
assets::music::TITLE.play();
irq::set_kernal_tick(false);
LIST.start();
```

- Das Logo: ein volles Quadrat (Code 160) auf jedem Block.
- Die Zeile des Scrollers: dunkelgrau in den ersten und letzten 3 Spalten, weiß dazwischen.
- `TITLE.play()`: das Stück `TITLE` aus `assets/music.song.ron`. Es spielt ab jetzt von selbst.
- `irq::set_kernal_tick(false)`: Der 60-Hz-Takt des KERNAL (Tastatur, Uhr) nähme der Schleife Zeit, und nichts
  hier liest die Tastatur.
- `LIST.start()`: Die Copper-Liste läuft ab jetzt in jedem Bild.

```rust
let mut time = 0usize;
loop {
    vic::wait_line(ROW_LINE + 16);
    time = (time + 1) % 64;
    let s = SWING[time] as u16;
    LIST.set(0, copper::bar(GOLD_TOP + s, &GOLD));
    LIST.set(1, copper::bar(SEA_BOTTOM - s, &SEA));
    LIST.set(2, copper::scroll_x(ROW_LINE - 2, scroller.advance(2)));
    for &(column, cell) in CELLS.iter() {
        color_ram::write(cell, RUN[(column as usize + time / 2) % 16]);
    }
}
```

- `wait_line(251)`: unter dem Scroller; alles, was jetzt geändert wird, zählt für das nächste Bild.
- `time` zählt 0 bis 63 und wieder von vorn. (Endlos weiterzuzählen ginge schief: Auf dem C64 hat ein `usize`
  16 Bits, und nach 22 Minuten hielte `time + 1` das Programm an.)
- Der Goldbalken `s` Zeilen hinunter, der Meerbalken `s` Zeilen hinauf, der Scroller 2 Punkte weiter.
- Das Logo: Ein Block in Spalte `c` bekommt Farbe `(c + time / 2) % 16` von `RUN`. Jedes zweite Bild nimmt jede
  Spalte die Farbe, die ihr rechter Nachbar hatte: Die Farben laufen nach links. 63 Bytes Farb-RAM in jedem Bild.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| Balken, feines Scrollen | dem Assembler des SDK | Farben und Scrollen in genauen Zyklen ihrer Zeilen |
| der Musik-Player | Assembler (`c64/cc64-player`, mit dem Song erstellt) | 50-mal in der Sekunde, so kurz wie möglich, in einem Interrupt |
| Bewegen, die Zeichen des Scrollers, die Farben des Logos | Rust | einmal pro Bild, nach Zeile 251 |

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `copper::bar(line, &colors)` | ein Eintrag: ein Balken mit einer Farbe pro Zeile, über das ganze Bild |
| `copper::scroll_x(line, dots)` | ein Eintrag: der Bildschirm ab dieser Zeile um 0 bis 7 Punkte geschoben |
| `Copper::new`, `start`, `set` | die Liste der Änderungen, siehe das Beispiel *bars* |
| `screen::Scroller::new`, `advance` | der Scroller, siehe das Beispiel *scroller* |
| `assets::music::TITLE.play()` | ein Stück aus dem Tracker, erzeugt aus `assets/music.song.ron` |
| `vic::wait_line` | wartet, bis der VIC eine bestimmte Zeile zeichnet |
| `color_ram::write`, `screen::cell`, `mem::ram_write` | das Logo und die Farben |
| `irq::set_kernal_tick(false)` | kein Takt des KERNAL: mehr Zeit für die Schleife |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$0400`–`$07E7` | der Bildschirm: das Logo in den Zeilen 2 bis 6, der Scroller in Zeile 23 |
| `$D800`–`$DBE7` | das Farb-RAM: die laufenden Farben des Logos |
| `$A000` | der Musik-Player mit dem Stück |
| `$D020`, `$D021` | Rahmen und Hintergrund: Die Balken ändern sie Zeile für Zeile |

## Probier das

- **Dein eigenes Stück**: Öffne `assets/music.song.ron` im Tracker.
- **Ein dritter Balken**: Wo ist Platz für ihn? Denk an die 10 Zeilen vor jedem Balken.
- **Ein hüpfendes Logo**: Lass es mit `fx::fld` springen, wie im Beispiel *fld*.
- **Schnellere Farben**: `time` statt `time / 2`, und `RUN` wandert in jedem Bild eine Spalte.
- **Zu viel für ein Bild**: Gib wieder allen 160 Zellen ihre Farbe, mit `for column in 0..32u8` und
  `for row in 2..7u8`, und sieh auf den Scroller: Jedes vierte Bild hält er kurz an.

# Hallo C64

Das erste Programm: Text in Farben, und die beiden Farben, die alles einrahmen, der **Rahmen** und der
**Hintergrund**.

![Was es zeigt](picture.png)

## Warum es funktioniert

Der Textbildschirm des C64 ist Speicher. Ab `$0400` ist jedes der 1000 Bytes eine Stelle auf dem Bildschirm,
Zeile für Zeile, 40 Stellen pro Zeile. Das Byte ist die Nummer eines **Zeichens**, kein Buchstabe: 1 ist `a`,
32 ein Leerzeichen, 160 ein umgedrehtes Leerzeichen, ein volles Quadrat. `println!` macht aus Buchstaben diese
Nummern für dich; für die Quadrate schreibt das Programm die Nummer selbst.

Die Farbe jeder Stelle steht in einem zweiten Speicherblock, dem **Farb-RAM** ab `$D800`, eine Farbe
für jede Stelle. Ein C64 hat 16 Farben, nummeriert von 0 bis 15. Quadrat Nummer 6 ist auch da: blau auf
blauem Hintergrund, das sieht niemand. Deshalb sind die Namen hellblau.

Rahmen und Hintergrund sind Register des **VIC-II**, des Grafikchips des C64, bei `$D020`
und `$D021`. Wer eines schreibt, ändert den ganzen Bildschirm auf einmal.

## Speicher

| Adresse | Was |
|---|---|
| `$0400`–`$07E7` | der Textbildschirm: 1000 Zeichen |
| `$D800`–`$DBE7` | die Farbe jedes Zeichens |
| `$D020`, `$D021` | Rahmen, Hintergrund |

## Das SDK

| Was | Tut |
|---|---|
| `c64::main!(start)` | das Programm beginnt mit `start` |
| `vic::BORDER`, `vic::BACKGROUND0` | die beiden Register; `.write(Color::Blue)` |
| `screen::clear`, `move_to`, `set_text_color`, `print!`, `println!` | Text, wo der Cursor steht |
| `screen::cell(column, row)` | die Nummer einer Stelle, für den Bildschirm und das Farb-RAM |
| `mem::ram_write`, `color_ram::write` | ein Byte in den Bildschirm, eine Farbe ins Farb-RAM |
| `keyboard::wait_key` | wartet auf eine Taste |

## Probier das

- Mach den Hintergrund schwarz: Den Namen welcher Farbe kannst du nicht mehr lesen?
- Gib die Namen in ihrer eigenen Farbe aus statt der Quadrate.
- Lass den Rahmen jede Sekunde von selbst wechseln: `vic::wait_frames(50)` wartet 50 Bilder, eine Sekunde
  auf einem europäischen C64.

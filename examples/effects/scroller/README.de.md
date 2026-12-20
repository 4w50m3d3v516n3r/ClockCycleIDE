# Weicher Scroller

Eine Textzeile gleitet von rechts nach links, ein Punkt in jedem Bild, während der Rest des
Bildschirms stillsteht. Der älteste Effekt der Demoszene.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie der VIC den Bildschirm um einzelne Punkte schiebt, wie eine Copper-Liste einer
Zeile eine eigene Bewegung gibt, wie 7 Punkte feines Scrollen und ein Schritt der Zeichen ein endloses
Gleiten ergeben und warum die Farben nicht mit den Buchstaben wandern.

## Wie es funktioniert

Der VIC kann den ganzen Bildschirm 0 bis 7 Punkte nach rechts schieben (`$D016`, Bits 0 bis 2). Die Zeile
des Scrollers bekommt mit einer Copper-Liste ihren eigenen Wert: zwei Zeilen über ihr wird das feine
Scrollen das des Scrollers, zwei Zeilen unter ihr wieder 0. So bewegt sich nur diese Zeile.

![Das ganze Bild, und die Zeilen um die Zeile des Scrollers größer, mit den zwei Einträgen der Liste](pictures/de/frame.svg)

7, 6, 5 ... 0 Punkte: Dann rücken die Zeichen der Zeile im Speicher eine Stelle nach links, das nächste
Zeichen des Texts kommt rechts herein, und das feine Scrollen beginnt wieder bei 7. Das ist
`Scroller::advance`: Es gibt das feine Scrollen und schiebt die Zeichen, wenn es Zeit ist.

![Zehn Bilder von advance(1): das feine Scrollen, die Zeile, wie man sie sieht, und ihre Zeichen im Speicher](pictures/de/steps.svg)

Die Farben wandern nicht mit den Zeichen: Sie gehören zu den Stellen. Deshalb werden die Buchstaben an
beiden Rändern dunkler.

## Das Programm, Stück für Stück

```rust
const ROW: u8 = 20;
const FIRST_LINE: u16 = 51 + ROW as u16 * 8;
```

Die Zeile des Scrollers und ihre erste Rasterzeile: Textzeile 0 beginnt bei Rasterzeile 51, jede Textzeile
ist 8 Rasterzeilen hoch, also beginnt Textzeile 20 bei Rasterzeile 211. Das Beispiel *bars* erklärt diese
Zahlen mit einer Zeichnung.

```rust
static LIST: Copper<2> = Copper::new([
    copper::scroll_x(FIRST_LINE - 2, 7),
    copper::scroll_x(FIRST_LINE + 10, 0),
]);
```

- `scroll_x(line, dots)`: ab dieser Zeile ist der Bildschirm um `dots` nach rechts geschoben.
- Zeile 209, zwei Zeilen über der Textzeile: der Wert des Scrollers (anfangs 7; die Schleife ändert ihn).
- Zeile 221, zwei Zeilen nach dem Ende der Textzeile (218): wieder 0 für den Rest des Bildes.

```rust
static SHADES: [Color; 8] = [DarkGray, Gray, LightGray, White, White, White, White, White];
for column in 0..40u8 {
    let shade = SHADES[(column.min(39 - column) as usize).min(7)];
    color_ram::write(screen::cell(column, ROW), shade);
}
```

- `column.min(39 - column)`: wie weit eine Spalte vom näheren Rand ist, 0 bis 19.
- `.min(7)`: ab 7 immer der letzte Ton, weiß.
- Die Farben kommen einmal ins Farb-RAM; die Zeichen wandern, die Farben bleiben.

```rust
let mut scroller = screen::Scroller::new(TEXT, ROW);
LIST.start();
```

Der Scroller in Zeile 20, und die Liste, die ab jetzt in jedem Bild läuft.

```rust
loop {
    vic::wait_line(FIRST_LINE + 16);
    let fine = scroller.advance(1);
    LIST.set(0, copper::scroll_x(FIRST_LINE - 2, fine));
}
```

- `wait_line(227)`: Der Strahl ist unter der Zeile; eine Änderung zählt jetzt für das nächste Bild.
- `advance(1)`: einen Punkt weiter. Es zählt das feine Scrollen herunter; unter 0 schiebt es die Zeichen
  (`step`) und beginnt wieder bei 7.
- `LIST.set(0, …)`: der erste Eintrag mit dem neuen Wert.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| `$D016` in den Zeilen der Textzeile | Assembler des SDK | innerhalb einer Zeile; ein paar Zyklen zu spät wären hier in Ordnung, aber der Copper ist ohnehin exakt |
| 39 Zeichen verschieben | Rust (`Scroller::step`), mit der Kopierroutine des SDK | 39 Bytes, einmal in 8 Bildern: keine Eile |
| der Text, das Tempo | Rust | einmal pro Bild |

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `screen::Scroller::new(text, row)` | ein Scroller in einer Zeile; nach dem Ende beginnt der Text von vorn |
| `scroller.advance(dots)` | 1 bis 8 Punkte weiter; gibt das feine Scrollen, schiebt die Zeichen, wenn es Zeit ist |
| `Copper::new`, `start`, `set` | die Liste der Änderungen, siehe das Beispiel *bars* |
| `copper::scroll_x(line, dots)` | ein Eintrag: der Bildschirm ab dieser Zeile um 0 bis 7 Punkte geschoben |
| `vic::wait_line` | wartet, bis der VIC eine bestimmte Zeile zeichnet |
| `color_ram::write`, `screen::cell` | die Farbe eines Platzes |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$D016` Bits 0–2 | das feine Scrollen, 0 bis 7 Punkte |
| `$0400 + 800` bis `$0400 + 839` | Zeile 20 des Bildschirms: die Zeichen, die wandern |
| `$D800 + 800` bis `$D800 + 839` | ihre Farben, die bleiben |

## Probier das

- **Schneller**: `scroller.advance(2)`: doppelt so schnell. Bis 8 geht es.
- **Andere Farben**: Gib `SHADES` Blautöne, oder jeder Spalte der ganzen Zeile eine eigene Farbe.
- **Ein zweiter Scroller** in einer anderen Zeile, andersherum: Er braucht seine eigenen zwei Einträge.
- **In einem Balken**: Leg den Scroller in einen Rasterbalken: `copper::background_bar` hinter seine Zeile.

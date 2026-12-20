# Tastatur und Joystick

Ein Quadrat, das der Joystick in Port 2 bewegt oder die Cursortasten; Feuer oder die Leertaste geben ihm
eine andere Farbe. Was du tippst, erscheint darunter.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie ein Spiel Joystick und Tastatur abfragt, warum es das einmal je Bild tut,
wie Feuer nur einmal je Druck zählt und wie das Quadrat in seinem Feld bleibt.

## Das Feld

Das Quadrat bewegt sich in einem Feld aus den Spalten 1 bis 38 und den Zeilen 5 bis 18. Vier Konstanten
benennen seine Ränder, und alles andere wird daraus berechnet: der Rahmen einen Platz außerhalb, die
Grenzen jedes Schritts.

![Der Bildschirm: der Rahmen, das Feld darin mit seinen vier Konstanten, das Quadrat bei (20, 11) und die Zeile für getippte Buchstaben](pictures/de/field.svg)

## Einmal je Bild

Das Programm läuft in einer Schleife, die auf jedes neue Bild wartet: `vic::wait_frames(1)` kehrt auf
einem europäischen C64 50-mal in der Sekunde zurück, auf einem amerikanischen 60-mal. In jeder Runde
fragt es, was **jetzt** gedrückt ist. So lesen Spiele ihre Steuerung: nicht „sag mir, wenn eine Taste
kommt“, sondern „was ist in diesem Moment unten“. Das Quadrat bewegt sich höchstens einen Platz je Bild:
50 Plätze in der Sekunde, solange der Joystick gehalten wird.

![Eine Runde der Schleife; die fünf Schalter des Joysticks in $DC00; und Feuer, vier Bilder lang gehalten, das nur einmal eine neue Farbe gibt](pictures/de/round.svg)

Der Joystick sind fünf Schalter, gelesen über den Chip **CIA 1** bei `$DC00`: oben, unten, links,
rechts und Feuer. Ein gedrückter Schalter verbindet seine Leitung mit 0 Volt, also liest er sich als
Bit 0; `joystick::port2()` dreht das um und gibt alle fünf auf einmal, als `true` für gedrückt.

**Feuer zählt einmal.** Das Programm merkt sich, was Feuer in der letzten Runde war (`fire_before`), und
reagiert nur, wenn es von oben nach unten wechselt. Ohne das rasten die Farben durch alle 15, solange du
den Knopf hältst, in jedem Bild eine neue.

**Die Tastatur ist eine Warteschlange.** Sie ist eine Matrix aus 8 × 8 Leitungen, ebenfalls an CIA 1.
Das KERNAL sieht sie 60-mal in der Sekunde in seinem Interrupt an und legt jede neue Taste in einen
Puffer für 10. `keyboard::key()` nimmt die nächste heraus, als `Key`: `Key::Left`, `Key::Char('a')` und
so weiter, oder `None`, wenn keine da ist. So geht keine Taste verloren, wenn das Programm einen Moment
beschäftigt ist, anders als beim Joystick, der nur ist, was er gerade ist.

## Das Programm, Stück für Stück

```rust
const SQUARE: u8 = 160;
const EMPTY: u8 = b' ';
const LEFT: u8 = 1;
const RIGHT: u8 = 38;
const TOP: u8 = 5;
const BOTTOM: u8 = 18;
const TYPED_ROW: u8 = 21;
```

- `SQUARE` ist Zeichen 160, ein volles Quadrat (ein reverses Leerzeichen); `EMPTY` ist ein Leerzeichen,
  `b' '` das Byte des Zeichens, 32.
- `LEFT`, `RIGHT`, `TOP`, `BOTTOM`: die erste und letzte Spalte und Zeile, in der das Quadrat sein darf.
- `TYPED_ROW`: die Zeile, in der getippte Buchstaben erscheinen.

```rust
fn put(column: u8, row: u8, code: u8, color: Color) {
    let place = screen::cell(column, row);
    mem::ram_write(SCREEN + place, code);
    color_ram::write(place, color);
}
```

Eine kleine Funktion des Programms selbst: ein Zeichen in einer Farbe an einem Platz. `screen::cell` gibt
die Nummer des Platzes (Zeile × 40 + Spalte), die im Bildschirmspeicher (ab `$0400`) und im Farbspeicher
(ab `$D800`) dieselbe ist. Das Beispiel `hello` erklärt die zwei Speicher mit einer Zeichnung.

```rust
for column in LEFT - 1..=RIGHT + 1 {
    put(column, TOP - 1, SQUARE, Color::DarkGray);
    put(column, BOTTOM + 1, SQUARE, Color::DarkGray);
}
```

Der Rahmen: zwei Reihen grauer Quadrate von Spalte 0 bis 39, über und unter dem Feld. `..=` schließt die
letzte Zahl ein. Eine zweite Schleife zeichnet die beiden Spalten an den Seiten.

```rust
let (mut x, mut y, mut color) = (20u8, 11u8, 7u8);
let mut typed = 0u8;
let mut fire_before = false;
```

- `x`, `y`: der Platz des Quadrats, in der Mitte des Feldes. `color`: die Nummer seiner Farbe, 7 (Gelb).
- `typed`: wie viele Buchstaben bisher getippt wurden.
- `fire_before`: ob Feuer im letzten Bild unten war.

```rust
vic::wait_frames(1);
let stick = joystick::port2();
let (mut left, mut right, mut up, mut down) = (stick.left(), stick.right(), stick.up(), stick.down());
let mut next_color = stick.fire() && !fire_before;
fire_before = stick.fire();
```

- Auf das nächste Bild warten, dann den Joystick einmal lesen und seine vier Richtungen behalten.
- `next_color` ist nur wahr, wenn Feuer jetzt unten ist **und** vorher nicht war: der Moment, in dem es
  gedrückt wurde.

```rust
match keyboard::key() {
    Some(Key::Left) => left = true,
    Some(Key::Right) => right = true,
    Some(Key::Up) => up = true,
    Some(Key::Down) => down = true,
    Some(Key::Char(' ')) => next_color = true,
    Some(Key::Char(c)) if typed < 27 => {
        screen::move_to(12 + typed, TYPED_ROW);
        print!("{c}");
        typed += 1;
    }
    _ => {}
}
```

- `match` vergleicht die Taste mit jeder Zeile, von oben nach unten, und nimmt die erste, die passt.
- Die Cursortasten setzen dieselben Richtungen wie der Joystick; die Leertaste ist Feuer.
- `Some(Key::Char(c)) if typed < 27`: jeder andere Buchstabe, solange Platz ist. Die Spalten 12 bis 38 sind
  27 Plätze; `c` ist der Buchstabe, ausgegeben in Spalte `12 + typed`.
- `_ => {}`: alles andere (keine Taste, eine andere Taste, eine volle Zeile) tut nichts.

```rust
put(x, y, EMPTY, Color::Black);
if left && x > LEFT {
    x -= 1;
}
...
if next_color {
    color = color % 15 + 1;
}
put(x, y, SQUARE, Color::from_nibble(color));
```

- Das Quadrat löschen, den Schritt machen, es wieder zeichnen: So bewegt sich etwas auf einem
  Textbildschirm.
- `x > LEFT`: ein Schritt nach links nur, wenn das Feld dort weitergeht. Ebenso für die anderen drei
  Richtungen. So verlassen `x` und `y` das Feld nie, und `x -= 1` kann nie unter 0 gehen.
- `color % 15 + 1`: die nächste Farbe von 1 bis 15, dann wieder 1. Schwarz (0) bleibt weg: Ein schwarzes
  Quadrat auf schwarzem Hintergrund sieht man nicht.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `vic::wait_frames` | wartet auf das nächste Bild (oder mehrere) |
| `joystick::port2` | der Joystick in Port 2, jetzt: `.up()`, `.down()`, `.left()`, `.right()`, `.fire()` |
| `keyboard::key` | die nächste Taste aus dem Puffer der Tastatur, oder `None` |
| `Key` | was eine Taste ist: `Key::Left`, `Key::Char('a')`, `Key::Return` … |
| `screen::cell`, `mem::ram_write`, `color_ram::write` | ein Zeichen und seine Farbe an einem Platz |
| `screen::move_to`, `print!`, `println!` | Text am Cursor |

Im Editor zeigt die Maus auf einem Namen die Beschreibung des SDK, F12 springt dorthin.
**Hilfe > SDK-Referenz** hat sie alle.

## Speicher

| Adresse | Was |
|---|---|
| `$0400`–`$07E7` | der Textbildschirm; das Quadrat ist Zeichen 160 |
| `$D800`–`$DBE7` | die Farbe jedes Platzes |
| `$DC00`, `$DC01` | CIA 1: der Joystick in Port 2, die Zeilen der Tastatur |
| `$0277`–`$0280`, `$C6` | der Tastaturpuffer des KERNAL und wie viele Tasten darin sind |

## Port 1 oder Port 2

Spiele für einen Spieler nehmen **Port 2**. Port 1 teilt sich seine Leitungen mit der Tastatur: Ein
Joystick dort tippt Buchstaben, und manche Tasten sehen aus wie der Joystick. In VICE ohne echten Joystick
wählst du unter **Einstellungen > Eingabegeräte > Joystick** Tasten des PCs für Port 2.

## Probier das

- **Eine Spur**: Lösche das Quadrat an seinem alten Platz nicht. Wie sieht das Feld nach einer Weile aus?
- **Schneller**: zwei Plätze je Bild. Was muss sich in den vier `if` ändern, damit das Quadrat trotzdem
  drinnen bleibt?
- **Zwei Spieler**: `joystick::port1()` liest den anderen Port. Gib ihm ein zweites Quadrat in einer
  anderen Farbe.
- **Zurück**: `Key::Delete` ist die DEL-Taste des C64. Lass sie den zuletzt getippten Buchstaben
  wegnehmen.
- **Langsamer**: `vic::wait_frames(2)` wartet zwei Bilder. Was ändert sich, und was tut die Tastatur, wenn
  du schnell tippst?

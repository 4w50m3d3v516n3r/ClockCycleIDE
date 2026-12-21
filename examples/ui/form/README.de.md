# Ein Formular

Ein Formular auf dem Schreibtisch, das einen Artikel eines Ladens ändert: seinen Namen, seine Art, seinen Preis, wie
viele auf Lager sind, seit wann der Laden ihn hat und ob er im Angebot ist. Jedes Feld weiß, was man hineintippen
kann, und zwei davon haben eine eigene Regel.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie ein Formular für jede deiner Variablen ein Feld bekommt, warum der Typ der Variablen
entscheidet, was man tippen kann, wie ein Feld eine Regel mit ihrer Meldung bekommt und was das Programm
zurückbekommt.

## Ein Feld für jede Variable

`desk.form(title, fields)` zeichnet das ganze Formular in das Fenster: eine Zeile für jedes Feld mit der Beschriftung
links und dem Kasten rechts, eine Zeile für Meldungen und die Knöpfe „OK“ und „Cancel“. Ein Feld entsteht aus einer
deiner Variablen, und der **Typ** der Variablen entscheidet, wie das Feld aussieht und was man hineintippen kann:

![Das Formular mit seinen sechs Feldern, und zu jedem der Aufruf, der es macht, und was sein Typ erlaubt](pictures/de/fields.svg)

| Die Variable | Das Feld |
|---|---|
| `Text<N>` | Text mit bis zu N Buchstaben, höchstens 80 |
| `u8` bis `u32`, `i8` bis `i32` | eine ganze Zahl, die in den Typ passt: Ziffern, und `-` für `i8` bis `i32` |
| `Money` | eine Zahl wie 349.00, als Cent aufbewahrt |
| `Date` | ein Tag wie 1988-03-01, oder nichts |
| `bool` | ein Kästchen zum Ankreuzen, mit der Leertaste oder einem Klick |

Tasten, die das Feld nicht brauchen kann, zählen nicht: keine Buchstaben in einer Zahl, keine sechste Ziffer in einem
`u16`. Es gibt drei Arten, ein Feld zu machen:

- `ui::field(label, &mut variable)`: so, wie der Typ es erlaubt.
- `ui::checked(label, &mut variable, rule, message)`: und nur, was deine Regel erlaubt.
- `ui::choice(label, &mut number, &names)`: einer von mehreren Namen; die Variable ist die Nummer des Namens, ab 0
  gezählt.

## Sich bewegen

RETURN und die Cursortasten nach oben und unten gehen von Feld zu Feld. Buchstaben ersetzen den alten Text; erst
Cursor nach links ändert nur einen Teil davon. In einer Auswahl gehen die Leertaste und die Cursortasten nach links
und rechts durch die Namen. F1 ist dasselbe wie „OK“. Mit einem Joystick in Port 2 oder einer Maus 1351 in Port 1
klickt man auf Felder und Knöpfe.

## Wenn jemand ein Feld verlässt

Bevor ein Wert in die Variable kommt, stellt das Formular zwei Fragen:

![Drei Schritte: lässt es sich lesen, ist es erlaubt, in die Variable; und was passiert, wenn die Antwort nein ist](pictures/de/check.svg)

1. **Lässt es sich lesen?** Das weiß der Typ: 1200 ist ein `u16`, „12x“ nicht. Wenn nicht, sagt das SDK, was es
   erwartet, hier „A number from 0 to 65535, please.“
2. **Ist es erlaubt?** Das sagt deine Regel. Wenn nicht, liest man deine Meldung.

So oder so steht die Meldung unter den Feldern, und der Cursor bleibt, wo er ist. „OK“ fragt jede Regel noch einmal,
auch die von Feldern, die niemand angefasst hat: Ein leerer Name von Anfang an fällt auch auf.

## Das Programm, Stück für Stück

```rust
const KINDS: [&str; 4] = ["Computer", "Disk drive", "Monitor", "Accessories"];
```

Die Namen für das Feld „Kind“.

```rust
let mut name = Text::<24>::new("Disk drive 1541-II");
let mut kind = 1;
let mut price = Money::new(34900);
let mut pieces = 4u16;
let mut since = Date::new(1988, 3, 1).unwrap_or_default();
let mut offer = true;
```

- Der Artikel, wie er jetzt ist: Das Formular zeigt zuerst diese Werte und ändert sie.
- `Text<24>`: bis zu 24 Buchstaben, ohne den Heap.
- `kind = 1`: der zweite Name, „Disk drive“.
- `Money::new(34900)`: Cent. Das Formular zeigt 349.00.
- `4u16`: Das `u16` macht das Feld „In stock“ zu einer Zahl mit bis zu 5 Ziffern.
- `Date::new` gibt `None` für einen Tag, den es nicht gibt; `unwrap_or_default()` nimmt dann „kein Tag“.

```rust
let ok = desk.form("Change an article", &mut [
    ui::checked("Name", &mut name, |n| !n.is_empty(), "Every article needs a name."),
    ui::choice("Kind", &mut kind, &KINDS),
    ui::field("Price", &mut price),
    ui::checked("In stock", &mut pieces, |n| *n <= 999, "The shelf has room for 999."),
    ui::field("Since", &mut since),
    ui::field("Special offer", &mut offer),
]);
```

- Sechs Felder; bis zu 8 passen. Das Formular wartet, bis man fertig ist, und so lange läuft nur das Formular.
- `|n| !n.is_empty()`: eine Regel. Sie bekommt den neuen Wert und sagt, ob er erlaubt ist. Eine Regel ist eine `fn`
  oder eine Closure, die nichts von außen benutzt.
- `ok`: `true` für „OK“ oder F1, `false` für „Cancel“ oder RUN/STOP.

```rust
desk.window("Articles");
desk.text(1, 8, if ok { "Changed:" } else { "Still the old one:" });
desk.text(3, 8, &name);
keyboard::wait_key();
```

- Das Formular hat das ganze Fenster gebraucht: `window` macht es wieder leer.
- `&name`: Ein `Text` geht überall, wo ein `&str` erwartet wird.
- Nach „Cancel“ kann der Name trotzdem neu sein: Das Formular schreibt schon beim Tippen in die Variablen. Ein
  Programm, das Datensätze aufbewahrt, lässt eine Kopie ändern und behält die Kopie erst nach `true`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was sie hier tut |
|---|---|
| `desk.form(title, fields)` | das Formular im Fenster; `true` für „OK“ |
| `ui::field(label, &mut v)` | ein Feld, wie der Typ von `v` es erlaubt |
| `ui::checked(label, &mut v, rule, message)` | ein Feld mit einer eigenen Regel |
| `ui::choice(label, &mut n, &names)` | einer von mehreren Namen; `n` ist seine Nummer |
| `Text::<N>::new(text)` | Text mit bis zu N Buchstaben, ohne den Heap |
| `Money::new(cents)` | ein Geldbetrag, in Cent |
| `Date::new(year, month, day)` | ein Tag, oder `None` |
| `keyboard::wait_key()` | wartet auf eine Taste |

Im Editor zeigt die Maus über einem Namen seine Beschreibung, F12 springt hin.

## Probier das

- **Ein Feld für eine Zahl**: `let mut shelf = 1u8;` und `ui::field("Shelf", &mut shelf)` dazu. Wie viele Ziffern
  lassen sich tippen? Was passiert bei 300?
- **Eine eigene Regel**: Der Preis muss mindestens 1.00 sein, `|p| *p >= Money::new(100)`.
- **Sieben Arten**: drei Namen zu `KINDS` dazu, und die Länge in den Typ. Welcher Name ist zu lang für den Kasten
  mit 14 Spalten?
- **Eine Kopie behalten**: die Variablen vor dem Formular kopieren und zurücklegen, wenn `ok` `false` ist.
- **Das andere Aussehen**: [Ein Formular im Terminal](../terminal-form/README.de.md) ist dasselbe Formular auf dem
  Textbildschirm.

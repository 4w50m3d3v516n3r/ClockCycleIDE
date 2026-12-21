# Ein Schreibtisch mit Menüs

Ein Schreibtisch, wie GEOS ihn hatte: oben eine Leiste mit Menüs, ein Fenster mit den Artikeln eines kleinen Ladens
und eine Frage, bevor etwas verloren geht. Ein Menü öffnet RETURN, gewählt wird mit den Cursortasten, oder gleich mit
F1 bis F7.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie ein Programm mit Menüs auf Menschen wartet und zurückbekommt, was sie gewählt haben, warum
die Menüs Konstanten mit einem eigenen Typ sind, wie ein Fenster seine Zeilen bekommt und wie man fragt, bevor etwas
gelöscht wird.

## Ein Schreibtisch, kein Textbildschirm

Das `ui` des SDK hat zwei Gesichter für Programme, die mit Datensätzen und Formularen arbeiten: diesen
**Schreibtisch** und ein **Terminal** (siehe [Ein Terminal](../terminal/README.de.md) und
[Ein Laden auf zwei Laufwerken](../shop/README.de.md)). Der Schreibtisch ist ein Bild aus 320 × 200 Punkten im
Bitmap-Modus des VIC, schwarz auf weiß, mit Buchstaben verschiedener Breite wie in einem Buch. Das Programm zeichnet
nichts davon selbst: Es sagt, was in den Menüs und in den Zeilen des Fensters steht, und `ui` zeichnet.

![Der Schreibtisch mit der Menüleiste, dem Namen des Programms, dem Fenster und seinen Zeilen, und wo der Schreibtisch im Speicher liegt](pictures/de/parts.svg)

Das Bild liegt dort, wo es das Programm nichts kostet: seine Punkte im RAM unter dem KERNAL, seine Farben im RAM unter
den I/O-Chips. Solange ein Menü oder ein Kasten offen ist, wird das, was er verdeckt, von `$D400` bis `$DFFF`
aufbewahrt und beim Schließen zurückgelegt. Den Textbildschirm bei `$0400` sieht so lange niemand: Eine Datenbank kann
ihn benutzen ([Ein Lager in einer Datenbank](../stock/README.de.md)).

## Menüs und was sie zurückgeben

Ein Menü ist ein Titel mit seinen Einträgen; ein Eintrag ist ein Text, eine Taste und eine **Aktion**: das, was dein
Programm tut, wenn er gewählt wird. Die Aktionen sind ein eigener Typ, hier ein `enum`. `desk.choose(MENUS)` wartet,
bis jemand etwas wählt, und gibt die Aktion dieses Eintrags zurück. Ein `match` tut dann, was sie sagt.

![Die Schleife mit choose(), drei Wege, einen Eintrag zu wählen, und die Frage von confirm(), bei der zuerst „Cancel“ gewählt ist](pictures/de/choose.svg)

Es gibt drei Wege zu wählen:

- **Die Tastatur**: RETURN, Cursor nach unten oder `←` öffnet das erste Menü; die Cursortasten gehen durch das Menü
  und zu den anderen, RETURN wählt, RUN/STOP schließt.
- **Die Taste des Eintrags**, hier F1 bis F7, auch bei geschlossenen Menüs. Funktionstasten sind dafür am besten:
  Buchstaben sind zum Tippen da.
- **Der Zeiger**: ein Joystick in Port 2 oder eine Maus 1351 in Port 1. Er erscheint, sobald er sich bewegt; Feuer
  oder die linke Taste klickt.

Solange `choose` wartet, laufen nur die Menüs: Das Programm geht weiter, wenn etwas gewählt ist.

## Eine Frage, bevor etwas verloren geht

`desk.confirm(title, text, yes)` zeigt einen Kasten mit zwei Knöpfen, `yes` und „Cancel“, und gibt nur für `yes`
`true`. Zuerst ist „Cancel“ gewählt: Wer einmal zu oft RETURN drückt, löscht nichts. `desk.message(title, text)` hat
einen Knopf, „OK“: für das, was man lesen muss, bevor es weitergeht.

## Das Programm, Stück für Stück

```rust
#[derive(Clone, Copy)]
enum Action {
    Fill,
    Delete,
    About,
    End,
}
```

Was jemand wählen kann. `Clone, Copy`: `choose` gibt eine Kopie der Aktion des gewählten Eintrags zurück.

```rust
const MENUS: &[Menu<Action>] = &[
    Menu::new("Stock", &[Entry::new("Delete the last ...", Key::F(1), Action::Delete), Entry::new("Fill it up again", Key::F(3), Action::Fill)]),
    Menu::new("Program", &[Entry::new("About ...", Key::F(5), Action::About), Entry::new("End", Key::F(7), Action::End)]),
];
```

- Zwei Menüs mit je zwei Einträgen. `Entry::new(text, key, action)`.
- `const`: Die Menüs sind Teil des Programms, so will es das SDK. Mit `let` lässt es sich nicht übersetzen: Die
  Einträge müssen bleiben, solange das Programm läuft.
- `Key::F(1)`: die Funktionstaste F1. „...“ in einem Text sagt wie üblich, dass vorher eine Frage kommt.

```rust
const ARTICLES: [&str; 6] = ["Floppy disks, box of ten", "Joystick, two buttons", "Datasette 1530", "Printer ribbon MPS 801", "Disk drive 1541-II", "Colour monitor 1702"];
```

Die Artikel des Ladens, einer für jede Zeile des Fensters.

```rust
let mut count = ARTICLES.len();
let mut desk = Desk::open("Inventory");
desk.window("Articles");
```

- `count`: wie viele davon noch da sind.
- `Desk::open(name)` schaltet vom Textbildschirm auf den Schreibtisch um, mit dem Namen des Programms rechts in der
  Leiste.
- `desk.window(title)` zeichnet das Fenster, leer. Es ist immer an derselben Stelle und hat Platz für 14 Zeilen.

```rust
for (i, article) in ARTICLES.into_iter().enumerate() {
    desk.text(i as u8 + 1, 8, if i < count { article } else { "" });
}
```

- `desk.text(row, x, text)`: Text in Zeile 1 bis 6, 8 Punkte vom linken Rand des Fensters. Er ersetzt, was in der
  Zeile stand.
- `""` für die Zeilen hinter dem letzten Artikel: Das leert sie.

```rust
match desk.choose(MENUS) {
    Action::Delete if count == 0 => desk.message("Delete", "There is nothing left."),
    Action::Delete => {
        if desk.confirm("Delete", "Really delete the last article? Your customers may miss it.", "Delete") {
            count -= 1;
        }
    }
    Action::Fill => count = ARTICLES.len(),
    Action::About => desk.message("About", "A desk for the C64, written in Rust."),
    Action::End => return,
}
```

- `Action::Delete if count == 0`: ein Zweig des `match` mit einer Bedingung. Er kommt zuerst, damit ein leeres
  Fenster nur eine Meldung bekommt.
- `return` beendet `start` und damit das Programm: Der C64 kehrt zu BASIC zurück.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was sie hier tut |
|---|---|
| `Desk::open(name)` | schaltet auf den Schreibtisch um, mit dem Namen des Programms in der Leiste |
| `desk.window(title)` | ein leeres Fenster mit diesem Titel |
| `desk.text(row, x, text)` | Text in einer Zeile des Fensters, `x` Punkte von seinem linken Rand |
| `Menu::new(title, entries)`, `Entry::new(text, key, action)` | die Menüs, als Konstanten |
| `desk.choose(menus)` | wartet, bis jemand etwas wählt, und gibt die Aktion des Eintrags |
| `desk.confirm(title, text, yes)` | eine Frage: `true` für `yes`, `false` für „Cancel“ |
| `desk.message(title, text)` | ein Kasten mit einem Text und „OK“ |
| `Key::F(n)` | eine Funktionstaste, für einen Eintrag |

Im Editor zeigt die Maus über einem Namen seine Beschreibung, F12 springt hin.

## Speicher

| Adresse | Was |
|---|---|
| `$0400`–`$07FF` | der Textbildschirm: nicht zu sehen, solange der Schreibtisch offen ist |
| `$D000`–`$D3E7` | die Farben des Schreibtischs, im RAM unter den I/O-Chips |
| `$D400`–`$DFFF` | 3 KB für das, was ein offenes Menü oder ein Kasten verdeckt |
| `$E000`–`$FF3F` | die Punkte des Schreibtischs, im RAM unter dem KERNAL |
| `$FF40`–`$FFBF` | die zwei Sprites des Zeigers, hinter den Punkten; der VIC zeigt sie als Sprites 0 und 1 |

## Probier das

- **Ein drittes Menü**: `Menu::new("Help", &[Entry::new("Keys ...", Key::F(8), Action::About)])`. Wo steht sein
  Titel?
- **Eine eigene Meldung**: Was passt in einen Kasten? Probier einen langen Text: Bis zu 5 Zeilen werden gezeigt, etwa
  190 Buchstaben.
- **Einen zurückholen**: ein Eintrag „Bring one back“, der `count` um 1 erhöht, aber nie über `ARTICLES.len()`.
- **Ohne die Frage**: sofort löschen. Dann dreimal F1 drücken. Ist die Frage es wert?

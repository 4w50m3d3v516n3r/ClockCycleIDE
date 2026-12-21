# Ein Terminal

Das Hauptpanel eines Programms im Aussehen der großen Rechner jener Zeit: oben die Menüs in einer Aktionsleiste, ein
Panel mit den Zahlen des Ladens, eine Befehlszeile und unten die Funktionstasten. Gewählt wird mit einer
Funktionstaste, aus den Menüs oder mit einem getippten Befehl.

![Was es zeigt](picture.png)

**Was du hier lernst:** welche Teile das Terminal hat und welche Funktion in welchen schreibt, drei Wege, dasselbe zu
wählen, und wie dieselben Menüs wie auf dem Schreibtisch in einem anderen Aussehen funktionieren.

## Das andere Aussehen

Das `ui` des SDK hat zwei Gesichter für dieselbe Art von Programm: den **Schreibtisch**
([Ein Schreibtisch mit Menüs](../desk/README.de.md)) und dieses **Terminal**. Menüs, Formulare und Listen sind in
beiden dieselben; ein Programm benutzt eines davon auf einmal. Das Terminal ist der Textbildschirm des C64 bei `$0400`,
mit den Kleinbuchstaben seines ROM: Es kostet das Programm keinen Speicher, und das RAM unter dem KERNAL bleibt frei für
Bilder, Musik und Code.

![Das Terminal mit seiner Aktionsleiste, dem Titel des Panels, den Zeilen des Panels, der Meldungszeile, der Befehlszeile und den Tasten](pictures/de/parts.svg)

Der Bildschirm hat immer dieselben Teile, von oben:

| Zeile | Teil | Geschrieben von |
|---|---|---|
| 0 | die **Aktionsleiste**: die Titel der Menüs und rechts der Name des Programms | `choose`, `Terminal::open` |
| 1 | eine gestrichelte Linie | |
| 2 | der **Titel des Panels** | `window` |
| 3 bis 21 | das **Panel**: seine Zeilen 0 bis 18 | `text`, `write`, `note` oder ein Formular oder eine Liste |
| 22 | eine Zeile für **Meldungen** | `say` |
| 23 | die **Befehlszeile**, `Command ===>` | was man tippt |
| 24 | die **Tasten**, die gerade gehen: `F1=Help F3=End ...` | `choose` |

## Drei Wege zu wählen

`terminal.choose(MENUS)` wartet, wie `desk.choose`, und gibt die Aktion dessen, was gewählt wurde. Wie, ist egal:

![Das Menü „Stock“ offen, ein unbekannter Befehl mit seiner Meldung, die Funktionstasten und die drei Farbschemata](pictures/de/ways.svg)

- **Die Menüs**: `←`, Cursor nach oben oder RETURN auf einer leeren Befehlszeile öffnet das erste. Die Cursortasten
  gehen hindurch und zu den anderen; RETURN oder die Nummer des Eintrags wählt, RUN/STOP schließt.
- **Ein Befehl**: Man tippt das erste Wort eines Eintrags und drückt RETURN: `new`, `CHANGE`, `Print` oder `end`.
  Klein- und Großbuchstaben sind gleich. Ein Wort, das kein Eintrag hat, gibt eine Meldung, und nichts passiert.
- **Eine Funktionstaste**: Die Tastenleiste zeigt jeden Eintrag, der eine hat. Buchstaben können hier keine Taste
  eines Eintrags sein: Sie gehören der Befehlszeile.

Der Zeiger geht auch, mit einem Joystick in Port 2 oder einer Maus 1351 in Port 1: ein Klick auf einen Titel, einen
Eintrag oder auf `F6=Print` in der Tastenleiste.

## Das Programm, Stück für Stück

```rust
const MENUS: &[ui::Menu<Action>] = &[
    ui::Menu::new("Stock", &[
        ui::Entry::new("New article", Key::F(5), Action::New),
        ui::Entry::new("Change ...", Key::F(7), Action::Change),
        ui::Entry::new("End", Key::F(3), Action::End),
    ]),
    ui::Menu::new("Print", &[ui::Entry::new("Print the list", Key::F(6), Action::Print)]),
    ui::Menu::new("Help", &[ui::Entry::new("Help", Key::F(1), Action::Help)]),
];
```

- Drei Menüs, gemacht wie auf dem Schreibtisch. Die Reihenfolge der Menüs ist die der Titel in der Aktionsleiste.
- Die Tastenleiste zeigt die Tasten in ihrer Reihenfolge, F1 zuerst: `F1=Help F3=End F5=New F6=Print F7=Change`. Sie
  nimmt das erste Wort jedes Eintrags.
- Die Befehle sind auch die ersten Wörter: `new`, `change`, `end`, `print` und `help`.

```rust
fn line(terminal: &mut Terminal, row: u8, label: &str, value: &str) {
    terminal.write(row, 1, label, Color::Cyan);
    terminal.write(row, 22, value, Color::White);
}
```

- Eine Hilfsfunktion des Programms: eine Beschriftung mit ihren Punkten in Spalte 1 und der Wert in Spalte 22, wie
  die Terminals der großen Rechner sie zeigten.
- `write(row, column, text, colour)`: Text in einer Farbe deiner Wahl, über das geschrieben, was dort steht; der Rest
  der Zeile bleibt. `text(row, column, text)` würde den Rest der Zeile leeren.

```rust
let mut terminal = Terminal::open("STOCK 1.0");
terminal.window("Inventory - Main Panel");
line(&mut terminal, 1, "Shop . . . . . . . .", "Commodore Corner");
```

- `Terminal::open(name)` schaltet den Bildschirm auf das Terminal um, mit dem Namen rechts in der Aktionsleiste.
- `window(title)` leert das Panel und gibt ihm diesen Titel.
- Zeile 1 des Panels ist Zeile 4 des Bildschirms.

```rust
terminal.note(6, 1, "Choose with a function key, from the");
terminal.write(9, 3, "NEW     a new article", Color::Yellow);
```

- `note`: wie `write`, in der Farbe des Schemas für Hinweise, grün.
- `Color::Yellow`: eine eigene Farbe des Programms, für das, was man tippen kann.

```rust
match terminal.choose(MENUS) {
    Action::Help => terminal.message("Help", "Each panel says what you can do. F3 or END always goes back."),
    Action::End => break,
    Action::New | Action::Change | Action::Print => terminal.say("Not in this example."),
}
```

- `message(title, text)`: ein Kasten in der Mitte des Bildschirms bis RETURN, Leertaste, RUN/STOP oder `←`. Danach
  sieht alles aus wie vorher.
- `say(text)`: eine Meldung in Zeile 22, sofort, ohne zu warten. Sie bleibt bis zur nächsten oder bis sich das Panel
  ändert.
- `break` verlässt die Schleife, und `start` endet: BASIC kommt zurück.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was sie hier tut |
|---|---|
| `Terminal::open(name)` | schaltet auf das Terminal um, mit dem Namen in der Aktionsleiste |
| `terminal.window(title)` | ein leeres Panel mit diesem Titel |
| `terminal.write(row, column, text, colour)` | Text in einer Farbe, über das, was dort steht |
| `terminal.note(row, column, text)` | ein Hinweis, in der Farbe des Schemas für Hinweise |
| `terminal.choose(menus)` | wartet auf eine Wahl: Funktionstaste, Menü oder Befehl |
| `terminal.message(title, text)` | ein Kasten mit einem Text und „OK“ |
| `terminal.say(text)` | eine Meldung unter dem Panel, ohne zu warten |
| `ui::Menu::new`, `ui::Entry::new` | die Menüs, wie auf dem Schreibtisch |

Im Editor zeigt die Maus über einem Namen seine Beschreibung, F12 springt hin.

## Speicher

| Adresse | Was |
|---|---|
| `$0400`–`$07E7` | das Terminal: der Textbildschirm des C64 |
| `$D800`–`$DBE7` | eine Farbe für jedes Zeichen |
| `$0380`–`$03FF` | die zwei Sprites des Zeigers, im Kassettenpuffer; der VIC zeigt sie als Sprites 0 und 1 |

Der VIC nimmt die Buchstaben aus dem Kleinbuchstaben-Satz des ROM; SHIFT und C= schalten nicht auf den anderen Satz um,
solange das Terminal offen ist.

## Probier das

- **Grün auf Schwarz**: `terminal.set_theme(ui::Theme::GREEN);` nach `open`, oder `ui::Theme::AMBER`.
- **Ein neuer Befehl**: ein Menü „Find“ mit einem Eintrag `Entry::new("Find ...", Key::F(2), Action::Find)`. Was zeigt
  die Tastenleiste, und welches Wort ist der Befehl?
- **Eine Meldung**: `terminal.say("Saved.")` für `Action::Print`. Wann verschwindet sie?
- **80 Spalten**: [80 Spalten](../terminal-wide/README.de.md) zeigt dasselbe Panel doppelt so breit.

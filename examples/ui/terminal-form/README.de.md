# Ein Formular im Terminal

Das Formular aus [Ein Formular](../form/README.de.md), im Aussehen des Terminals: Beschriftungen mit Punkten, Felder
zum Hineintippen und unter dem Panel Meldungen für das, was nicht stimmen kann. Die Felder, ihre Regeln und die
Variablen sind dieselben; nur das Aussehen ist neu.

![Was es zeigt](picture.png)

**Was du hier lernst:** dass ein Formular zum Programm gehört und nicht zu seinem Aussehen, wie das Terminal dieselben
Felder zeichnet und was für die Leute an der Tastatur anders ist.

## Ein Formular, zwei Gesichter

Das Programm sagt, welche Felder es gibt, was jedes enthalten darf und welche Regeln es hat. Das Aussehen zeichnet
sie: der Schreibtisch mit Kästen und Knöpfen, das Terminal mit Punkten und Linien. Zwei Zeilen des Programms sind
anders:

![Dasselbe Formular auf dem Schreibtisch und im Terminal, die zwei Zeilen, die sich unterscheiden, und eine Tabelle, was für die Leute an der Tastatur anders ist](pictures/de/looks.svg)

| | Schreibtisch | Terminal |
|---|---|---|
| Felder | bis zu 8 | bis zu 16; eine Beschriftung bis 13 Zeichen, ein Feld bis 23 |
| OK, `true` | F1 oder der Knopf | F1 oder RETURN im letzten Feld |
| Cancel, `false` | RUN/STOP oder der Knopf | F3 oder RUN/STOP |
| Leere Stellen | ein weißer Kasten | eine Linie unten: `349.00______` |
| `bool` | ein Kästchen mit Haken | `/` für ja, `_` für nein |
| Meldungen | unter den Feldern | in Zeile 22, unter dem Panel |

Der Rest ist gleich: RETURN und die Cursortasten nach oben und unten gehen von Feld zu Feld, Buchstaben ersetzen den
alten Text, erst Cursor nach links ändert nur einen Teil, und Leertaste und Cursortasten nach links und rechts ändern
eine Auswahl oder ein `bool`. Die Tastenleiste sagt, was geht: `F1=OK F3=Cancel RETURN=Next`.

## Wie eine Zeile entsteht

Jedes Feld hat eine Zeile des Panels, das erste in Zeile 1 des Panels:

- die **Beschriftung** in Spalte 1, in der Farbe des Schemas für Beschriftungen, Cyan;
- **Punkte** in jeder zweiten Spalte, der letzte in Spalte 15;
- das **Feld** ab Spalte 17, in der Farbe für Felder, Hellrot. Jede leere Stelle zeigt unten eine Linie, so sieht
  man, wie viel hineinpasst: Ein `u16` hat 5 Stellen, `Money` 12, ein `Text<24>` 23 (dort endet der Bildschirm).

Der Cursor ist ein invertiertes Zeichen im Feld.

## Das Programm, Stück für Stück

```rust
let mut name = Text::<24>::new("Disk drive 1541-II");
let mut pieces = 4u16;
```

Die Variablen, wie in [Ein Formular](../form/README.de.md): Das Formular zeigt zuerst ihre Werte und ändert sie.

```rust
let mut terminal = Terminal::open("STOCK 1.0");
let ok = terminal.form("Change an article", &mut [
    ui::checked("Name", &mut name, |n| !n.is_empty(), "Every article needs a name."),
    ui::choice("Kind", &mut kind, &KINDS),
    ui::field("Price", &mut price),
    ui::checked("In stock", &mut pieces, |n| *n <= 999, "The shelf has room for 999."),
    ui::field("Since", &mut since),
    ui::field("Special offer", &mut offer),
]);
```

- `Terminal::open` statt `Desk::open` und `terminal.form` statt `desk.form`. Die Felder sind genau dieselben Aufrufe.
- `form` zeichnet das Panel selbst, mit diesem Titel.
- `ok`: `true` für F1 oder RETURN im letzten Feld, `false` für F3 oder RUN/STOP. Nach `false` können manche Variablen
  schon neu sein: Das Formular schreibt schon beim Tippen hinein.

```rust
terminal.window("Articles");
terminal.text(1, 2, if ok { "Changed:" } else { "Still the old one:" });
terminal.text(3, 2, &name);
keyboard::wait_key();
```

- `window` leert das Panel, das das Formular gebraucht hatte.
- `text(row, column, text)`: Text im Panel, in der Farbe für Text; der Rest der Zeile wird geleert.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was sie hier tut |
|---|---|
| `Terminal::open(name)` | schaltet auf das Terminal um |
| `terminal.form(title, fields)` | das Formular im Panel; `true` für OK |
| `ui::field`, `ui::checked`, `ui::choice` | die Felder, wie auf dem Schreibtisch |
| `terminal.window(title)` | ein leeres Panel |
| `terminal.text(row, column, text)` | Text im Panel |
| `keyboard::wait_key()` | wartet auf eine Taste |

Im Editor zeigt die Maus über einem Namen seine Beschreibung, F12 springt hin.

## Probier das

- **Mehr Felder**: Das Terminal hat Platz für 16. `let mut shelf = 1u8;` und `ui::field("Shelf", &mut shelf)` dazu,
  und noch ein paar.
- **Beide Gesichter in einem Programm**: [Ein Laden auf zwei Laufwerken](../shop/README.de.md) schreibt seine
  Formulare einmal, für `impl Screen`, und wählt das Aussehen mit einer Konstanten.
- **Eine lange Beschriftung**: `ui::field("Number of the shelf", &mut shelf)`. Wo wird sie abgeschnitten?
- **In 80 Spalten**: `Terminal::open_wide("STOCK 1.0")` statt `open`. Wie lang kann ein Feld jetzt sein?

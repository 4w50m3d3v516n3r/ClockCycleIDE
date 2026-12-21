# 80 Spalten

Das Terminal aus [Ein Terminal](../terminal/README.de.md) mit 80 Spalten auf einem C64, wie auf den großen Terminals:
dasselbe Hauptpanel, mit Platz für eine zweite Spalte von Zahlen. Die Buchstaben sind 4 Punkte breit.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie der C64 80 Spalten zeigt, obwohl sein Textbildschirm 40 hat, was das an Speicher und Zeit
kostet und warum ein Wort in einer anderen Farbe in einer geraden Spalte anfangen sollte.

## Ein Bild statt des Textbildschirms

Der Textbildschirm des C64 hat 40 Spalten aus 8 × 8 Punkten. Für 80 zeichnet `Terminal::open_wide` das Terminal in ein
Bild aus 320 × 200 Punkten im Bitmap-Modus des VIC, mit Buchstaben von nur 4 Punkten Breite, gezeichnet für das SDK.
Alles andere geht wie mit 40 Spalten: die Menüs, die Befehlszeile, die Tasten, Formulare und Listen. Nur die Spalten
gehen bis 79.

![Das Terminal mit 80 Spalten, wo seine Teile im Speicher liegen, vergrößerte Zellen mit je zwei Zeichen und wie lange ein Zeichen dauert](pictures/de/wide.svg)

Das Bild liegt dort, wo das des Schreibtischs liegt, und kostet das Programm darum wenig Speicher:

- seine **Punkte** bei `$E000`–`$FF3F`, im RAM unter dem KERNAL;
- eine **Farbe** für jede Zelle aus 8 × 8 Punkten bei `$D000`–`$D3E7`, im RAM unter den I/O-Chips;
- die **Buchstaben**, ausgepackt aus 512 Bytes des Programms in den Textbildschirm bei `$0400`, den der VIC jetzt
  nicht zeigt;
- was Menüs und Kästen verdecken, bei `$D400`–`$DFFF`, 9 Bytes für je zwei Zeichen.

Der Code, der die Buchstaben zeichnet, macht das Programm etwa 3,4 KB größer als mit `Terminal::open`.

## Zwei Zeichen in einer Zelle

Der VIC gibt jeder Zelle aus 8 × 8 Punkten eine Farbe für ihre Punkte. Mit 80 Spalten hat eine Zelle zwei Zeichen,
also haben beide dieselbe Farbe: Ein Zeichen in einer anderen Farbe färbt seinen Nachbarn mit. Daher die Regel:
**Ein Wort in einer anderen Farbe beginnt in einer geraden Spalte, mit einem Leerzeichen davor.** Das `line` des
Programms tut das: Die Beschriftungen enden in Spalte 21, die Werte beginnen in Spalte 24.

## Wie lange es dauert

Ein Zeichen braucht etwa 330 Takte, eine ganze Zeile mit 80 etwa 26.000: mehr als ein Bild, das 19.656 hat. 19 volle
Zeilen brauchen eine halbe Sekunde. Zum Zeichnen schaltet es den KERNAL weg, um an die Punkte darunter zu kommen, aber
nach je zwei Zeichen lässt es die Interrupts dran: Musik und die Uhr des KERNAL laufen weiter.

## Das Programm, Stück für Stück

```rust
let mut terminal = Terminal::open_wide("STOCK 1.0");
terminal.window("Inventory - Main Panel");
```

`open_wide` statt `open`: Mehr braucht es nicht. Der Titel des Panels steht in der Mitte von 80 Spalten.

```rust
fn line(terminal: &mut Terminal, row: u8, column: u8, label: &str, value: &str) {
    terminal.write(row, column, label, Color::Cyan);
    terminal.write(row, column + 22, value, Color::White);
}
```

Die Hilfsfunktion aus [Ein Terminal](../terminal/README.de.md), mit einer Spalte zum Anfangen: die Beschriftung ab
`column`, der Wert 22 Spalten weiter. Mit einer geraden `column` beginnt auch der Wert in einer geraden Spalte.

```rust
line(&mut terminal, 1, 2, "Shop . . . . . . . .", "Commodore Corner");
line(&mut terminal, 1, 42, "Drive  . . . . . . .", "8, 1541-II");
```

Zwei Spalten von Zahlen in einer Zeile: ab Spalte 2 und ab Spalte 42.

```rust
terminal.write(12, 2, "Small letters, CAPITALS, the digits 0123456789", Color::LightGray);
```

Alle Zeichen, die die Buchstaben für 80 Spalten haben, um zu sehen, wie sie mit 4 Punkten aussehen.

```rust
ui::Entry::new("Find ...", Key::F(2), Action::Find),
```

Ein Eintrag mehr als mit 40 Spalten: Die Tastenleiste hat Platz dafür, `F2=Find`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was sie hier tut |
|---|---|
| `Terminal::open_wide(name)` | das Terminal mit 80 Spalten |
| `terminal.window(title)` | ein leeres Panel |
| `terminal.write(row, column, text, colour)` | Text in einer Farbe; Spalten 0 bis 79 |
| `terminal.note(row, column, text)` | ein Hinweis |
| `terminal.choose(menus)` | wartet auf eine Wahl |
| `terminal.message(title, text)` | ein Kasten, hier 48 Spalten breit |
| `terminal.say(text)` | eine Meldung unter dem Panel |

Im Editor zeigt die Maus über einem Namen seine Beschreibung, F12 springt hin.

## Speicher

| Adresse | Was |
|---|---|
| `$0400`–`$07FF` | die Buchstaben, 4 × 8 Punkte |
| `$D000`–`$D3E7` | die Farben der Zellen, unter den I/O-Chips |
| `$D400`–`$DFFF` | was Menüs und Kästen verdecken |
| `$E000`–`$FF3F` | die Punkte, unter dem KERNAL |
| `$FF40`–`$FFBF` | die zwei Sprites des Zeigers |

Eine SID-Melodie, die ab `$E000` oder höher spielt, oder ein Teil des Programms unter dem KERNAL geht damit nicht: Das
Programm hält mit einer Meldung an.

## Probier das

- **Gerade und ungerade**: `terminal.write(1, 25, "!", Color::Red)`. Welches Zeichen wird mit rot?
- **Breitere Formulare**: Ein Formular mit 80 Spalten hat Felder mit bis zu 63 Zeichen. Mach das Formular aus
  [Ein Formular im Terminal](../terminal-form/README.de.md) mit `open_wide`.
- **Wie lange?**: alle 19 Zeilen des Panels mit Text füllen und die Bilder mit `irq::frames()` davor und danach zählen.

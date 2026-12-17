# Zeichensätze, Kacheln und Karten

Eine Wiese aus dem Karteneditor: zuerst ein Bildschirm davon, dann scrollt die ganze Karte vorbei, ein Punkt in jedem
Bild, nach rechts und zurück. Öffne `assets/world.tiles.ron`, um sie zu sehen und zu ändern.

![Was es zeigt](picture.png)

## Warum es funktioniert

Der Bildschirm hat 40 × 25 **Zeichen**, jedes 8 × 8 Punkte. Dein eigener Zeichensatz ersetzt die Buchstaben durch
Stücke aus Gras, Erde und Himmel. Eine **Kachel** sind 2 × 2 Zeichen, und die Karte sagt, welche Kachel wohin gehört:
Die Wiese ist 100 Kacheln breit und 12 hoch, 1200 Bytes für eine Landschaft von 1600 × 192 Punkten.

Um einen Punkt scrollen ist ein Register des VIC: Es schiebt den ganzen Bildschirm 0 bis 7 Punkte zur Seite. Nach
8 Punkten muss alles um ein ganzes Zeichen rücken: 1000 Zeichen und ihre 1000 Farben. Das ist zu
viel für ein Bild, deshalb gibt es **zwei Bildschirme**. Während du den einen siehst, zeichnet das SDK den anderen
schon verschoben, ein Stück in jedem Bild; beim achten Punkt schaltet der VIC auf ihn um. Nur die Farben müssen
auf einmal rücken, weil es das Farb-RAM nur einmal gibt: gleich nachdem der Strahl die Karte verlassen hat.

`scroll_to` wartet auf das nächste Bild. Eine Schleife, die es einmal pro Runde aufruft, läuft 50-mal in der Sekunde.

## Speicher

| Adresse | Was |
|---|---|
| `$C000`–`$C3E7`, `$C400`–`$C7E7` | die beiden Bildschirme |
| `$D800`–`$DFFF` | der Zeichensatz, 256 Zeichen zu 8 Bytes, unter den Chips |
| `$D800`–`$DBE7` (I/O) | das Farb-RAM: eine Farbe für jede Stelle |
| im Programm | die Kacheln, und die Karte: ein Byte für jede Kachel |

## Das SDK und die IDE

| Was | Tut |
|---|---|
| `MEADOW.show(x, y)` | die Karte auf dem Bildschirm, `x`, `y` in ihrer linken oberen Ecke; gibt einen `Scroller` |
| `view.scroll_to(x, y)` | verschiebt sie; wartet auf das nächste Bild |
| `MEADOW.width()`, `flags_at(x, y)` | ihre Größe; die Flags einer Stelle, etwa `flags::SOLID` |
| `view.place(&mut figure, x, y)` | ein Sprite an einer Stelle der Karte (das Spiel-Beispiel nutzt es) |

## Probier das

- Scroll um 2 Punkte pro Bild: Das SDK schafft auf einem europäischen C64 bis zu 4 zur Seite.
- Zeichne im Karteneditor einen Hügel und starte es noch einmal.
- Scroll auch auf und ab: Dafür müsste die Karte höher als 12 Kacheln sein.

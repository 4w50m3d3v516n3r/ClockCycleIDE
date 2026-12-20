# Zeichensätze, Kacheln und Karten

Eine Wiese aus dem Karteneditor: zuerst ein Bildschirm davon, dann scrollt die ganze Karte vorbei, ein
Punkt in jedem Bild, nach rechts und zurück. Öffne `assets/world.tiles.ron`, um sie zu sehen und zu ändern.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie eine Welt, viel größer als der Bildschirm, als Zeichen, Kacheln und Karte in
den Speicher passt, wie der C64 weich um einen Punkt scrollt, warum er dafür zwei Bildschirme braucht und
wie das Programm die Karte mit einem Aufruf in jedem Bild bewegt.

## Zeichen, Kacheln und eine Karte

Der Bildschirm hat 40 × 25 **Zeichen**, jedes 8 × 8 Punkte. Dein eigener Zeichensatz ersetzt die
Buchstaben durch Stücke aus Gras, Erde und Himmel. Eine **Kachel** sind 2 × 2 Zeichen in einer Farbe, und
die **Karte** sagt, welche Kachel wohin gehört, ein Byte für jede.

![Die neun Zeichen, die sechs Kacheln daraus und ein Stück der Karte als Zahlen und wie es aussieht](pictures/de/layers.svg)

Die Wiese ist 100 Kacheln breit und 12 hoch: 1200 Bytes für eine Landschaft von 1600 × 192 Punkten. Als
Bitmap wären es 38.400 Bytes, mehr als die Hälfte des Speichers des C64.

![Die ganze Karte, fünf Bildschirme breit, und der Teil davon, den der Bildschirm zeigt](pictures/de/whole.svg)

## Scrollen um einen Punkt

Der VIC kann den ganzen Bildschirm mit einem Register um 0 bis 7 Punkte zur Seite schieben (`$D016`, seine
untersten drei Bits), und das kostet nichts: Die Bytes im Speicher bleiben, wo sie sind. Nach 8 Punkten
muss alles um ein ganzes Zeichen weiter: 1000 Zeichen und ihre 1000 Farben. Das ist zu viel für ein Bild,
darum gibt es **zwei Bildschirme**. Während du den einen siehst, schreibt das SDK den anderen schon
verschoben, in jedem Bild ein Stück; beim achten Punkt schaltet der VIC auf ihn um.

![Zehn Bilder, je einen Punkt auseinander: Das feine Scrollen zählt herunter, und beim achten Punkt wird der andere Bildschirm gezeigt](pictures/de/scroll.svg)

Nur die Farben müssen auf einmal weiter, weil es das Farb-RAM nur einmal gibt. Eine Kachel hat eine Farbe,
also ändert sich nur jede zweite Spalte, und das SDK verschiebt sie, gleich nachdem der Strahl die Karte
verlassen hat.

Während er scrollt, zeigt der VIC nur 38 der 40 Spalten: In der versteckten erscheinen neue Zeichen. Der
Bildschirm zeigt also 304 Punkte der Karte, und das Programm hält bei `x = 1600 - 304` an.

## Das Programm, Stück für Stück

```rust
mod assets;
use assets::world::MEADOW;
```

- `mod assets;`: `src/assets.rs`, das die IDE bei jedem Build aus `assets/` schreibt. Ändere es nicht von
  Hand: Der nächste Build schreibt es neu.
- `assets::world`: alles aus `world.tiles.ron`. `MEADOW` ist die Karte dieses Namens; die Datei könnte
  weitere Karten mit denselben Zeichen und Kacheln enthalten.

```rust
const SHOWN: u16 = 38 * 8;
```

Wie viele Punkte der Karte der Bildschirm in der Breite zeigt: 38 Spalten zu 8 Punkten, 304.

```rust
let mut view = MEADOW.show(0, 0);
for _ in 0..100 {
    view.scroll_to(0, 0);
}
```

- `MEADOW.show(0, 0)` kopiert die Zeichen dorthin, wo der VIC sie sieht, setzt den Hintergrund, zeichnet
  die Karte mit ihrem Punkt (0, 0) in der linken oberen Ecke des Bildschirms und gibt einen `Scroller`,
  der sie ab jetzt bewegt.
- `scroll_to` wartet auf das nächste Bild: 100 Aufrufe hintereinander sind zwei Sekunden Stillstand.

```rust
let end = MEADOW.width() - SHOWN;
let (mut x, mut forward) = (0u16, true);
```

- `MEADOW.width()`: 1600, die Breite der Karte in Punkten. `end` ist 1296: Dort ist der rechte Rand der
  Karte der des Bildschirms.
- `x` ist der Punkt der Karte in der linken oberen Ecke des Bildschirms; `u16`, weil er bis 1296 geht.
  `forward` sagt, ob die Karte nach rechts läuft.

```rust
loop {
    if forward {
        x += 1;
        forward = x < end;
    } else {
        x -= 1;
        forward = x == 0;
    }
    view.scroll_to(x, 0);
}
```

- Ein Punkt in jedem Bild: `x` zählt bis `end` hoch, dann wird `forward` zu `false`, und es zählt bis 0
  herunter, wo `forward` wieder `true` wird.
- `scroll_to(x, 0)` bewegt die Karte und wartet auf das nächste Bild: Die Schleife läuft 50-mal in der
  Sekunde. Ruf es in jeder Runde gleich auf: Das SDK bereitet den nächsten Schritt vor, während es wartet,
  und eine Schleife, die vorher viel tut, lässt ihm weniger Zeit.

## Die Funktionen des SDK und der IDE in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `MEADOW.show(x, y)` | die Karte auf dem Bildschirm, `x`, `y` in seiner linken oberen Ecke; gibt einen `Scroller` |
| `view.scroll_to(x, y)` | bewegt sie; wartet auf das nächste Bild. Bis zu 4 Punkte zur Seite in jedem Bild auf einem europäischen C64 |
| `MEADOW.width()`, `height()` | ihre Größe in Punkten |
| `MEADOW.flags_at(x, y)` | die Flags eines Platzes, etwa `flags::SOLID` (das Beispiel game nutzt es) |
| `view.place(&mut figure, x, y)` | ein Sprite an einem Platz der Karte (das Beispiel game nutzt es) |
| `view.leave()` | zurück zum normalen Textbildschirm |

Sie stehen in `src/assets.rs`, das die IDE schreibt, und nutzen `tiles::View` des SDK. Im Editor zeigt die
Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$C000`–`$C3E7`, `$C400`–`$C7E7` | die zwei Bildschirme |
| `$D800`–`$DFFF` | der Zeichensatz, 256 Zeichen zu 8 Bytes, unter den Chips |
| `$D800`–`$DBE7` (I/O) | das Farb-RAM: eine Farbe für jeden Platz |
| `$D016` Bits 0–2 | das feine Scrollen, 0 bis 7 Punkte |
| `$D018` | welchen Bildschirm der VIC zeigt |
| im Programm | die Kacheln und die Karte: ein Byte für jede Kachel |

## Probier das

- **Schneller**: `x += 2` und `x -= 2` (und `end` muss gerade sein). Das SDK schafft bis zu 4 Punkte zur
  Seite auf einem europäischen C64.
- **Zeichne einen Hügel** im Karteneditor und starte es wieder.
- **Eine neue Kachel**: Zeichne zwei Zeichen im Karteneditor, mach daraus eine Kachel und setze sie in die
  Karte.
- **Hoch und runter**: Die Karte müsste höher als 12 Kacheln sein. Mach sie im Editor 20 hoch und nutze
  `scroll_to(x, y)` auch mit einem `y`.

# Münzhöhle

Ein kleines Spiel, gemacht mit jedem Editor der IDE. Der Titel ist ein PETSCII-Bild aus dem Bildeditor,
die Höhle kommt aus dem Karteneditor, das Schiff, die Münzen und der Knall aus dem Sprite-Editor, und das
Stück und die Geräusche aus dem Tracker. Flieg mit dem Joystick in Port 2 durch die Höhle, auf und ab,
und sammle die Münzen. Ohne Joystick steuert das Schiff von selbst.

![Was es zeigt](picture.png)

## Warum es funktioniert

Das Spiel sind drei Teile in einer Schleife: `title()`, `play()`, `result()`. Die ganze Arbeit steckt in `play()`, und es
ist ein Wettlauf gegen die Uhr.

**Die Höhle** ist eine Karte von 120 Kacheln Breite. `scroll_to` schiebt sie in jedem Bild um einen Punkt. Die Münzen sind
Objekte im Karteneditor, von der Art `COIN` mit einem Feld `value`; die IDE macht daraus
`CAVE_COIN`, eine Liste mit ihren Stellen. **Der Fels** ist ein Flag der Zeichen: Im Karteneditor haben die
Zeichen des Felsens `SOLID`, und `CAVE.flags_at(x, y)` fragt danach an der Nase und den Flügeln des Schiffs.

**Das Schiff** bleibt an derselben Stelle des Bildschirms, während die Höhle unter ihm wandert. `view.place` setzt ein
Sprite an eine Stelle der Karte; so wandern die Münzen mit der Karte. Es sind immer nur zwei Münzen auf dem
Bildschirm, also reichen zwei Sprites für alle: Münze Nummer `i` nimmt Sprite `i % 2`.

### 19.656 Zyklen

Ein europäischer C64 zeichnet ein Bild in 19.656 Taktzyklen; für einen Punkt pro Bild muss eine Runde der Schleife
da hineinpassen. In VICE gemessen brauchen die Teile:

| Teil | Zyklen |
|---|---|
| das Scrollen: den nächsten Bildschirm vorbereiten, während es wartet | so viele, wie übrig sind |
| das Schiff setzen | etwa 1.800 |
| zwei Münzen setzen, berühren, drehen | etwa 4.000 |
| drei Fragen nach dem Fels | etwa 1.900 |
| die Musik, in ihrem Interrupt | ein Teil jedes Bilds, wo immer er kommt |

Das SDK bereitet den nächsten Zeichenschritt nur in der Zeit vor, die die Schleife übrig lässt: Ein Teil der Arbeit
braucht 120 freie Rasterzeilen. In der ersten Fassung liefen alle Teile in jedem Bild, und die Höhle rückte
einen Punkt in 2,25 Bildern. Was sie schnell gemacht hat:

- In dem Bild, in dem die Karte um ein ganzes Zeichen rückt, tut die Schleife nichts anderes (`STEP`).
- Münzen und Fels wechseln sich ab: Münzen in ungeraden Bildern, Fels in geraden. Eine Münze ist für ein Bild einen Punkt hinter
  der Karte; das sieht niemand.
- Die Schleife schaut nur auf die Münzen nahe am Bildschirm: Sie sind in der Karte nach `x` sortiert, `first` ist die
  nächste.
- `i % 2` statt `i % 3`: Der 6502 kann nicht dividieren, und eine Division kostet Hunderte von Zyklen.
- Der Autopilot fragt die Karte einmal pro Spalte, nicht in jedem Bild.

Wie man misst: die Rahmenfarbe. Schreib `vic::BORDER.write(Color::Red)` vor einen Teil und eine andere
Farbe danach; der Streifen im Rahmen zeigt, wie viele Zeilen der Teil braucht, jede 63 Zyklen.

## Speicher

| Adresse | Was |
|---|---|
| `$0801`–`$9FFF` | das Programm, mit der Karte, den Formen der Sprites und dem Titelbild |
| `$A000`–... | der Musik-Player und der Song |
| `$C000`–`$C7E7` | die beiden Bildschirme der Höhle |
| `$D000`–`$D7FF` | die Formen der Sprites, unter den Chips |
| `$D800`–`$DFFF` | die Zeichen der Höhle |
| `$0400`–`$07E7` | der Titel und das Ergebnis: der übliche Textbildschirm |

Das Programm muss unter `$A000` enden, wo die Musik hinkommt. Normal erstellt ist es 5 KB zu groß, deshalb
sagt `example.toml` `small = true`: In der `project.toml` des neuen Projekts ist das
`[target] small = true`, `cargo c64 build --small`. Es lässt die Texte der Fehlermeldungen weg und legt
wiederholten Code an eine Stelle, ein Drittel kleiner. Der Preis: Ein Fehler hält das Programm an, ohne zu sagen,
warum. Und das Spiel nutzt `println!` nicht für seine Punkte: Allein die Zahlenformatierung von Rust braucht 4 KB.

## Das SDK und die IDE

| Was | Tut |
|---|---|
| `assets::title::PICTURE.show()` | der PETSCII-Titel |
| `CAVE.show(x, y)`, `view.scroll_to`, `view.place` | die Karte, ihr Scrollen, Sprites darauf |
| `CAVE.flags_at(x, y)`, `flags::SOLID` | was der Karteneditor über eine Stelle sagt |
| `CAVE_COIN` | die Objekte der Karte von der Art `COIN` |
| `SHIP.load().figure(Sprite::S0)` | ein Sprite mit den Formen aus dem Editor |
| `music::TITLE.play()`, `music::COIN.play()` | das Stück, ein Effekt |
| `Shapes::free_all()` | Platz für die Formen des nächsten Flugs |

## Probier das

- Mach die Höhle im Karteneditor länger und leg mehr Münzen hinein: Halte sie 256 Punkte auseinander.
- Gib einer Münze im Karteneditor den Wert 10.
- Lass die Höhle 2 Punkte pro Bild scrollen: Was muss sich in `STEP` ändern?
- Füg ein zweites Level hinzu: eine zweite Karte in `cave.tiles.ron`, und `play()` mit ihr nach der ersten.

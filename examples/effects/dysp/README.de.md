# DYSP

"Different Y Sprite Positions": Acht Bälle wogen durch die seitlichen Rahmen, jeder in seiner eigenen Höhe, in einem
Band von 160 Zeilen ohne Text.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie sich die seitlichen Rahmen in jeder Zeile eines Bands öffnen; warum das ein Band ohne
Textzeilen braucht; wie das SDK Zyklus 55 einer Zeile findet, was die Sprites ihr auch genommen haben; und wie acht
Sprites drei Wellen als Schlange folgen.

## Wie es funktioniert

Die seitlichen Rahmen verdecken alles außerhalb der 320 Punkte des Bildschirms, auch Sprites. Sie öffnen sich, wenn
das Programm in Zyklus 55 einer Zeile von 40 auf 38 Spalten umschaltet: Der VIC verpasst dann die Kante, an der er den
Rahmen schließen würde (siehe [Offene Ränder](../borders/README.de.md)). Für Sprites in jeder Höhe muss das in **jeder
Zeile** geschehen, die sie kreuzen.

![Das ganze Bild mit dem Band offener Seiten, den Textzeilen darüber und darunter und den acht Bällen in Bewegung](pictures/de/band.svg)

Zwei Dinge stehen im Weg:

- **Bad Lines.** Alle 8 Zeilen beginnt der VIC eine Textzeile und hält den Prozessor für 40 Zyklen an: Kein Schreiben
  würde in Zyklus 55 landen. Also hat das Band keine Zeilen: In jeder Rasterzeile wechselt das senkrechte Scrollen auf
  einen Wert, der zu keiner Zeile in der Nähe passt, der Trick von [FLD](../fld/README.de.md).
- **Die Zyklen der Sprites.** Jedes Sprite in einer Zeile nimmt 2 ihrer Zyklen, und welche Sprites in einer Zeile sind,
  ändert sich mit jedem Bild. `fx::open_sides` misst, statt zu zählen: Es liest den CIA-Timer, der mit dem Strahl läuft,
  und springt in eine Rutsche aus Befehlen von 2 Zyklen, sodass `dec $D016` in Zyklus 50 beginnt, was die Sprites
  auch genommen haben.

![Eine Zeile des Bands in Zyklen, ohne Sprites und mit allen acht, und das senkrechte Scrollen von acht Zeilen](pictures/de/line.svg)

## Zeiten

```text
Zeile  51 ─── Zeilen 0 bis 2 Text
Zeile  75 ▓▓▓ das Band, 160 Zeilen: in jeder das Scrollen ($D011) und 40 → 38 → 40 Spalten ($D016)
Zeile 236 ─── Zeilen 3 und 4 Text
Zeile 240 ─── Hauptprogramm: die Plätze der Bälle für das nächste Bild
Zeile 258 ─── senkrechtes Scrollen zurück auf 3
```

Das Band nimmt die ganze Zeit des Prozessors von Zeile 62 (13 Zeilen davor, damit der Interrupt pünktlich ist) bis
Zeile 234. Das Hauptprogramm hat den Rest: von Zeile 235 bis Zeile 61 des nächsten Bildes.

## Das Programm, Stück für Stück

```rust
static BALL: [[u8; 63]; 1] = [{
```

Der Ball, beim Übersetzen berechnet: ein Kreis von 24 mal 21 Punkten in Multicolor (12 Punkte doppelter Breite), weiß
oben links (`01`, `$D025`), die eigene Farbe des Sprites (`10`), grau unten rechts (`11`, `$D026`).

```rust
static LIST: Copper<2> = Copper::new([fx::open_sides(75, 160), copper::scroll_y(258, 3)]);
```

- `fx::open_sides(75, 160)`: das Band ab Zeile 75, wo Textzeile 3 beginnen würde, 160 Zeilen lang, bis Zeile 234. Ein
  Band sollte beginnen, wo eine Textzeile beginnt (51, 59, ... mit dem Scrollen auf 3), und nie in der zweiten Zeile
  einer Textzeile.
- Im Band ändert sich das Scrollen in jeder Zeile, und es bleibt geändert: `copper::scroll_y(258, 3)` stellt es unter
  dem Bildschirm zurück, damit die Textzeilen des nächsten Bildes wieder bei Zeile 51 beginnen.

```rust
static SIDE1: [u8; 256] = fx::sine(110, 106);
static SIDE2: [u8; 256] = fx::sine(64, 60);
static UP_DOWN: [u8; 256] = fx::sine(144, 69);
```

Drei Wellen von 256 Schritten: `fx::sine(middle, amplitude)` geht von middle − amplitude bis middle + amplitude. Die
zwei zur Seite ergeben zusammen X 8 bis 340, die auf und ab Y 75 bis 213: Die 21 Zeilen des Balls bleiben im Band.

```rust
unsafe { core::ptr::write_volatile(0x3FFF as *mut u8, 0) };
```

Im Band zeigt der VIC in jeder Zeile das letzte Byte seines Speichers, `$3FFF`: Eine 0 dort lässt das Band sauber.

```rust
let shapes = Shapes::load(&BALL);
for (s, color) in Sprite::ALL.into_iter().zip(COLORS) {
    let mut ball = Actor::new(s, shapes, color);
    ball.set_multicolor(true);
    vic::show_sprite(s);
}
```

- `Shapes::load`: die Form dorthin, wo der VIC sie sehen kann.
- `Actor::new`: Sprite `s` bekommt die Form und seine Farbe; `set_multicolor(true)`, dann schaltet `vic::show_sprite`
  es an. Die Plätze kommen aus der Schleife, direkt in die Register des VIC.

```rust
vic::wait_line(240);
for (k, s) in Sprite::ALL.into_iter().enumerate() {
    let k = k as u8;
    let x = SIDE1[t.wrapping_mul(2).wrapping_add(k * 20) as usize] as u16
        + SIDE2[t.wrapping_mul(3).wrapping_add(k * 28) as usize] as u16;
    let y = UP_DOWN[t.wrapping_mul(3).wrapping_add(k * 24) as usize];
    vic::set_sprite_pos(s, x, y);
}
t = t.wrapping_add(1);
```

- Unter dem Band, bei Zeile 240: Das Band kann jetzt nicht gestört werden, und die neuen Plätze sind vor Zeile 75 da.
- Bild `t`: Die erste Welle zur Seite wandert 2 Schritte pro Bild, die anderen beiden 3. Ball `k` ist 20, 28 und 24
  Schritte hinter dem vor ihm: Sie folgen einander wie eine Schlange, wenn auch nicht genau auf einem Weg.
- `wrapping_mul`, `wrapping_add`: Ein `u8` geht bei 256 herum, wie die Tabellen. Nach 256 Bildern (5 Sekunden) sind
  alle drei Wellen wieder, wo sie begannen.
- `X` kann größer als 255 sein: `set_sprite_pos` nimmt ein `u16` und setzt das neunte Bit in `$D010`.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| das Band, Zeile für Zeile | dem Assembler des SDK (`c64-fx`, `asm/sides.s`) | ein Schreiben in Zyklus 55 jeder Zeile, was die Sprites auch nehmen |
| die Stellen der Bälle | Rust | einmal pro Bild, unter dem Band |

Nach dem Beispiel `dysp` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/dysp.md`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `fx::open_sides(line, lines)` | das Band: Seiten offen, keine Textzeilen, in jeder Zeile |
| `copper::scroll_y(line, value)` | das senkrechte Scrollen unter dem Bildschirm zurück auf 3 |
| `Copper::new`, `LIST.start()` | die Rastertabelle, beim Übersetzen geprüft; gestartet mit dem Timer, den das Band liest |
| `fx::sine(middle, amplitude)` | ein Sinus von 256 Schritten, gemacht beim Übersetzen |
| `Shapes::load(&BALL)` | die Form dorthin, wo der VIC sie sehen kann |
| `Actor::new(sprite, shapes, color)`, `set_multicolor(true)` | ein Sprite mit dieser Form und Farbe, in Multicolor |
| `vic::show_sprite(s)` | schaltet ein Sprite an |
| `vic::SPRITE_MULTICOLOR0`, `vic::SPRITE_MULTICOLOR1` | `$D025` und `$D026`: die Farben, die sich die Bälle teilen |
| `vic::SPRITE_PRIORITY` | `$D01B`: leer, die Bälle vor dem Text |
| `vic::wait_line(line)` | wartet, bis der Strahl diese Zeile erreicht |
| `vic::set_sprite_pos(s, x, y)` | der Platz eines Sprites, X bis 511 |
| `screen::clear`, `screen::set_text_color`, `println!`, `print!` | der Text in den Zeilen 0 bis 4 |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Probier das

- **Ein kürzeres Band**: `fx::open_sides(75, 80)`, und sieh die Bälle darunter an den Seiten verschwinden, wo die Rahmen
  wieder zu sind.
- **Höhere Bälle**: in Y gedehnt, mit `vic::SPRITE_EXPAND_Y`. Die Rutsche misst sie auch.
- **Andere Wellen**: `SIDE1`, `SIDE2` und `UP_DOWN` sind `fx::sine(middle, amplitude)`. Halte Y zwischen 75 und 213.
- **Eine engere Schlange**: `k * 10` statt `k * 20`.

# Münzhöhle

Ein kleines Spiel, gemacht mit jedem Editor der IDE. Der Titel ist ein PETSCII-Bild aus dem Bildeditor,
die Höhle kommt aus dem Karteneditor, das Schiff, die Münzen und der Knall aus dem Sprite-Editor, und das
Stück und die Geräusche aus dem Tracker. Flieg mit dem Joystick in Port 2 durch die Höhle, auf und ab,
und sammle die Münzen. Ohne Joystick steuert das Schiff von selbst.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie die Teile aus vier Editoren in einem Programm zusammenkommen, wie Sprites mit
einer scrollenden Karte wandern, wie die Flags und Objekte einer Karte zu Fels und Münzen des Spiels
werden, wie ein einfacher Autopilot seinen Weg findet und wie ein Spiel seine Arbeit in die 19.656 Takte
eines Bildes bringt.

## Vier Editoren, vier Funktionen

![Die vier Dateien, die Namen, die das Programm daraus bekommt, und die Schleife aus title, play und result](pictures/de/parts.svg)

Das Spiel sind drei Teile in einer Schleife: `title()`, `play()`, `result()`. `start()` startet das Stück
einmal, vor der Schleife: Es spielt durch alle drei weiter. Die ganze Arbeit steckt in `play()`, und es
ist ein Wettlauf gegen die Uhr.

## Die Höhle

![Die ganze Höhle mit den Münzen und dem Flug des Autopiloten, und ein Teil davon groß: der Fels und wie der Autopilot vorausschaut](pictures/de/cave.svg)

**Die Höhle** ist eine Karte von 120 Kacheln Breite. `scroll_to` schiebt sie in jedem Bild um einen
Punkt. Die Münzen sind Objekte im Karteneditor, von der Art `COIN` mit einem Feld `value`; die IDE macht
daraus `CAVE_COIN`, eine Liste mit ihren Plätzen und Werten. **Der Fels** ist ein Flag der Zeichen: Im
Karteneditor haben die Zeichen des Felsens `SOLID`, und `CAVE.flags_at(x, y)` fragt danach.

**Das Schiff** bleibt an derselben Stelle des Bildschirms, während die Höhle unter ihm wandert.
`view.place` setzt ein Sprite an eine Stelle der Karte; so wandern die Münzen mit der Karte. Es sind immer
nur zwei Münzen auf dem Bildschirm, also reichen zwei Sprites für alle: Münze Nummer `i` nimmt Sprite
`i % 2`.

**Der Autopilot** sieht die Spalte 56 Punkte vor dem Schiff an, findet den Weg zwischen dem Fels oben und
unten und steuert auf seine Mitte zu, höchstens 2 Punkte je Bild. Der Joystick, wenn es einen gibt,
gewinnt.

![Die Punkte des Schiffs und die drei Stellen, die gegen den Fels geprüft werden](pictures/de/ship.svg)

## 19.656 Takte

Ein europäischer C64 zeichnet ein Bild in 19.656 Takten; für einen Punkt pro Bild muss eine Runde der
Schleife da hineinpassen. In VICE gemessen brauchen die Teile:

| Teil | Takte |
|---|---|
| das Scrollen: den nächsten Bildschirm vorbereiten, während es wartet | so viele, wie übrig sind |
| das Schiff setzen | etwa 1.800 |
| zwei Münzen setzen, berühren, drehen | etwa 4.000 |
| drei Fragen nach dem Fels | etwa 1.900 |
| die Musik, in ihrem Interrupt | ein Teil jedes Bilds, wo immer er kommt |

Das SDK bereitet den nächsten Zeichenschritt nur in der Zeit vor, die die Schleife übrig lässt: Ein Teil
der Arbeit braucht 120 freie Rasterzeilen. In der ersten Fassung liefen alle Teile in jedem Bild, und die
Höhle rückte einen Punkt in 2,25 Bildern. Darum wird die Arbeit verteilt:

![Sechzehn Bilder: was die Schleife in jedem tut, nach x](pictures/de/frames.svg)

- In dem Bild, in dem die Karte um ein ganzes Zeichen rückt, tut die Schleife nichts anderes (`STEP`).
- Münzen und Fels wechseln sich ab: Münzen in ungeraden Bildern, Fels in geraden. Eine Münze ist für ein
  Bild einen Punkt hinter der Karte; das sieht niemand.
- Die Schleife schaut nur auf die Münzen nahe am Bildschirm: Sie sind in der Karte nach `x` sortiert,
  `first` ist die nächste.
- `i % 2` statt `i % 3`: Der 6502 kann nicht dividieren, und eine Division kostet Hunderte von Takten.
- Der Autopilot fragt die Karte einmal pro Spalte, nicht in jedem Bild.

Wie man misst: die Rahmenfarbe. Schreib `vic::BORDER.write(Color::Red)` vor einen Teil und eine andere
Farbe danach; der Streifen im Rahmen zeigt, wie viele Zeilen der Teil braucht, jede 63 Takte.

## Das Programm, Stück für Stück

```rust
const SHIP_X: u16 = 48;
const LOWEST: u16 = 192 - 21;
const SHOWN: usize = 2;
const STEP: u16 = 0;
```

- `SHIP_X`: der Platz des Schiffs auf dem Bildschirm, 48 Punkte vom linken Rand. In der Karte ist er
  `x + SHIP_X`.
- `LOWEST`: Die Höhle ist 192 Punkte hoch (12 Kacheln zu 16), das Schiff 21: Sein tiefster Platz ist 171.
- `SHOWN`: höchstens so viele Münzen auf dem Bildschirm. Sie liegen 256 Punkte auseinander, und der
  Bildschirm zeigt 304.
- `STEP`: In den Bildern, in denen `x % 8` dies ist, rückt die Karte um ein ganzes Zeichen.

```rust
fn start() {
    music::TITLE.play();
    loop {
        title();
        let (coins, through) = play();
        result(coins, through);
    }
}
```

Das Stück einmal, dann Titel, Flug und Ergebnis für immer. `play()` gibt zwei Dinge auf einmal, ein
*Tupel*: die Punkte und ob das Schiff durchkam.

```rust
let mut view = CAVE.show(0, 0);
Shapes::free_all();
let mut ship = SHIP.load().figure(Sprite::S0);
let coin = COIN.load();
let mut coins = [coin.figure(Sprite::S1), coin.figure(Sprite::S2)];
let mut bang = BANG.load().figure(Sprite::S3);
```

- `CAVE.show(0, 0)`: die Zeichen der Höhle, zwei Bildschirme, ihre linke obere Ecke auf dem Bildschirm.
- `Shapes::free_all()`: Die Formen des letzten Flugs werden vergessen, und diese nehmen ihren Platz ein.
- Vier Sprites: das Schiff auf 0, zwei Münzen auf 1 und 2 mit denselben Formen, der Knall auf 3.

```rust
let stick = joystick::port2();
if x % 8 == 4 {
    goal = autopilot(x + SHIP_X);
}
let dy = if stick.up() {
    -2
} else if stick.down() {
    2
} else {
    (goal as i16 - y as i16).clamp(-2, 2)
};
y = (y as i16 + dy).clamp(0, LOWEST as i16) as u16;
```

- Der Autopilot einmal alle 8 Bilder, in einem Bild ohne Zeichenschritt.
- Der Joystick bewegt 2 Punkte hoch oder runter; ohne ihn fliegt das Schiff auf `goal` zu, höchstens 2
  Punkte.
- `as i16`: `y` hat kein Vorzeichen, aber `y + dy` kann kurz unter 0 sein. `clamp` hält das Schiff im Feld.

```rust
x += 1;
view.scroll_to(x, 0);
if x % 8 == STEP {
    continue;
}
```

Einen Punkt weiter, und auf das nächste Bild warten. In einem Schrittbild beginnt `continue` sofort die
nächste Runde.

```rust
let solid = |px: u16, py: u16| CAVE.flags_at(px, py) & flags::SOLID != 0;
if solid(ship_x + 23, y + 10) || solid(ship_x + 8, y + 3) || solid(ship_x + 8, y + 17) {
```

- `solid` ist eine *Closure*: eine kleine Funktion, geschrieben, wo sie gebraucht wird. Sie fragt die
  Karte, ob das Zeichen an einem Punkt das Flag `SOLID` hat.
- `& flags::SOLID != 0`: Ein Zeichen kann mehrere Flags haben, je ein Bit; das hier sieht eines an.
- Die Nase des Schiffs und zwei Punkte über und unter seinen Flügeln. Dann der Crash, der Knall, und
  `play()` endet.

```rust
fn coins_near<const N: usize>(view: &Scroller<N>, coins: &mut [Figure; SHOWN], ship: &Figure, (x, y): (u16, u16), first: &mut usize, taken: &mut [bool]) -> u8 {
```

- `<const N: usize>`: Die Funktion geht für einen `Scroller` mit beliebig vielen Kacheln.
- `&mut`: Sie ändert die Sprites der Münzen, `first` und `taken` für den Aufrufer.
- Sie überspringt die Münzen hinter dem Bildschirm, zeigt die nächsten zwei und gibt die Punkte einer, die
  das Schiff berührt; `touches` nur, wenn die beiden nahe sind, weil der Vergleich der Punkte Zeit kostet.

```rust
fn print_number(n: u8) {
    let digits = [b'0' + n / 100, b'0' + n / 10 % 10, b'0' + n % 10];
    let first = digits.iter().position(|&d| d != b'0').unwrap_or(2);
    screen::print(core::str::from_utf8(&digits[first..]).unwrap_or("?"));
}
```

Die Punkte ohne `println!`: Hunderter, Zehner und Einer als Zeichen, ohne die Nullen davor. Die eigene
Zahlenformatierung von Rust bräuchte 4 KB, die das Programm nicht hat (siehe unten).

## Die Funktionen des SDK und der IDE in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `assets::title::PICTURE.show()` | der PETSCII-Titel |
| `CAVE.show(x, y)`, `view.scroll_to`, `view.place`, `view.leave` | die Karte, ihr Scrollen, Sprites darauf, zurück zum Text |
| `CAVE.flags_at(x, y)`, `flags::SOLID` | was der Karteneditor über eine Stelle sagt |
| `CAVE.width()` | die Breite der Höhle in Punkten: 1920 |
| `CAVE_COIN` | die Objekte der Karte von der Art `COIN`: `x`, `y`, `value` |
| `SHIP.load().figure(Sprite::S0)` | ein Sprite mit den Formen aus dem Editor |
| `show`, `hide`, `set_frame`, `animate`, `touches`, `actor().is_shown()` | eine Figur |
| `Shapes::free_all()` | Platz für die Formen des nächsten Flugs |
| `music::TITLE.play()`, `music::COIN.play()`, `music::BOOM.play()` | das Stück, ein Effekt |
| `joystick::port2()`, `keyboard::key()`, `keyboard::clear()` | der Joystick und die Tasten |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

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
wiederholten Code an eine Stelle, ein Drittel kleiner. Der Preis: Ein Fehler hält das Programm an, ohne zu
sagen, warum. Und das Spiel nutzt `println!` nicht für seine Punkte: Allein die Zahlenformatierung von Rust
braucht 4 KB.

## Probier das

- **Eine längere Höhle**: Mach sie im Karteneditor länger und leg mehr Münzen hinein: Halte sie 256 Punkte
  auseinander.
- **Eine wertvolle Münze**: Gib einer Münze im Karteneditor den Wert 10.
- **Schneller**: Lass die Höhle 2 Punkte pro Bild scrollen. Was muss sich in `STEP` ändern, und beim
  Abwechseln von Münzen und Fels?
- **Ein zweites Level**: eine zweite Karte in `cave.tiles.ron`, und `play()` mit ihr nach der ersten.
- **Messen**: Färb den Rahmen vor `coins_near` rot und danach schwarz. Wie viele Zeilen hat der Streifen?

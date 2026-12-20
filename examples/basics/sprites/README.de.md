# Sprites

Zwei Vögel fliegen über den Bildschirm und schlagen mit den Flügeln, ein Ball fällt und springt, und wo
der Ball einen Vogel trifft, knallt es. Alle vier sind im Sprite-Editor der IDE gezeichnet.

![Was es zeigt](picture.png)

**Was du hier lernst:** was ein Sprite ist, wo es ist (Plätze in Punkten), wie eine Figur aus dem
Sprite-Editor ins Programm kommt und ihre Animation spielt, wie ein Ball mit ganzen Zahlen fällt und
springt, und wie man herausfindet, dass sich zwei Sprites berühren.

## Sprites

Ein **Sprite** ist ein Bild aus 24 × 21 Punkten, das der VIC über den Bildschirm zeichnet, wo immer seine
Positionsregister sagen. Es zu bewegen kostet den Prozessor nichts als zwei Zahlen: Der Bildschirm
darunter bleibt, wie er ist. Der VIC hat acht davon, `Sprite::S0` bis `S7`; wo sich zwei überlappen, ist
das mit der kleineren Nummer vorne.

Plätze zählen in **Punkten** von der linken oberen Ecke des Bildschirms: `x` von 0 bis 319, `y` von 0
bis 199. Der Platz eines Sprites ist seine eigene linke obere Ecke. Es kann auch außerhalb des
Bildschirms sein: Unter dem Rahmen sieht man es nicht, und so fliegen die Vögel herein und hinaus.

![Der Bildschirm in Punkten, die drei Figuren mit ihren Ecken, und die Ränder FLOOR und WALL, an denen der Ball umkehrt](pictures/de/places.svg)

## Aus dem Sprite-Editor ins Programm

Die drei Sprites stehen in `assets/game.sprites.ron`. Öffne die Datei in der IDE, und der Sprite-Editor
zeigt sie; ändere einen Punkt, speichere, und der nächste Build hat ihn. Die IDE schreibt
`src/assets.rs` aus den Dateien in `assets/` bei jedem Build, und `mod assets;` macht es zu einem Teil des
Programms. Dort ist jedes Sprite eine Konstante mit dem Namen, den es im Editor hat: `BIRD`, `BALL`,
`BANG`.

Jedes Sprite hat seine **Bilder** (Formen), wie lange jedes bleibt (**hold**, in Bildern des
Bildschirms) und die Reihenfolge, in der sie spielen (**play**): `Loop` vom ersten zum letzten und wieder
von vorn, `PingPong` vorwärts und zurück, `Once` bis zum letzten und dann Schluss. `animate()` tut, was
der Editor zeigt.

![Die Bilder von BIRD, BALL und BANG, wie im Editor gezeichnet, mit hold und play](pictures/de/frames.svg)

Die mehrfarbigen Sprites (der Vogel und der Knall) haben doppelt so breite Punkte und vier Farben: den
Hintergrund, die eigene Farbe des Sprites und zwei Farben, die sich alle mehrfarbigen Sprites teilen.
Darum zeichnet der Editor sie mit 12 Punkten in der Breite.

## Ein Ball mit ganzen Zahlen

Der Prozessor des C64 kennt keine Brüche, und ein Fall, der jedes Bild um einen Punkt schneller wird,
wäre im Nu vorbei. Darum rechnet der Ball in **Vierteln eines Punkts**: Eine Geschwindigkeit von 5 sind
1¼ Punkte je Bild, und die Schwerkraft gibt in jedem Bild einen Viertelpunkt Geschwindigkeit dazu.

![Die Höhe des Balls über sechs Sekunden, so berechnet wie im Programm, und der Code, der das tut](pictures/de/bounce.svg)

Am Boden kehrt er mit 9/10 seiner Geschwindigkeit um, also wird jeder Sprung niedriger. Wäre er zu
niedrig, um ihn zu sehen, schickt ihn ein Stoß wieder hoch, so hoch, dass er einen Moment über dem
Bildschirm verschwindet.

## Wo die Sprites im Speicher sind

![Der ganze Speicher, die letzten 16 KB des VIC und darin Bildschirm, Formen und Zeichen](pictures/de/banks.svg)

Jedes Sprite hat eine **Form**: 63 Bytes, 3 für jede der 21 Zeilen. Der VIC sieht immer nur 16 KB auf
einmal, also müssen die Formen in denselben 16 KB liegen wie der Bildschirm. Das SDK nimmt die letzten
16 KB und verlegt den Bildschirm dorthin; `load()` legt die Formen hinein.

## Das Programm, Stück für Stück

```rust
mod assets;
use assets::game::{BALL, BANG, BIRD};
```

- `mod assets;`: die Datei `src/assets.rs`, die die IDE aus `assets/` schreibt. Ändere sie nicht von
  Hand: Der nächste Build schreibt sie neu.
- `assets::game`: alles aus `game.sprites.ron`; `BALL`, `BANG` und `BIRD` sind seine Sprites.

```rust
struct Ball {
    x: i16,
    y: i16,
    dx: i16,
    dy: i16,
}
const FLOOR: i16 = 200 - 21;
const WALL: i16 = 320 - 24;
```

- `Ball` merkt sich den Platz des Balls (`x`, `y`) und seine Geschwindigkeit (`dx`, `dy`), alles in
  Vierteln eines Punkts. `i16` hat ein Vorzeichen: Eine Geschwindigkeit nach oben ist negativ.
- `FLOOR`: der tiefste Platz für die Ecke des Balls, damit seine 21 Punkte am unteren Rand enden. `WALL`:
  der Platz am weitesten rechts, damit seine 24 Punkte am rechten Rand enden. Als Summen geschrieben,
  sagen die Zahlen, woher sie kommen.

```rust
let birds = BIRD.load();
let mut first = birds.figure(Sprite::S0);
let mut second = birds.figure(Sprite::S1);
let mut ball = BALL.load().figure(Sprite::S2);
let mut bang = BANG.load().figure(Sprite::S3);
```

- `load()` legt die Formen eines Sprites in den Speicher, wo der VIC sie sieht. Einmal genügt: Beide
  Vögel nehmen dieselben Formen.
- `figure(Sprite::S0)`: eine Figur auf einem der acht Sprites. Sie hat ihren eigenen Platz und ihr
  eigenes Bild, so können die zwei Vögel für sich fliegen und flattern.

```rust
first.show_at(0, 70);
second.show_at(200, 130);
second.set_frame(2);
let mut b = Ball { x: 150 * 4, y: 30 * 4, dx: 5, dy: 0 };
```

- `show_at(x, y)` setzt eine Figur an ihren Platz und schaltet sie ein. `set_frame(2)` zeigt das dritte
  Bild (von 0 an gezählt), damit die zwei Vögel nicht im Gleichtakt flattern.
- Der Ball beginnt bei Punkt (150, 30), in Vierteln 150 × 4 und 30 × 4, in Ruhe (`dy: 0`) und mit
  5 Vierteln je Bild nach rechts.

```rust
vic::wait_frames(1);
first.move_by(2, 0);
if first.x() > 330 {
    first.move_to(-24, 70);
}
first.animate();
```

- Einmal je Bild: `move_by(2, 0)` bewegt den ersten Vogel 2 Punkte nach rechts (der zweite fliegt
  1 Punkt nach links).
- Nach 330 ist er hinter dem rechten Rahmen; `move_to(-24, 70)` setzt ihn knapp außerhalb des linken
  Randes (ein Sprite ist 24 Punkte breit), und er fliegt wieder herein.
- `animate()` zählt die Bilder und wechselt die Form, wenn ihr hold vorbei ist.

```rust
b.dy += 1;
b.x += b.dx;
b.y += b.dy;
if b.y > FLOOR * 4 {
    b.y = FLOOR * 4;
    b.dy = -b.dy * 9 / 10;
    if b.dy > -20 {
        b.dy = -44;
    }
}
```

- Schwerkraft: Die Geschwindigkeit nach unten wächst jedes Bild um einen Viertelpunkt; dann bewegt sich
  der Platz um die Geschwindigkeit.
- Unter dem Boden: zurück auf ihn, und die Geschwindigkeit umgedreht (`-b.dy`) und etwas kleiner gemacht
  (`* 9 / 10`). Erst malnehmen und dann teilen hält ganze Zahlen genau genug.
- `b.dy > -20`: Der Sprung wäre klein. Ein Stoß von -44 beginnt einen großen.

```rust
if b.x < 0 || b.x > WALL * 4 {
    b.dx = -b.dx;
    b.x = b.x.clamp(0, WALL * 4);
}
ball.move_to(b.x / 4, b.y / 4);
```

- An einer Wand fliegt der Ball in die andere Richtung. `clamp(0, WALL * 4)` setzt ihn zurück ins Feld,
  falls er darüber hinaus kam.
- `b.x / 4`: von Vierteln in ganze Punkte für das Sprite.

```rust
if !banging && (ball.touches(&first) || ball.touches(&second)) {
    bang.set_frame(0);
    bang.show_at(ball.x(), ball.y());
    banging = true;
}
if banging && !bang.animate() {
    bang.hide();
    banging = false;
}
```

- `touches` vergleicht die beiden Formen Punkt für Punkt, nicht nur die Kästen um sie herum: Der Ball
  muss einen Vogel wirklich berühren, nicht die leere Ecke seines Kastens.
- Der Knall beginnt mit seinem ersten Bild dort, wo der Ball ist. `banging` verhindert, dass ein zweiter
  Knall beginnt, solange einer spielt.
- `BANG` spielt `Once`: Nach seinem letzten Bild gibt `animate()` `false`, und das Programm versteckt ihn.

## Die Funktionen des SDK und der IDE in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `BIRD.load()` | legt die Formen eines Sprites in den Speicher, wo der VIC sie sieht; einmal, auch für zwei Figuren |
| `.figure(Sprite::S0)` | eine Figur auf einem der acht Sprites |
| `show_at`, `move_to`, `move_by` | einschalten und hinsetzen, hinsetzen, um einige Punkte bewegen |
| `x()`, `y()` | der Platz der Figur jetzt |
| `set_frame`, `animate` | ein Bild zeigen; die Animation so spielen wie der Editor |
| `touches` | ob ein Punkt des einen auf einem Punkt des anderen liegt |
| `hide` | ausschalten |
| `vic::wait_frames` | wartet auf das nächste Bild |

`load`, `figure` und `animate` stehen in `src/assets.rs`, das die IDE schreibt; sie nutzen `Actor` und
`Shapes` des SDK. Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$C000`–`$C3E7` | der Textbildschirm: Das SDK verlegt ihn hierher, neben die Formen |
| `$D000`–`$D7FF` | die Formen, unter den Chips, wo der VIC sie sieht; 32 passen hinein |
| `$D800`–`$DFFF` | eine Kopie der Zeichen |
| `$D000`–`$D02E` | die Register des VIC: Plätze, Farben, welche Sprites an sind |

## Probier das

- **Ein viertes Bild für den Vogel**: Öffne `assets/game.sprites.ron`, füge im Sprite-Editor ein Bild
  hinzu, speichere und starte.
- **Ein schwererer Ball**: `b.dy += 2`. Was passiert mit den Sprüngen, und reicht der Stoß noch bis oben?
- **Kein Stoß**: Nimm das `if b.dy > -20` heraus. Wo bleibt der Ball am Ende?
- **Von den Vögeln abprallen** statt zu knallen: Dreh `b.dy` um, wenn `touches` ja sagt.
- **Ein breiter Ball**: Hake *wide* für `BALL` im Editor an. Was muss `WALL` jetzt sein? (`touches` stimmt
  für breite Sprites nicht: Die Dokumentation des SDK sagt, warum.)

# Sprite-Multiplexer

24 Bälle in zwei Ringen, auf den 8 Sprites des VIC: der klassische Trick der Actionspiele.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie eines der Sprites des VIC mehrmals in einem Bild gezeichnet werden kann, wie der
Multiplexer des SDK 8 Sprites auf bis zu 32 Bälle verteilt, warum Bälle flackern, wenn zu viele
zusammentreffen, und wie ein Kreis aus einer Tabelle von 64 Zahlen und zwei Verschiebungen entsteht.

## Wie es funktioniert

Der VIC zeichnet ein Sprite auf den 21 Zeilen unter seinem Y. Dann ist er damit fertig, und wenn jemand das
Y des Sprites auf eine Stelle weiter unten ändert, und sein X, seine Farbe und Form, zeichnet der VIC es dort
noch einmal. Ein **Multiplexer** tut das die ganze Zeit: Er sortiert die Bälle von oben nach unten, gibt die
ersten 8 den 8 Sprites, und jeden nächsten Ball dem Sprite, das gerade mit dem Ball 8 Plätze über ihm fertig
ist, mit Interrupts bei den richtigen Zeilen.

![Die Bälle eines Bildes, jeder mit dem Sprite des VIC, das ihn zeichnet, und die Zeilen, die jedes Sprite zeichnet](pictures/de/lanes.svg)

Das geht, solange nicht mehr als 8 Bälle eine Zeile teilen, und solange ein Sprite früh genug frei ist:
Den nächsten Ball hineinzuschreiben dauert zwei oder drei Zeilen. `show()` plant jedes Bild so und lässt
einen Ball weg, der zu spät käme; er fehlt in diesem Bild. Wo zu viele zusammentreffen, flackern die
untersten. In diesen zwei Ringen teilen sich höchstens 6 Bälle eine Zeile, und jeder Schreibzugriff kommt
rechtzeitig: Alle 24 sind in jedem Bild da. Probier unten 32 Bälle, um den anderen Fall zu sehen.

## Zeiten

```text
Zeile   8 ─── der Multiplexer: die ersten 8 Bälle in die 8 Sprites (ab Zeile 14)
          ─── Interrupts den Bildschirm hinab: Jedes Mal, wenn ein Sprite fertig ist, nimmt der nächste Ball es
              (mit 8 Sprites in einer Zeile behält der Prozessor etwa 44 seiner 63 Zyklen)
Zeile 256 ─── die letzte Zeile des Multiplexers
          ─── Hauptprogramm: neue Stellen, und show() sortiert sie für das nächste Bild
```

## Die Kreise

![Die Tabelle der 64 Sinuswerte, die zwei Ringe auf dem Bildschirm und ihre Größen aus Verschiebungen](pictures/de/circle.svg)

Der Kreis kommt aus einer Tabelle von Sinuswerten, sein Radius aus Verschiebungen: `(cos * 5) >> 2` ist
cos × 1,25. Der 6502 kann nicht dividieren; ein `/ 4` auf einer Zahl mit Vorzeichen wird eine Schleife von
Hunderten Zyklen.

## Das Programm, Stück für Stück

```rust
static TABLE: [Raster; 1] = [fx::multiplexer(256)];
```

Der Eintrag des Multiplexers in der Rastertabelle. Sein Interrupt kommt bei Zeile 8 und schreibt die ersten 8
Bälle; dann bestellt er weitere Interrupts für sich, bis Zeile 256, den unteren Rahmen.

```rust
static SINE: [i8; 64] = {
    let quarter: [i8; 17] = [0, 6, 12, 18, 24, 30, 35, 40, 45, 49, 53, 56, 59, 61, 62, 63, 64];
    let mut t = [0; 64];
    let mut i = 0;
    while i < 16 {
        t[i] = quarter[i];
        t[16 + i] = quarter[16 - i];
        t[32 + i] = -quarter[i];
        t[48 + i] = -quarter[16 - i];
        i += 1;
    }
    t
};
```

- 64 Schritte sind ein Kreis; der Sinus von Schritt `a` ist `SINE[a]`, -64 bis 64.
- `quarter` geht von 0 hinauf bis 64, ein Viertelkreis. Die Schleife setzt es an vier Stellen: steigend,
  fallend (gespiegelt), und dieselben zwei unter 0.
- Berechnet, während das Programm übersetzt wird; der C64 liest es nur.

```rust
fn sin(a: usize) -> i16 {
    SINE[a % 64] as i16
}

fn cos(a: usize) -> i16 {
    SINE[(a + 16) % 64] as i16
}
```

`% 64` lässt den Winkel immer wieder herumgehen; der Kosinus ist der Sinus ein Viertel, 16 Schritte, weiter.

```rust
let shapes = BALL.load().shapes();
let mut sprites = fx::Multiplexer::new();
for n in 0..BALLS {
    sprites.set_shape(n, shapes, 0);
    sprites.set_color(n, COLORS[n as usize % 8]);
}
```

- Zuerst die Formen: Sie zu laden kann den Textbildschirm verschieben, und der Multiplexer muss wissen, wo er
  ist (er schreibt die Nummern der Formen an das Ende des Bildschirms).
- `Multiplexer::new()`: 32 eigene Sprites, alle versteckt. Unsere bekommen die Form 0 des Balls und eine Farbe.

```rust
let mut time = 0usize;
loop {
    vic::wait_frames(1);
    time = (time + 1) % 64;
    for n in 0..BALLS as usize {
        let (angle, shift) = if n < 16 { (time + n * 4, 2) } else { (128 - time % 64 + n * 8, 3) };
        let x = 148 + ((cos(angle) * 5) >> shift);
        let y = 90 + ((sin(angle) * 4) >> shift);
        sprites.move_to(n as u8, x, y);
    }
    sprites.show();
}
```

- `time` zählt 0 bis 63 und wieder von vorn: Die Ringe brauchen es nur als Schritt des Kreises. (Endlos
  weiterzuzählen ginge schief: Auf dem C64 hat ein `usize` 16 Bits, und nach 22 Minuten hielte `time + 1` das
  Programm an.)
- Die äußeren 16 Bälle sind 4 Schritte auseinander, 64 in allen: ein Kreis, der sich mit `time` dreht. Die
  inneren 8 sind 8 auseinander und drehen sich andersherum, `- time`; `128` hält die Zahl über 0, wie ein
  `usize` es muss.
- `>> 2` teilt durch 4: 80 Punkte quer und 64 Zeilen hoch. `>> 3` teilt durch 8: Der innere Ring ist halb so
  groß.
- `(148, 90)`: die Mitte der Ringe. Die Mitte eines Balls ist 12 Punkte rechts und 10 unter seinem Platz, also
  kreisen die Bälle um (160, 100), die Mitte des Bildschirms.
- `move_to` merkt sich nur den Platz; `show()` sortiert alle und plant das nächste Bild.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| die neue Stelle eines Sprites, bevor der VIC sie braucht | Assembler des SDK (`c64-fx`, `asm/mux.s`) | der VIC wird mit einem Sprite bei einer Zeile fertig; ein paar Zeilen zu spät, und es wird doppelt oder gar nicht gezeichnet |
| 24 Bälle sortieren | das SDK, in `show()` | einmal pro Bild |
| wohin die Bälle gehen | Rust | einmal pro Bild |

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `fx::multiplexer(end)` | der Eintrag der Rastertabelle, der die Sprites schreibt, bis Zeile `end` |
| `fx::Multiplexer::new()` | 32 eigene Sprites, alle versteckt |
| `set_shape(n, shapes, frame)`, `set_color(n, color)` | Form und Farbe eines Sprites |
| `move_to(n, x, y)` | der Platz eines Sprites, von der linken oberen Ecke des Bildschirms |
| `show()` | sortiert, plant das nächste Bild, gibt zurück, wie viele es zeigt |
| `BALL.load().shapes()` | die Form aus `assets/balls.sprites.ron` |
| `irq::start_stable_timer`, `irq::set_rasters` | die Rastertabelle mit genauen Zeiten |
| `vic::wait_frames(1)` | wartet auf das nächste Bild |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$D000`–`$D010` | die Plätze der 8 Sprites, während des Bildes immer wieder geschrieben |
| `$D027`–`$D02E` | ihre Farben |
| Bildschirm + `$3F8` | die Nummern ihrer Formen, die letzten 8 Bytes des Bildschirms (1 KB), wo auch immer das Laden der Formen ihn hingelegt hat |

## Probier das

- **32 Bälle**: `BALLS = 32`, und der innere Ring 16 Bälle 4 Schritte auseinander (`n * 4`). Jetzt teilen sich
  bis zu 9 Bälle eine Zeile, und manche flackern. Gib aus, was `show()` zurückgibt.
- **Beide Ringe in dieselbe Richtung**: `time + n * 8` für den inneren.
- **Eine andere Form** für jeden Ball aus dem Sprite-Editor: Füg `balls.sprites.ron` Bilder hinzu und gib
  `set_shape` ein anderes.
- **Ein flacherer Ring**: `(sin(angle) * 2) >> shift`: Mehr Bälle teilen sich Zeilen. Wann flackert der erste?

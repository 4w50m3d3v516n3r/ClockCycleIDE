# Sprite-Multiplexer

24 Bälle in zwei Ringen, auf den 8 Sprites des VIC: der klassische Trick der Actionspiele.

![Was es zeigt](picture.png)

## Wie es funktioniert

Der VIC zeichnet ein Sprite auf den 21 Zeilen unter seinem Y. Dann ist er damit fertig, und wenn jemand das
Y des Sprites auf eine Stelle weiter unten ändert, und sein X, seine Farbe und Form, zeichnet der VIC es dort noch einmal. Ein
**Multiplexer** tut das die ganze Zeit: Er sortiert die Bälle von oben nach unten, gibt die ersten 8 den 8
Sprites, und jeden nächsten Ball dem Sprite, das gerade mit dem Ball 8 Plätze über ihm fertig ist, mit
Interrupts bei den richtigen Zeilen.

Das geht, solange nicht mehr als 8 Bälle eine Zeile teilen, und solange ein Sprite früh genug frei ist:
Den nächsten Ball hineinzuschreiben dauert zwei oder drei Zeilen. `show()` plant jedes Bild so und lässt
einen Ball weg, der zu spät käme; er fehlt in diesem Bild. Wo zu viele zusammentreffen, flackern die untersten.
Schau im Bild auf die linke und rechte Seite des Rings, wo die Bälle übereinander liegen.

## Zeiten

```text
Zeile   8 ─── der Multiplexer: die ersten 8 Bälle in die 8 Sprites
          ─── Interrupts den Bildschirm hinab: Jedes Mal, wenn ein Sprite fertig ist, nimmt der nächste Ball es
              (mit 8 Sprites in einer Zeile behält der Prozessor etwa 44 seiner 63 Zyklen)
Zeile 256 ─── die letzte Zeile des Multiplexers
          ─── Hauptprogramm: neue Stellen, und show() sortiert sie für das nächste Bild
```

## Der Code

```rust
static TABLE: [Raster; 1] = [fx::multiplexer(256)];

let shapes = BALL.load().shapes();        // zuerst: es kann den Bildschirm verschieben
let mut sprites = fx::Multiplexer::new();
sprites.set_shape(n, shapes, 0);
sprites.set_color(n, COLORS[n as usize % 8]);

sprites.move_to(n as u8, x, y);           // für jeden der 24
sprites.show();                           // sortiert, für das nächste Bild
```

Der Kreis kommt aus einer Sinustabelle, und sein Radius aus Verschiebungen: `(cos * 5) >> 2` ist cos × 1,25.
Der 6502 kann nicht dividieren; ein `/ 4` auf einer Zahl mit Vorzeichen wird eine Schleife von Hunderten von Zyklen.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| die neue Stelle eines Sprites, bevor der VIC sie braucht | dem Assembler des SDK (`c64-fx`, `asm/mux.s`) | der VIC wird bei einer Zeile mit einem Sprite fertig; ein paar Zeilen zu spät, und es wird doppelt oder gar nicht gezeichnet |
| 24 Bälle sortieren | das SDK, in `show()` | einmal pro Bild |
| wohin die Bälle gehen | Rust | einmal pro Bild |

## Probier das

- 32 Bälle: `fx::MULTIPLEXED` ist das meiste.
- Lass beide Ringe in dieselbe Richtung drehen: Flackern sie weniger?
- Gib jedem Ball eine andere Form aus dem Sprite-Editor.

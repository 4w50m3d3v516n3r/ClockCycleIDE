# Weicher Scroller

Eine Textzeile gleitet von rechts nach links, ein Punkt in jedem Bild, während der Rest des
Bildschirms stillsteht. Der älteste Effekt der Demoszene.

![Was es zeigt](picture.png)

## Wie es funktioniert

Der VIC kann den ganzen Bildschirm 0 bis 7 Punkte zur Seite schieben (`$D016`, Bits 0 bis 2). Die Zeile des Scrollers
bekommt mit zwei Raster-Interrupts ihren eigenen Wert: zwei Rasterzeilen über ihr wird das feine Scrollen das des
Scrollers, zwei Rasterzeilen unter ihr wieder 0. So bewegt sich nur diese Zeile.

7, 6, 5 ... 0 Punkte: Dann rücken die Zeichen der Zeile im Speicher eine Stelle nach links, das nächste
Zeichen des Texts kommt rechts herein, und das feine Scrollen beginnt wieder bei 7. Das ist
`Scroller::advance`: Es gibt das feine Scrollen und schiebt die Zeichen, wenn es Zeit ist.

Die Farben wandern nicht mit den Zeichen: Sie gehören zu den Stellen. Deshalb werden die Buchstaben an
beiden Rändern dunkler.

## Zeiten

```text
Zeile 209 ─── $D016: die 0 bis 7 des Scrollers   (Copper-Liste)
Zeile 211 ┬── Textzeile 20: der Scroller
Zeile 218 ┴
Zeile 221 ─── $D016: 0, für den Rest              (Copper-Liste)
Zeile 227 ─── Hauptprogramm: der nächste Wert, und jedes 8. Bild rücken die Zeichen eine Stelle
```

## Der Code

```rust
static LIST: Copper<2> = Copper::new([
    copper::scroll_x(FIRST_LINE - 2, 7),
    copper::scroll_x(FIRST_LINE + 10, 0),
]);

loop {
    vic::wait_line(FIRST_LINE + 16);   // der Strahl ist unter der Zeile
    let fine = scroller.advance(1);     // 1 Punkt; jedes 8. Mal rücken die Zeichen
    LIST.set(0, copper::scroll_x(FIRST_LINE - 2, fine));
}
```

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| `$D016` bei den Rasterzeilen der Zeile | dem Assembler des SDK | innerhalb einer Rasterzeile; ein paar Zyklen zu spät ginge hier, aber der Copper ist ohnehin genau |
| 39 Zeichen verschieben | Rust (`Scroller::step`), mit der Kopierroutine des SDK | 39 Bytes, einmal in 8 Bildern: keine Eile |
| der Text, das Tempo | Rust | einmal pro Bild |

## Probier das

- `scroller.advance(2)`: doppelt so schnell. Bis 8 geht es.
- Ein zweiter Scroller in einer anderen Zeile, in die andere Richtung: Er braucht seine eigenen zwei Einträge.
- Leg den Scroller in einen Rasterbalken: `copper::background_bar` hinter seiner Zeile.

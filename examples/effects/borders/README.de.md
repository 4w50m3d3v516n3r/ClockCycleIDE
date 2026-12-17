# Offene Ränder

Bälle im Rahmen, wo der C64 nichts zeigen kann: über dem Text, darunter, vom linken Rand des
Bilds bis zum rechten.

![Was es zeigt](picture.png)

## Wie es funktioniert

Der Rahmen ist keine Wand, sondern ein Schalter im VIC. Bei Zeile 251 vergleicht er: Ist der Bildschirm 25 Zeilen hoch
(dann beginnt hier der Rahmen)? Ist der Bildschirm in diesem Moment 24 Zeilen hoch, hat der VIC schon bei Zeile
247 verglichen, es dort auch verpasst, und schaltet den Rahmen nie ein: Er bleibt aus für den Rest des
Bilds und über dem Text des nächsten. Der Trick: zwischen Zeile 247 und 251 auf 24 Zeilen schalten, und
später zurück auf 25. Das öffnet den Rahmen **oben und unten**.

Die **Seiten** gehen genauso, Zeile für Zeile: Der VIC schaltet den seitlichen Rahmen am rechten Rand des
Texts ein, bei X 344 mit 40 Spalten, bei X 335 mit 38. Wird im Zyklus zwischen beiden auf 38 Spalten geschaltet, verpasst er
beide. Also schaltet das Programm in jeder Zeile des unteren
Rahmens auf 38 Spalten und zurück, jedes Mal im selben Zyklus.

Im offenen Rahmen zeichnet der VIC Sprites und die Hintergrundfarbe; im Textmodus auch das letzte Byte der Bank,
`$3FFF`, als Muster schwarzer Punkte, das auf schwarzem Hintergrund niemand sieht. Das Y eines Sprites hat 8 Bit, aber ein
europäisches Bild hat 312 Zeilen: Ein Ball bei Y 12 wird bei Zeile 13 gezeichnet, im oberen Rahmen, und noch einmal bei
Zeile 269, im unteren. Jeder Ball ist zweimal da.

## Zeiten

```text
Zeile 241 ─── der Interrupt; er bereitet sich vor
Zeile 248 ─── an seinem Ende: 24 Zeilen, also verpasst der VIC Zeile 251
Zeile 251 ┬── kein Rahmen: ab hier Sprites und die Hintergrundfarbe
          │   jede Zeile: 38 Spalten in einem genauen Zyklus, wieder 40 → die Seiten bleiben offen
Zeile  47 ┴── (des nächsten Bilds) die seitlichen Rahmen schließen sich; der Text beginnt bei 51
Zeile 100 ─── das Hauptprogramm: die Stellen der Bälle
```

## Der Code

```rust
// Ein Eintrag macht alles, für so viele Zeilen wie möglich.
static TABLE: [Raster; 1] = [fx::open_borders(fx::MOST_SIDE_LINES)];

irq::start_stable_timer();   // die seitlichen Rahmen brauchen in jeder Zeile denselben Zyklus
irq::set_rasters(&TABLE);

// Die Bälle gehen direkt in die Register des VIC: X 0 bis 399, Y 0 bis 255.
vic::set_sprite_pos(*sprite, x, y);
```

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| 24 Zeilen bei der richtigen Rasterzeile | dem Assembler des SDK (`c64-fx`, `asm/borders.s`) | zwischen Zeile 247 und 251, in jedem Bild |
| 38 Spalten in jeder Seitenzeile | dem Assembler des SDK | ein genauer Zyklus in jeder Zeile; einen Zyklus zu spät, und der Rahmen ist zurück |
| der stabile Anfang | dem Assembler des SDK (`c64-irq`) | ein Interrupt beginnt bis zu 7 Zyklen zu spät |
| wo die Bälle sind | Rust, einmal pro Bild | in den Zeilen des Texts ist Zeit |

Das Hauptprogramm verliert seine Zeit von Zeile 241 bis 252, und mit seitlichen Rahmen bis zu deren letzter Zeile,
Zeile 47 des nächsten Bilds. Das ist der Preis dieses Effekts.

## Probier das

- `fx::open_borders(0)`: nur oben und unten. Die Bälle verschwinden an den Seiten, der Prozessor hat
  mehr Zeit.
- Ein blauer Hintergrund: Was zeigt der VIC dann im offenen Rahmen?
- Lass die Bälle von den Rändern des Bilds abprallen, statt durchzufliegen.

# DYSP: different Y sprite positions

Acht Bälle wellen sich durch das Bild, aus dem Bildschirm in den linken Rahmen, quer zurück und hinaus in den
rechten, jeder auf seiner eigenen Höhe, als gäbe es den Rahmen des C64 nicht.

![Was es zeigt](picture.png)

## Wie es funktioniert

Die seitlichen Rahmen verbergen alles außerhalb der 320 Punkte des Bildschirms, auch Sprites. Sie öffnen sich, wenn das Programm
in Zyklus 55 einer Zeile von 40 auf 38 Spalten schaltet: Der VIC verpasst dann die Kante, an der er den Rahmen schließen würde. Für
Sprites auf jeder Höhe muss das in **jeder Zeile** geschehen, die sie kreuzen.

Zwei Dinge stehen im Weg:

- **Bad Lines.** Alle 8 Zeilen beginnt der VIC eine Textzeile und hält den Prozessor 40 Zyklen an: Kein Schreiben würde
  in Zyklus 55 landen. Also hat das Band keine Textzeilen: In jeder Zeile wechselt das senkrechte Scrollen auf einen Wert, der zu keiner
  Zeile in der Nähe passt, der Trick von [FLD](../fld/README.de.md).
- **Die Zyklen der Sprites.** Jedes Sprite in einer Zeile nimmt 2 Zyklen davon, und welche Sprites in einer Zeile sind, ändert sich mit
  jedem Bild. `fx::open_sides` misst, statt zu zählen: Es liest den Timer des CIA, der mit dem Strahl läuft, und
  springt in eine Rutsche aus Befehlen zu 2 Zyklen, sodass es in Zyklus 50 landet, was die Sprites auch genommen haben.

## Zeiten

```text
Zeile  51 ─── Textzeilen 0 bis 2
Zeile  75 ▓▓▓ das Band, 160 Zeilen: in jeder das Scrollen ($D011) und 40 → 38 → 40 Spalten ($D016)
Zeile 236 ─── Textzeilen 3 und 4
Zeile 240 ─── Hauptprogramm: die Stellen der Bälle für das nächste Bild
Zeile 258 ─── senkrechtes Scrollen zurück auf 3
```

## Der Code

```rust
static LIST: Copper<2> = Copper::new([fx::open_sides(75, 160), copper::scroll_y(258, 3)]);

        vic::wait_line(240);
            vic::set_sprite_pos(s, x, y);
```

Ein Sprite bei X 0 ist im linken Rahmen, bei X 344 im rechten. Der VIC zeigt im Band das letzte Byte seines Speichers,
also legt das Programm eine 0 nach `$3FFF`.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| das Band, Zeile für Zeile | dem Assembler des SDK (`c64-fx`, `asm/sides.s`) | ein Schreiben in Zyklus 55 jeder Zeile, was die Sprites auch nehmen |
| die Stellen der Bälle | Rust | einmal pro Bild, unter dem Band |

Nach dem Beispiel `dysp` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/dysp.md`.

## Probier das

- Mach das Band kürzer, `fx::open_sides(75, 80)`, und sieh die Bälle verschwinden, wo die Rahmen wieder geschlossen sind.
- In Y gedehnte Bälle: `vic::SPRITE_EXPAND_Y`. Die Rutsche misst sie auch.
- Andere Wellen: `SIDE1`, `SIDE2` und `UP_DOWN` sind `fx::sine(middle, amplitude)`.

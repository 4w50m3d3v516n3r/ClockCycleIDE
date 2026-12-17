# FLI-Bild

Ein Bild mit eigenen Farben in jeder Zeile: ein Foto, im Bildeditor mit dem Modus
**FLI** umgewandelt. Öffne `assets/sunset.picture.ron`, um es dort zu sehen.

![Was es zeigt](picture.png)

## Wie es funktioniert

Im Multicolor-Bitmap-Modus hat jedes Feld von 4 × 8 Punkten zwei Farben aus dem Bildschirmspeicher, eine aus dem
Farb-RAM und den Hintergrund. Der VIC liest den Bildschirmspeicher einmal in 8 Zeilen, in einer **Bad Line**. FLI
(*flexible line interpretation*) macht jede Zeile zu einer Bad Line: In jeder Zeile ändert das Programm das
senkrechte Scrollen, sodass der VIC glaubt, eine neue Textzeile beginne, und zeigt ihm einen anderen Bildschirm. Mit 8
Bildschirmen, einem für jede Rasterzeile einer Textzeile, hat jedes Feld seine zwei Farben für jede Zeile: 4 × 1 Punkte statt
4 × 8.

Der Preis: In jeder erzwungenen Bad Line beginnt der VIC 3 Zeichen zu spät, ihre Farben zu lesen. Die
linken 24 Punkte jeder Zeile außer der ersten können keine eigenen Farben haben: FLI zeigt dort den
Hintergrund der Zeile, hellgrau und andere, wo die Farben des Bilds fehlen. Das ist der **FLI-Bug**,
der Streifen links. Der Bildeditor zeichnet Linien darüber und lässt ihn so. Die letzten drei Zeilen
behalten die Farben der Zeile über ihnen: Der VIC liest dort keine neuen.

## Zeiten

```text
Zeile  43 ─── der Interrupt; er bereitet sich vor und wird stabil
Zeile  51 ┬── ab hier jede Zeile:
          │     $D011: das Scrollen der nächsten Zeile → eine Bad Line
          │     $D018: der nächste von 8 Bildschirmen
          │     (jede Änderung im selben Zyklus ihrer Zeile)
Zeile 250 ┴── das Bild ist fertig
Zeile 252 ─── ab hier könnte eine Rastertabelle ihren nächsten Eintrag haben (zum Beispiel Musik)
```

## Speicher

| Adresse | Was |
|---|---|
| `$C000`–`$DFFF` | 8 Bildschirme mit 1000 Farben |
| `$E000`–`$FF3F` | die Punkte |
| `$D800` | das Farb-RAM: eine weitere Farbe für jedes Feld, in allen Zeilen gleich |

Das ist ganz `$C000` bis `$FFFF`, deshalb sagt das Programm `c64::main!(start, stack_top = 0xC000)`: Sein Stack
liegt darunter. Die Datei des Bilds wird woanders hin geladen und an ihre Stelle kopiert, bei ausgeschaltetem Bildschirm: Ein
Programm mit FLI hat etwa 28 KB für sich.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| zwei Register in jeder von 200 Zeilen | dem Assembler des SDK (`c64-fx`) | in einem genauen Zyklus pro Zeile; einen Zyklus zu spät, und die Zeile zeigt die falschen Farben |
| das Bild an seine Stelle kopieren | Rust, einmal | keine Eile |

## Probier das

- Wandle im Bildeditor ein anderes Foto um, Modus FLI, und erstelle noch einmal.
- Vergleich es mit demselben Foto in Multicolor, wie im Grundlagen-Beispiel `bitmap`.
- AFLI: Hires-FLI, zwei Farben pro 8 × 1 Punkte. Der Bildeditor hat es auch als Modus.

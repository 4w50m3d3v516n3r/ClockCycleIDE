# FLI-Bild

Ein Bild mit eigenen Farben in jeder Zeile: ein Foto, im Bildeditor mit dem Modus
**FLI** umgewandelt. Öffne `assets/sunset.picture.ron`, um es dort zu sehen.

![Was es zeigt](picture.png)

**Was du hier lernst:** wo ein Multicolor-Bild seine Farben hat, was eine Bad Line ist, wie das Ändern zweier
Register in jeder Zeile jeder Zeile eigene Farben gibt, was das kostet (der FLI-Bug, zwei Drittel des
Prozessors, die ganzen letzten 16 KB) und warum das Programm seinen Stack verlegt.

## Wie es funktioniert

Im Multicolor-Bitmap-Modus hat jedes Feld von 4 × 8 Punkten zwei Farben aus dem Bildschirmspeicher, eine aus
dem Farb-RAM und den Hintergrund. Der VIC liest den Bildschirmspeicher einmal in 8 Zeilen, in einer **Bad
Line**. FLI (*flexible line interpretation*) macht jede Zeile zu einer Bad Line: In jeder Zeile ändert das
Programm das senkrechte Scrollen, sodass der VIC glaubt, eine neue Textzeile beginne, und zeigt ihm einen
anderen Bildschirm. Mit 8 Bildschirmen, einem für jede Rasterzeile einer Textzeile, hat jedes Feld seine zwei
Farben für jede Zeile: 4 × 1 Punkte statt 4 × 8.

![Ein Feld des Sonnenuntergangs, 4 Punkte und 8 Zeilen, mit dem Bildschirm-Byte jeder Zeile, ihrem Hintergrund und dem Farb-RAM](pictures/de/block.svg)

Der Preis: In jeder erzwungenen Bad Line beginnt der VIC 3 Zeichen zu spät, ihre Farben zu lesen. In den
linken 24 Punkten jeder Zeile außer der ersten kommt nur der Hintergrund der Zeile richtig heraus; andere
Farben werden hellgrau oder etwas anderes. Das ist der **FLI-Bug**, der Streifen links. Der Bildeditor
zeichnet Linien darüber und gibt seinen Punkten den Hintergrund der Zeile. Die letzten drei Zeilen behalten
die Farben der Zeile über ihnen: Der VIC liest dort keine neuen.

![Die Zeilen 51 bis 59 und 247 bis 250 mit den zwei Registern, eine Zeile in Zyklen, und der Speicher](pictures/de/trick.svg)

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

## Das Programm, Stück für Stück

```rust
c64::main!(start, stack_top = 0xC000);
```

Der Stack eines Rust-Programms wächst sonst von `$D000` abwärts. Das Bild braucht ganz `$C000` bis `$FFFF`,
also beginnt der Stack darunter, und das Programm hat 4 KB weniger. Ohne diese Zeile hält `show()` das
Programm mit einer Meldung an, die das sagt.

```rust
assets::sunset::PICTURE.show();
loop {}
```

- `PICTURE` kommt aus `assets/sunset.picture.ron`: Die IDE schreibt es als FLI-Graph-Datei ins Programm,
  17.474 Bytes: ein Hintergrund für jede Zeile, das Farb-RAM, 8 Bildschirme und die Punkte.
- `show()` kopiert das Bild an seinen Platz, mit ausgeschaltetem Bildschirm für etwa 22 Bilder, schaltet den
  VIC darauf und startet die Rastertabelle mit dem Eintrag für FLI (`fx::fli()`).
- `loop {}`: Der Interrupt macht ab jetzt die ganze Arbeit. Ein Programm mit mehr zu tun tut es hier, im
  Drittel der Zeit, das bleibt.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| zwei Register in jeder von 200 Zeilen | dem Assembler des SDK (`c64-fx`) | in einem genauen Zyklus pro Zeile; einen Zyklus zu spät, und die Zeile zeigt die falschen Farben |
| das Bild an seine Stelle kopieren | Rust, einmal | keine Eile |

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `c64::main!(start, stack_top = 0xC000)` | der Anfang des Programms, mit seinem Stack unter dem Bild |
| `assets::sunset::PICTURE.show()` | das Bild an seinem Platz, und die Rastertabelle mit `fx::fli()` |
| `fx::Fli` | ein FLI- oder AFLI-Bild aus den Bytes seiner Datei; `PICTURE` hält eines |
| `fx::fli()` | der Eintrag der Rastertabelle, der den VIC in den Zeilen 43 bis 250 überlistet |
| `irq::start_stable_timer`, `irq::set_rasters` | was `show()` aufruft, um ihn zu starten |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$C000`–`$DFFF` | 8 Bildschirme mit 1000 Farben |
| `$E000`–`$FF3F` | die Punkte |
| `$D800` | das Farb-RAM: eine weitere Farbe für jedes Feld, in allen Zeilen gleich |

Das ist ganz `$C000` bis `$FFFF`, deshalb sagt das Programm `c64::main!(start, stack_top = 0xC000)`: Sein Stack
liegt darunter. Die Datei des Bilds wird woanders hin geladen und an ihre Stelle kopiert, bei ausgeschaltetem
Bildschirm: Ein Programm mit FLI hat etwa 28 KB für sich.

## Probier das

- **Ein anderes Foto**: Wandle es im Bildeditor um, Modus FLI, und erstelle noch einmal.
- **Vergleich**: dasselbe Foto in Multicolor, wie im Grundlagen-Beispiel *bitmap*. Wo gewinnt FLI?
- **AFLI**: Hires-FLI, zwei Farben pro 8 × 1 Punkte. Der Bildeditor hat es auch als Modus, und `show()` nimmt es.
- **Musik daneben**: eine eigene Rastertabelle mit `fx::fli()` zuerst und der Musik ab Zeile 252, und
  `PICTURE.place()` statt `show()`.

+++
id = "split"
title = "Zeile für Zeile"
sdk = "0.1"
requires = ["frames"]
minutes = 25
+++

Der VIC zeichnet das Bild nicht auf einmal. Er zeichnet es wie ein Fernseher früher, eine Zeile nach der anderen von
oben, 312 Zeilen in jedem Frame auf einem PAL-C64, und jede Zeile in 63 Takten des Prozessors. Welche Zeile er
gerade zeichnet, die *Rasterzeile*, steht in seinen Registern, und ein Programm kann auf eine Zeile warten.

## Die Farbe mittendrin wechseln

Was der VIC zeichnet, hängt von seinen Registern in dem Moment ab, in dem er zeichnet. Ein Programm, das eine neue
Hintergrundfarbe schreibt, wenn der VIC bei Zeile 150 ist, ändert nur den unteren Teil des Bilds:

```rust
        vic::wait_line(150);
        vic::BACKGROUND0.write(Color::Blue);
```

Der Bildschirm mit seinen 25 Textzeilen beginnt bei Zeile 51 und endet bei Zeile 250. Darunter und darüber wird der Rahmen
gezeichnet, und der Prozessor hat Zeit für den Rest des Frames.

```quiz
ask = "value"
question = "In welcher Rasterzeile beginnt Textzeile 10? Die Textzeilen zählen ab 0, und jede ist 8 Rasterzeilen hoch."
code = "The screen's first line: 51"
answer = 131
why = "Der Bildschirm beginnt bei Zeile 51, und vor Textzeile 10 kommen 10 Textzeilen zu je 8 Rasterzeilen: 51 + 80 = 131."
```

## Zweimal in jedem Frame

Wenn das Programm die Farbe bei Zeile 150 wechselt und nie zurück, ist sie von dort bis zum nächsten Frame blau,
und den ganzen nächsten hindurch: Der ganze Bildschirm ist blau. Für eine Teilung muss es auch die Farbe des oberen Teils setzen,
in jedem Frame, bevor der VIC ihn wieder zeichnet.

## Du bist dran

Der Hintergrund wird bei Zeile 150 blau, aber der ganze Bildschirm ist blau. Mach den **oberen Teil schwarz**: schwarz
über Zeile 150, blau darunter, in jedem Frame.

```exercise
hints = [
    "Eine Zeile außerhalb des Bildschirms ist ein guter Moment für die Farbe des oberen Teils: vic::wait_line(0) oder 251.",
    "In der Schleife: vic::wait_line(0); vic::BACKGROUND0.write(Color::Black); und dann die zwei Zeilen, die dort stehen.",
]
```

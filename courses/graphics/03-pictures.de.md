+++
id = "pictures"
title = "Ein ganzes Bild"
sdk = "0.1"
requires = ["first-program"]
minutes = 15
+++

Der Textmodus zeigt Zeichen, jedes 8 × 8 Punkte. Im *Bitmap-Modus* kann jeder Punkt des Bildschirms für sich
gesetzt werden: 320 × 200 Punkte, oder 160 × 200 in *Multicolor*, wo jeder Punkt doppelt so breit ist und eine von
vier Farben in jedem Feld von 8 × 8 haben kann. Der Bildeditor der IDE macht solche Bilder und kennt die Regeln jedes
Modus: Er lässt dich nie zeichnen, was der C64 nicht zeigen kann.

## Vom Bildeditor ins Programm

Ein Bild in `assets/title.picture.ron` wird zu `assets::title::PICTURE`. Ein Aufruf zeigt es: Er kopiert die
Punkte und Farben dorthin, wo der VIC sie findet, und schaltet den VIC in den Modus des Bilds.

```rust
    assets::title::PICTURE.show();
```

## Was den Modus schaltet

Zwei Bits des VIC sagen, was er zeichnet: Bit 5 von $D011 für den Bitmap-Modus, Bit 4 von $D016 für Multicolor.

```quiz
ask = "choice"
question = "Ein Multicolor-Bild: Wie viele Punkte breit ist es, so wie der VIC es zeichnet?"
choices = ["320", "160", "40"]
answer = 1
why = "Jeder Multicolor-Punkt ist zwei Punkte des Bildschirms breit, also füllen 160 davon die 320 Punkte einer Zeile. Dafür kann jeder eine von 4 Farben in seinem Feld haben statt 2."
```

## Du bist dran

Das Programm schreibt eine Zeile, wo das Bild sein soll. Lass es **das Bild zeigen**, den Sonnenuntergang in
`assets/title.picture.ron`, und dann für immer warten.

```exercise
hints = [
    "Das Bild ist assets::title::PICTURE; es braucht mod assets; ganz oben.",
    "assets::title::PICTURE.show(); und dann loop {}",
]
```

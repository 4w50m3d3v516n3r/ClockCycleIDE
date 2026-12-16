+++
id = "moving"
title = "Fliegen"
sdk = "0.1"
requires = ["first-sprite", "frames"]
minutes = 25
+++

Ein Sprite bewegt sich, wenn sich sein Platz von Frame zu Frame ändert. Die Schleife eines Spiels wartet auf den nächsten Frame, bewegt
alles ein wenig und wartet wieder: 2 Punkte pro Frame sind 100 Punkte pro Sekunde.

## Ein Schritt pro Frame

`move_by(dx, dy)` bewegt eine Figur von dort, wo sie ist; `move_to(x, y)` stellt sie woandershin. `x()` sagt, wo
sie gerade ist. In einer Schleife, die auf jeden Frame wartet:

```rust
    loop {
        vic::wait_frames(1);
        bird.move_by(2, 0);
    }
```

## Flattern

Ein Sprite im Editor kann mehrere eigene Einzelbilder haben, die Bilder einer Animation, und sagt, wie lange
jedes bleibt (`hold`) und in welcher Reihenfolge sie kommen. `animate()` geht in dieser Animation einen Schritt weiter;
einmal pro Frame aufgerufen, schlägt der Vogel mit den Flügeln.

```quiz
ask = "choice"
question = "Die Schleife ruft move_by(2, 0) auf, aber nicht vic::wait_frames(1). Was siehst du?"
choices = [
    "Der Vogel fliegt genauso schnell",
    "Der Vogel ist sofort weg: Die Schleife läuft in jedem Frame viele Male",
    "Der Vogel bewegt sich nicht: Der VIC bewegt Sprites nur zwischen Frames",
]
answer = 1
why = "Ohne Warten läuft die Schleife so schnell, wie der Prozessor kann, viele Male pro Bild: Der Vogel ist vom Bildschirm, bevor du ihn siehst."
```

## Rechts hinaus, links herein

Eine Figur ist unsichtbar, wenn sie außerhalb des Bildschirms ist; das SDK versteckt das Sprite dann. Wenn der Vogel
über den rechten Rand hinaus ist, `x()` größer als 330, stellt `move_to(-24, 70)` ihn knapp links vom Bildschirm hin, von wo er
wieder hereinfliegt.

## Du bist dran

Der Vogel steht bei 0, 70. Lass ihn **nach rechts fliegen**, 2 Punkte pro Frame, **mit den Flügeln schlagen** und
von links zurückkommen, nachdem er den Bildschirm rechts verlassen hat.

```exercise
hints = [
    "In der Schleife, nach vic::wait_frames(1): bird.move_by(2, 0); und bird.animate();",
    "if bird.x() > 330 { bird.move_to(-24, 70); } holt ihn zurück.",
]
```

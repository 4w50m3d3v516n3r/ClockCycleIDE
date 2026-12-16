+++
id = "collisions"
title = "Zusammenstöße"
sdk = "0.1"
requires = ["falling"]
minutes = 20
+++

Ein Spiel muss wissen, wann sich zwei Dinge treffen: der Spieler und eine Münze, ein Schuss und ein Gegner. Zwei Figuren *berühren* sich,
wenn ein Punkt der einen auf einem Punkt der anderen liegt: ihre Bilder, nicht die Kästen um sie herum.

## touches

`a.touches(&b)` sagt, ob sich die Figuren `a` und `b` an ihren jetzigen Plätzen berühren. Eine versteckte Figur berührt
niemanden. Einmal pro Frame gefragt, ist es die Regel des Spiels für alles, was sich trifft:

```rust
        if ball.touches(&bird) {
            bird.hide();
        }
```

```quiz
ask = "choice"
question = "Der Ball bewegt sich 2 Punkte pro Frame. Warum fragt das Spiel touches() in jedem Frame und nicht nur alle 10?"
choices = [
    "In 10 Frames bewegt sich der Ball 20 Punkte: Er kann zwischen zwei Fragen durch den Vogel fliegen",
    "touches() funktioniert nur einmal pro Frame",
    "Der VIC vergisst Zusammenstöße nach einem Frame",
]
answer = 0
why = "Ein Sprite ist 24 Punkte breit: In 10 Frames bewegt sich der Ball fast ein ganzes Sprite weit und kann am Vogel vorbei, ohne je gefragt zu werden, während sie sich berühren."
```

## Du bist dran

Der Ball fliegt nach rechts durch den Vogel. Lass den **Vogel verschwinden**, wenn der Ball ihn berührt.

```exercise
hints = [
    "In der Schleife, nachdem sich der Ball bewegt hat: if ball.touches(&bird) { ... }",
    "bird.hide(); lässt ihn verschwinden, und er berührt danach niemanden mehr.",
]
```

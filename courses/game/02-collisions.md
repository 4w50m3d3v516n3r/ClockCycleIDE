+++
id = "collisions"
title = "Collisions"
sdk = "0.1"
requires = ["falling"]
minutes = 20
+++

A game must know when two things meet: the player and a coin, a shot and an enemy. Two figures *touch*
when a dot of one is on a dot of the other: their pictures, not the boxes around them.

## touches

`a.touches(&b)` says whether the figures `a` and `b` touch at their places now. A hidden figure touches
nobody. Asked once per frame, it is the game's rule for everything that meets:

```rust
        if ball.touches(&bird) {
            bird.hide();
        }
```

```quiz
ask = "choice"
question = "The ball moves 2 dots per frame. Why does the game ask touches() in every frame, and not every 10?"
choices = [
    "In 10 frames the ball moves 20 dots: it can fly through the bird between two questions",
    "touches() only works once per frame",
    "The VIC forgets collisions after a frame",
]
answer = 0
why = "A sprite is 24 dots wide: in 10 frames the ball moves almost a whole sprite and can pass the bird without ever being asked while they touch."
```

## Your turn

The ball flies to the right through the bird. Make the **bird disappear** when the ball touches it.

```exercise
hints = [
    "In the loop, after the ball has moved: if ball.touches(&bird) { ... }",
    "bird.hide(); makes it disappear, and it doesn't touch anybody any more.",
]
```

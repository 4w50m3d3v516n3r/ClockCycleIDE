+++
id = "moving"
title = "Flying"
sdk = "0.1"
requires = ["first-sprite", "frames"]
minutes = 25
+++

A sprite moves when its place changes from frame to frame. A game's loop waits for the next frame, moves
everything a little, and waits again: 2 dots per frame are 100 dots a second.

## One step per frame

`move_by(dx, dy)` moves a figure from where it is; `move_to(x, y)` puts it somewhere new. `x()` says where
it is now. In a loop that waits for each frame:

```rust
    loop {
        vic::wait_frames(1);
        bird.move_by(2, 0);
    }
```

## Flapping

A sprite in the editor can have several frames of its own, the pictures of an animation, and says how long
each stays (`hold`) and in which order they come. `animate()` goes one step further in that animation;
called once per frame, the bird flaps its wings.

```quiz
ask = "choice"
question = "The loop calls move_by(2, 0) but not vic::wait_frames(1). What do you see?"
choices = [
    "The bird flies just as fast",
    "The bird is gone at once: the loop runs many times in each frame",
    "The bird doesn't move: the VIC only moves sprites between frames",
]
answer = 1
why = "Without waiting, the loop runs as fast as the processor can, many times per picture: the bird is off the screen before you see it."
```

## Out on the right, in on the left

A figure is invisible when it is outside the screen; the SDK hides the sprite then. When the bird is past
the right edge, `x()` greater than 330, `move_to(-24, 70)` puts it just left of the screen, from where it
flies in again.

## Your turn

The bird stands at 0, 70. Make it **fly to the right**, 2 dots per frame, **flap its wings**, and come
back from the left after it has left the screen on the right.

```exercise
hints = [
    "In the loop, after vic::wait_frames(1): bird.move_by(2, 0); and bird.animate();",
    "if bird.x() > 330 { bird.move_to(-24, 70); } brings it back.",
]
```

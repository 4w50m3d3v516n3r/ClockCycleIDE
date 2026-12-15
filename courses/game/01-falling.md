+++
id = "falling"
title = "Falling and bouncing"
sdk = "0.1"
requires = ["moving"]
minutes = 25
+++

Things in games fall as they do in the world: slowly at first, then faster. *Gravity* doesn't change
where a thing is, but how fast it moves: in each frame its speed grows a little, and its place changes by
its speed.

## Eighths of a dot

A speed of one dot per frame is already fast, and a speed that grows by one dot in each frame would be too
fast after a few frames. So the program counts in eighths of a dot: `y` and `speed` are eight times as
large as the dots on the screen, and only `y / 8` goes to the figure.

```rust
        speed += 1;
        y += speed;
```

```quiz
ask = "value"
question = "How large is y after 4 frames?"
code = """
let mut y = 0;
let mut speed = 0;
for _ in 0..4 {
    speed += 1;
    y += speed;
}"""
answer = 10
why = "The speeds are 1, 2, 3 and 4: y = 1 + 2 + 3 + 4 = 10. That's why falling looks right: the distance grows faster than the time."
```

## The floor

When the ball has reached the floor, the program puts it on the floor and its speed to 0: it lies there.
A ball bounces instead: its speed turns round, `speed = -speed`, and the same speed that brought it down
takes it up again, slower and slower, until gravity brings it back.

## Your turn

The ball falls and stays on the floor. Make it **bounce**: when it reaches the floor, it goes up again,
as high as it came from, and falls again, for ever.

```exercise
hints = [
    "Only one line changes: the one that sets the speed to 0 at the floor.",
    "speed = -speed; turns the ball round. Keep y = FLOOR * 8; so it doesn't sink into the floor.",
]
```

+++
id = "score"
title = "Keeping score"
sdk = "0.1"
requires = ["falling"]
minutes = 20
+++

A score is a number in a variable and text on the screen. The variable changes when something happens;
then the program writes the text again, at the same place, over the old one.

## Printing numbers

`print!` writes text at the cursor, and puts numbers into it as Rust's `format!` does. `{:05}` writes a
number with 5 digits, zeros in front, so the score always has the same width and covers the old one:

```rust
        screen::move_to(0, 0);
        print!("Score: {:05}", score);
```

```quiz
ask = "choice"
question = "The score was 100 and is now 95. The program writes print!(\"Score: {}\", score) at the same place. What do you see?"
choices = ["Score: 95", "Score: 950", "Score: 0095"]
answer = 1
why = "\"95\" covers only the first two digits of \"100\": the old 0 stays. {:05} writes 00095 and covers all of 00100."
```

## Your turn

The ball bounces, and the score at the top says 0. Make the game **add 10 points at each bounce** and
show the new score at once.

```exercise
hints = [
    "Where the ball turns round at the floor: score += 10; and print the score again there.",
    "screen::move_to(0, 0); print!(\"Score: {:05}\", score); writes it over the old one.",
]
```

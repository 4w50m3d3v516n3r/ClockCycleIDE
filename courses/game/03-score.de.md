+++
id = "score"
title = "Punkte zählen"
sdk = "0.1"
requires = ["falling"]
minutes = 20
+++

Ein Punktestand ist eine Zahl in einer Variablen und Text auf dem Bildschirm. Die Variable ändert sich, wenn etwas passiert;
dann schreibt das Programm den Text noch einmal, an dieselbe Stelle, über den alten.

## Zahlen schreiben

`print!` schreibt Text beim Cursor und setzt Zahlen hinein, wie Rusts `format!` es tut. `{:05}` schreibt eine
Zahl mit 5 Ziffern, vorne mit Nullen, damit der Punktestand immer gleich breit ist und den alten verdeckt:

```rust
        screen::move_to(0, 0);
        print!("Score: {:05}", score);
```

```quiz
ask = "choice"
question = "Der Punktestand war 100 und ist jetzt 95. Das Programm schreibt print!(\"Score: {}\", score) an dieselbe Stelle. Was siehst du?"
choices = ["Score: 95", "Score: 950", "Score: 0095"]
answer = 1
why = "„95“ verdeckt nur die ersten beiden Ziffern von „100“: Die alte 0 bleibt. {:05} schreibt 00095 und verdeckt ganz 00100."
```

## Du bist dran

Der Ball springt, und oben steht der Punktestand 0. Lass das Spiel **bei jedem Sprung 10 Punkte dazuzählen** und
den neuen Punktestand sofort zeigen.

```exercise
hints = [
    "Wo sich der Ball am Boden umdreht: score += 10; und dort den Punktestand noch einmal schreiben.",
    "screen::move_to(0, 0); print!(\"Score: {:05}\", score); schreibt ihn über den alten.",
]
```

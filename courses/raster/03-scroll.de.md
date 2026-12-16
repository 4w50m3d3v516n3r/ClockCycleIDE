+++
id = "scroll"
title = "Ein weicher Scroller"
sdk = "0.1"
requires = ["bars"]
minutes = 25
+++

Zeichen stehen an 40 Stellen in einer Zeile: Text, der sich um eine ganze Stelle auf einmal bewegt, springt 8 Punkte. Der VIC kann
den ganzen Bildschirm um 0 bis 7 Punkte nach rechts schieben, das *feine Scrollen* in den untersten 3 Bits von $D016.
Zusammen ergeben sie eine Textzeile, die weich läuft: 7, 6, … 0 Punkte, dann rücken die Zeichen um eine
Stelle, und es beginnt wieder bei 7.

## Nur eine Zeile

Das feine Scrollen schiebt den ganzen Bildschirm. Ein Scroller in einer Zeile braucht es nur dort: Eine Copper-Liste setzt es
für die Zeile und darunter wieder auf 0:

```rust
static LIST: Copper<2> = Copper::new([
    copper::scroll_x(FIRST_LINE - 2, 7),
    copper::scroll_x(FIRST_LINE + 10, 0),
]);
```

Das Programm ändert den ersten Eintrag in jedem Frame mit `LIST.set(0, ...)`, während der VIC unter der Zeile ist.

```quiz
ask = "value"
question = "$D016 enthält $C8, und das feine Scrollen soll 3 werden. Welcher Wert kommt nach $D016? Die anderen Bits bleiben."
code = "vic::CONTROL2 is $D016: $C8"
answer = 0xCB
why = "Das feine Scrollen sind die Bits 0 bis 2: $C8 hat dort 0. $C8 mit 3 darin ist $CB."
```

## Du bist dran

Der Scroller läuft, und der ganze Bildschirm bewegt sich mit: `vic::set_scroll_x` setzt es für alles. Lass
**nur Zeile 20 sich bewegen**, mit der Copper-Liste im Programm, die noch nicht läuft.

```exercise
hints = [
    "LIST.start(); vor der Schleife startet die Liste.",
    "In der Schleife: LIST.set(0, copper::scroll_x(FIRST_LINE - 2, fine)); statt vic::set_scroll_x(fine);",
]
```

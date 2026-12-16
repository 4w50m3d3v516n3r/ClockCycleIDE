+++
id = "falling"
title = "Fallen und springen"
sdk = "0.1"
requires = ["moving"]
minutes = 25
+++

Dinge in Spielen fallen wie in der Welt: erst langsam, dann schneller. Die *Schwerkraft* ändert nicht,
wo ein Ding ist, sondern wie schnell es sich bewegt: In jedem Frame wächst seine Geschwindigkeit ein wenig, und sein Platz ändert sich um
seine Geschwindigkeit.

## Achtel eines Punkts

Eine Geschwindigkeit von einem Punkt pro Frame ist schon schnell, und eine Geschwindigkeit, die in jedem Frame um einen Punkt wächst, wäre nach
ein paar Frames zu schnell. Darum zählt das Programm in Achteln eines Punkts: `y` und `speed` sind achtmal so
groß wie die Punkte auf dem Bildschirm, und nur `y / 8` geht an die Figur.

```rust
        speed += 1;
        y += speed;
```

```quiz
ask = "value"
question = "Wie groß ist y nach 4 Frames?"
code = """
let mut y = 0;
let mut speed = 0;
for _ in 0..4 {
    speed += 1;
    y += speed;
}"""
answer = 10
why = "Die Geschwindigkeiten sind 1, 2, 3 und 4: y = 1 + 2 + 3 + 4 = 10. Darum sieht Fallen richtig aus: Der Weg wächst schneller als die Zeit."
```

## Der Boden

Wenn der Ball den Boden erreicht hat, setzt das Programm ihn auf den Boden und seine Geschwindigkeit auf 0: Er liegt dort.
Ein Ball springt stattdessen: Seine Geschwindigkeit dreht sich um, `speed = -speed`, und dieselbe Geschwindigkeit, die ihn heruntergebracht hat,
trägt ihn wieder hinauf, immer langsamer, bis die Schwerkraft ihn zurückholt.

## Du bist dran

Der Ball fällt und bleibt auf dem Boden. Lass ihn **springen**: Wenn er den Boden erreicht, geht er wieder hinauf,
so hoch, wie er herkam, und fällt wieder, für immer.

```exercise
hints = [
    "Nur eine Zeile ändert sich: die, die am Boden die Geschwindigkeit auf 0 setzt.",
    "speed = -speed; dreht den Ball um. Behalte y = FLOOR * 8;, damit er nicht in den Boden sinkt.",
]
```

# Musik und Soundeffekte

Ein Stück aus dem Tracker spielt; die Tasten 1, 2 und 3 spielen eine Münze, einen Sprung und einen Crash darüber. Öffne
`assets/music.song.ron` im Tracker, um sie zu hören und zu ändern.

![Was es zeigt](picture.png)

## Warum es funktioniert

Der **SID** ist der Soundchip des C64: drei Stimmen, jede mit einer Wellenform, einer Tonhöhe und einer **Hüllkurve**, die
sagt, wie laut sie über die Zeit ist (Attack, Decay, Sustain, Release). Ein Abspielprogramm ändert seine Register
50-mal in der Sekunde, in einem Interrupt, während dein Programm etwas anderes tut.

Die IDE legt ihren eigenen Player mit dem Song ins Programm: `TITLE.play()` kopiert beide nach `$A000` und
startet ihn. Ein Soundeffekt nimmt sich Stimme 3, solange er klingt, und danach hat das Stück sie zurück. Deshalb hat
der Crash einen höheren Vorrang als die Münze: Eine Münze schneidet keinen Crash ab.

Der Balken zeigt, wie laut Stimme 3 gerade ist: Der SID lässt den Prozessor nur diese eine Hüllkurve lesen
(`sid::ENV3`). Am Anfang spielt das Programm den Crash einmal, damit der Balken etwas zeigt, bevor du
eine Taste drückst.

## Speicher

| Adresse | Was |
|---|---|
| `$A000`–... | der Player und der Song, unter dem BASIC-ROM; das Programm muss darunter enden |
| `$A009` | wohin die Nummer eines Effekts kommt; der Player schaut in jedem Bild dort nach |
| `$D400`–`$D41C` | die Register des SID |

## Das SDK und die IDE

| Was | Tut |
|---|---|
| `TITLE.play()` | der Song mit seinem Player; spielt von da an von selbst |
| `COIN.play()` | ein Effekt auf Stimme 3 |
| `sid::ENV3.read()` | wie laut Stimme 3 ist, 0 bis 255 |
| der Tracker | Patterns, Instrumente, Effekte; er spielt sie auf deinem PC |

## Probier das

- Mach die Münze im Tracker höher und hör zu.
- Spiel den Sprung mit dem Feuerknopf des Joysticks.
- Gib dem Stück eine dritte Stimme und sieh, wie der Balken mit ihr geht.

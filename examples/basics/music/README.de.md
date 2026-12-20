# Musik und Soundeffekte

Ein Stück aus dem Tracker spielt; die Tasten 1, 2 und 3 spielen eine Münze, einen Sprung und einen Crash
darüber. Öffne `assets/music.song.ron` im Tracker, um sie zu hören und zu ändern.

![Was es zeigt](picture.png)

**Was du hier lernst:** was die Stimmen und Hüllkurven des SID sind, wie ein Stück aus dem Tracker ins
Programm kommt und von selbst spielt, wie ein Soundeffekt sich eine Stimme leiht und sie zurückgibt, was
die Priorität eines Effekts tut und wie das Programm sieht, wie laut eine Stimme ist.

## Der SID und sein Player

Der **SID** ist der Soundchip des C64: drei Stimmen, jede mit einer Wellenform, einer Tonhöhe und einer
**Hüllkurve**, die sagt, wie laut sie über die Zeit ist. Ein **Player**-Programm ändert seine Register
50-mal in der Sekunde, in einem Interrupt, während dein Programm etwas anderes tut.

Die IDE legt ihren eigenen Player mit dem Stück ins Programm: `TITLE.play()` kopiert beide nach `$A000` und
startet ihn. Ab dann spielt das Stück von selbst.

Das Stück im Tracker hat drei Stimmen: Stimme 1 spielt die Melodie (Pattern 00, zweimal, dann zwei
Halbtöne tiefer), Stimme 2 den Bass (Pattern 01), Stimme 3 eine Trommel (Pattern 02). Eine Zeile dauert
6 Bilder (Tempo 6).

## Effekte auf Stimme 3

Ein Soundeffekt ist eine kurze Liste von Schritten im Tracker, einer für jedes Bild: Wellenform,
Tonhöhe, Pulsbreite. Er nimmt Stimme 3, solange er klingt, und dann hat das Stück sie zurück. In der
Zeit hört man die Noten der Trommel nicht.

![Vier Sekunden der drei Stimmen, mit dem Sprung, dem Crash und zwei Münzen auf Stimme 3, eine davon abgewiesen](pictures/de/voices.svg)

Jeder Effekt hat eine **Priorität**. Einen, der spielt, bricht nur einer mit gleicher oder höherer
Priorität ab: Der Crash hat 2, die Münze und der Sprung 1, also bricht eine Münze keinen Crash ab. Eine
Münze, die während des Crashs gedrückt wird, spielt gar nicht.

## Wie laut ist Stimme 3?

Jede Stimme hat eine **Hüllkurve** mit vier Zahlen von 0 bis 15:

| Teil | Was er tut | Im Tracker |
|---|---|---|
| Attack | wie schnell sie laut wird, wenn die Note beginnt (das Gate geht an) | `attack_decay`, obere Ziffer |
| Decay | wie schnell sie dann auf die Haltestufe fällt | `attack_decay`, untere Ziffer |
| Sustain | wie laut sie bleibt, solange die Note gehalten wird: 0 bis 15 von voll | `sustain_release`, obere Ziffer |
| Release | wie schnell sie ausklingt, wenn die Note endet (das Gate geht aus) | `sustain_release`, untere Ziffer |

![Die Hüllkurven der Münze, des Sprungs und des Crashs, Bild für Bild, und der Balken für das erste Bild](pictures/de/loudness.svg)

Der SID lässt den Prozessor nur eine Hüllkurve lesen: die der Stimme 3, bei `$D41C` (`sid::ENV3`). Das
Programm liest sie in jedem Bild und zeichnet einen Balken, so lang wie die Stimme laut ist. Am Anfang
spielt es den Crash einmal, damit der Balken etwas zeigt, bevor du eine Taste drückst.

## Das Programm, Stück für Stück

```rust
mod assets;
use assets::music::{BOOM, COIN, JUMP, TITLE};
```

`src/assets.rs`, das die IDE bei jedem Build aus `assets/` schreibt: der Player, das Stück und seine
Tabellen, und eine Konstante für das Stück und jeden Effekt, mit den Namen, die sie im Tracker haben.

```rust
const SCREEN: u16 = 0x0400;
const BAR_ROW: u8 = 16;
```

Wo der Textbildschirm im Speicher liegt, und die Zeile des Balkens.

```rust
TITLE.play();
BOOM.play();
```

- `TITLE.play()`: der Player und das Stück nach `$A000`, und das Stück beginnt. Das Programm mit seinen
  Variablen muss unter `$A000` enden.
- `BOOM.play()`: der Crash, einmal. Ein Effekt schreibt seine Nummer nach `$A009`, wo der Player in jedem
  Bild nachsieht.

```rust
vic::wait_frames(1);
match keyboard::key() {
    Some(Key::Char('1')) => COIN.play(),
    Some(Key::Char('2')) => JUMP.play(),
    Some(Key::Char('3')) => BOOM.play(),
    _ => {}
}
```

- Einmal je Bild. `keyboard::key()` gibt die nächste Taste aus dem Tastaturpuffer, oder `None`.
- `Key::Char('1')`: die Taste 1. `_ => {}` tut nichts für alle anderen Tasten und für keine.

```rust
let loud = sid::ENV3.read() / 8;
for i in 0..32u8 {
    let place = screen::cell(4 + i, BAR_ROW);
    mem::ram_write(SCREEN + place, if i < loud { 160 } else { b' ' });
    color_ram::write(place, if i < 20 { Color::Green } else if i < 28 { Color::Yellow } else { Color::Red });
}
```

- `sid::ENV3.read()`: die Hüllkurve der Stimme 3, 0 bis 255. Durch 8 geteilt: 0 bis 31 Kästchen.
- `screen::cell(column, row)`: der Platz auf dem Bildschirm, `row × 40 + column`. Der Balken beginnt in
  Spalte 4.
- `160` ist der Bildschirmcode eines vollen Kästchens (ein invertiertes Leerzeichen); `b' '` ist ein leerer
  Platz.
- Das Farb-RAM gibt jedem Kästchen seine Farbe: grün, ab 20 gelb, ab 28 rot. Es wird jedes Mal
  geschrieben, auch für leere Plätze: einfach, und schnell genug.

## Die Funktionen des SDK und der IDE in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `TITLE.play()` | das Stück mit seinem Player nach `$A000`; spielt ab dann von selbst |
| `COIN.play()`, `JUMP.play()`, `BOOM.play()` | ein Effekt auf Stimme 3 |
| `sid::ENV3.read()` | wie laut Stimme 3 ist, 0 bis 255 |
| `keyboard::key()` | die nächste Taste, oder `None` |
| `screen::cell` | der Platz einer Spalte und Zeile |
| `mem::ram_write` | schreibt ein Byte in den Speicher |
| `color_ram::write` | die Farbe eines Platzes |
| `vic::wait_frames` | wartet auf das nächste Bild |

`play` für das Stück und die Effekte steht in `src/assets.rs`; es nutzt `SidTune` des SDK. Im Editor zeigt
die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$A000`–... | der Player und das Stück, unter dem BASIC-ROM; das Programm muss darunter enden |
| `$A009` | wohin die Nummer eines Effekts kommt; der Player sieht in jedem Bild dort nach |
| `$D400`–`$D41C` | die Register des SID; `$D41C` ist die Hüllkurve der Stimme 3 |
| `$0400`, `$D800` | der Bildschirm und seine Farben, für den Balken |

## Probier das

- **Eine höhere Münze**: Ändere die Tonhöhe der Münze im Tracker (`41B4` und `57B4`) und hör hin.
- **Der Feuerknopf**: Spiel den Sprung mit dem Feuerknopf des Joysticks (`joystick::port2().fire()`, siehe
  das Beispiel *input*).
- **Ein längerer Crash**: Gib BOOM ein größeres Release (`sustain_release: 0x08`). Wie ändert sich der
  Balken?
- **Eine Münze über dem Crash**: Gib COIN die Priorität 2. Was passiert, wenn du 3 und dann 1 drückst?
- **Der Balken für das Stück**: Drück keine Taste und sieh der Trommel auf Stimme 3 zu.

# Tastatur und Joystick

Ein Quadrat, das der Joystick in Port 2 bewegt, oder die Cursortasten; Feuer oder die Leertaste gibt ihm eine andere
Farbe. Buchstaben, die du tippst, erscheinen darunter.

![Was es zeigt](picture.png)

## Warum es funktioniert

Das Programm läuft in einer Schleife, die auf jedes neue Bild wartet: `vic::wait_frames(1)` kehrt 50-mal in der
Sekunde zurück auf einem europäischen C64, 60-mal auf einem amerikanischen. In jeder Runde fragt es, was **jetzt** gedrückt ist.
So lesen Spiele ihre Steuerung: nicht „sag mir, wenn eine Taste kommt“, sondern „was ist in diesem Moment unten“.

Der Joystick sind fünf Schalter, gelesen über den **CIA**-Chip bei `$DC00`: oben, unten, links, rechts und
Feuer. `joystick::port2()` gibt alle fünf auf einmal.

Feuer wechselt die Farbe einmal, wenn es gedrückt wird, nicht in jedem Bild, solange es gehalten wird: Das Programm
merkt sich, was Feuer in der letzten Runde war (`fire_before`), und reagiert nur auf die Änderung. Ohne das würde
die Farbe durch alle 16 rasen, während du den Knopf hältst.

Die Tastatur ist eine Matrix aus 8 × 8 Leitungen, ebenfalls am CIA. Das KERNAL fragt sie in seinem Interrupt ab und
legt jede neue Taste in einen Puffer für 10; `keyboard::key()` nimmt die nächste, als `Key`: `Key::Left`,
`Key::Char('a')` und so weiter. Die Tasten sind also eine Warteschlange, anders als der Joystick: Keine geht verloren, wenn das
Programm einen Moment beschäftigt ist.

## Speicher

| Adresse | Was |
|---|---|
| `$0400`–`$07E7` | der Textbildschirm; das Quadrat ist Zeichen 160 |
| `$D800`–`$DBE7` | die Farbe jeder Stelle |
| `$DC00`, `$DC01` | CIA 1: der Joystick in Port 2, die Zeilen der Tastatur |
| `$0277`–`$0280`, `$C6` | der Tastaturpuffer des KERNAL und wie viele Tasten darin sind |

## Das SDK

| Was | Tut |
|---|---|
| `joystick::port2()` | `.up()`, `.down()`, `.left()`, `.right()`, `.fire()` |
| `keyboard::key()` | die nächste Taste aus dem Puffer, oder `None` |
| `vic::wait_frames(1)` | wartet auf das nächste Bild |
| `screen::cell`, `mem::ram_write`, `color_ram::write` | ein Zeichen und seine Farbe an einer Stelle |

## Probier das

- Lass das Quadrat eine Spur hinterlassen: Lösch seine alte Stelle nicht.
- Beweg es diagonal schneller als gerade: Was braucht `left && up`?
- Port 1 ist `joystick::port1()`. Lass zwei Quadrate fahren, eines für jeden Port.

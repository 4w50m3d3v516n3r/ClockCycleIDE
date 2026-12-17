# Raster-Interrupts

Ein Bildschirm in drei Teilen mit eigenen Farben, und zwei Farbbalken, die auf und ab schwingen und dabei
auf den Punkt genau stillstehen.

![Was es zeigt](picture.png)

## Warum es funktioniert

Der VIC zeichnet das Bild Zeile für Zeile, 312 Zeilen 50-mal in der Sekunde auf einem europäischen C64, und er weiß,
bei welcher Zeile er ist. Er kann den Prozessor unterbrechen, wenn er eine Zeile erreicht, die du wählst: ein **Raster-Interrupt**.
Der Interrupt ändert eine Farbe, und ab dieser Zeile hat das Bild die neue. Rahmen und
Hintergrund haben je eine Farbe für den ganzen Bildschirm; mit Interrupts haben sie eine
für jeden Teil.

`Copper` ist eine Liste solcher Änderungen, nach Zeilen sortiert (der Name kommt vom Chip des Amiga, der dasselbe
tut). Ein `bar` ändert die Farbe in jeder Zeile, 13-mal: Der Prozessor tut in der Zeit nichts anderes.

Damit ein Balken stillsteht, muss jede Änderung in jedem Bild im selben **Taktzyklus** ihrer Zeile kommen, sonst
flackert seine Kante um ein paar Punkte. Ein Interrupt kann nicht mitten in einem Befehl beginnen,
also beginnt er bis zu 7 Zyklen zu spät. Das SDK macht ihn **stabil**: Es misst die Verzögerung und wartet sie ab.

Die Liste darf sich ändern, während sie läuft, aber nur dort, wo der Strahl nicht ist: Das Programm wartet auf eine Zeile unter
den Balken (`vic::wait_line`) und bewegt sie dann.

## Zeiten

```text
Zeile  0 ┬ oberer Rahmen                     hellblau / blau (ab Zeile 295 des letzten Bilds)
      51 ┼ Text, Zeile 0
     107 ┼ MIDDLE ─────────────────────────── schwarz / schwarz
     121 ┼ GOLD-Balken, 13 Zeilen, + 0 bis 24 ═ eine Farbe pro Zeile
     148 ┼ ICE-Balken, 13 Zeilen, + 0 bis 24 ══ eine Farbe pro Zeile
     195 ┼ BOTTOM ─────────────────────────── dunkelgrau / schwarz
     203 ┼ hier bewegt das Programm die Balken
     251 ┼ unterer Rahmen
     295 ┼ LAST ───────────────────────────── hellblau / blau, für das nächste Bild
     311 ┴ die letzte Zeile; dann wieder Zeile 0
```

Zwischen zwei Änderungen braucht der Copper 8 Zeilen, und 10 vor einem Balken: Er muss fertig sein, bevor seine Zeile
kommt. Deshalb schwingen die Balken um 24 Zeilen, nicht mehr.

## Speicher

| Adresse | Was |
|---|---|
| `$D012`, `$D011` Bit 7 | die Zeile, die der VIC gerade zeichnet, und die Zeile für den Interrupt |
| `$D019`, `$D01A` | der Interrupt des VIC: was geschehen ist, was unterbrechen darf |
| CIA 2, Timer B | die Uhr des SDK für die stabilen Interrupts |
| `$D020`, `$D021` | Rahmen, Hintergrund |

## Das SDK

| Was | Tut |
|---|---|
| `Copper::new([...])`, `.start()` | die Liste, und ab jetzt ihre Interrupts |
| `copper::border_and_background(line, a, b)` | ab `line` diese beiden Farben |
| `copper::bar(line, &colors)` | eine Farbe pro Zeile, Rahmen und Hintergrund |
| `ZONES.set(i, entry)` | ersetzt einen Eintrag, auch während die Liste läuft |
| `vic::wait_line(n)` | wartet, bis der Strahl bei Zeile `n` ist |

## Probier das

- Schieb `BOTTOM` eine Textzeile nach oben und mach `SWING` kleiner, damit der ICE-Balken noch passt.
- Gib dem GOLD-Balken mehr Zeilen: 21 Farben statt 13.
- Entferne `MIDDLE`: Welche Farbe hat der Bildschirm jetzt zwischen den Balken?

# Rasterinterrupts

Ein Bildschirm in drei Teilen, jeder mit eigenem Rahmen und Hintergrund, und zwei Farbbalken, die auf
und ab schwingen und dabei auf den Punkt genau stillstehen.

![Was es zeigt](picture.png)

**Was du hier lernst:** was ein Rasterinterrupt ist, wie eine Copper-Liste einem Bildschirm mehrere
Farben gibt, warum die Zahlen 51 und 8 in jeder Zeilennummer wiederkehren, wie die Balken beim Bewegen
die Regeln der Liste einhalten und was „stabil“ für einen Interrupt heißt.

## Warum es funktioniert

Der VIC zeichnet das Bild Zeile für Zeile, 312 Zeilen 50-mal in der Sekunde auf einem europäischen C64,
und er weiß, bei welcher Zeile er ist. Er kann den Prozessor unterbrechen, wenn er eine Zeile erreicht,
die du wählst: ein **Rasterinterrupt**. Der Interrupt ändert eine Farbe, und ab dieser Zeile hat das Bild
die neue. Rahmen und Hintergrund haben je eine Farbe für den ganzen Bildschirm; mit Interrupts haben sie
eine für jeden Teil.

`Copper` ist eine Liste solcher Änderungen, nach Zeilen sortiert (der Name kommt vom Chip des Amiga, der
dasselbe tut). Der C64 arbeitet sie in jedem Bild ab, von selbst, während das Programm etwas anderes tut.

![Das Bild in drei Teilen, mit den fünf Einträgen der Liste bei ihren Zeilen und den zwei schwingenden Balken](pictures/de/zones.svg)

## Die Zeilen im Programm

Jede Zeilennummer im Programm wird aus Textzeilen berechnet, weil der Text sagt, wo ein Teil beginnt:
Textzeile 0 des Bildschirms ist Rasterzeile 51 (die Zeilen 0 bis 50 sind der Rahmen darüber), und jede
Textzeile ist 8 Rasterzeilen hoch. Das Beispiel `bars` erklärt das mit einer Zeichnung.

| Konstante | Berechnet | Zeile | Warum |
|---|---|---|---|
| `MIDDLE` | 51 + 7 × 8 | 107 | der mittlere Teil beginnt mit Textzeile 7 |
| `BOTTOM` | 51 + 18 × 8 | 195 | der untere Teil beginnt mit Textzeile 18 |
| `GOLD_AT` | `MIDDLE` + 14 | 121 | der goldene Balken oben in seinem Schwung |
| `ICE_AT` | `GOLD_AT` + 13 + 14 | 148 | 14 Zeilen nach den 13 des goldenen Balkens |
| `LAST` | | 295 | unter dem, was ein Fernseher zeigt: Die Farben des oberen Teils kommen für das nächste Bild zurück |

## Der Schwung und die Regeln

Eine Copper-Liste hat Regeln: Ihre Einträge gehen der Reihe nach das Bild hinunter, von einem Eintrag
zum nächsten liegen mindestens 8 Zeilen und vor einem Balken mindestens 10, gezählt vom Ende des vorigen
Eintrags. Ein Interrupt braucht diese Zeilen, um sich vorzubereiten. `Copper::new` prüft die Regeln beim
Übersetzen, und `set`, während das Programm läuft.

![Die 32 Zahlen von SWING, und die Liste an beiden Enden des Schwungs, die die Regeln einhält](pictures/de/swing.svg)

Die Balken bewegen sich zusammen, nach `SWING`: 0 bis 24 Zeilen und zurück, langsam an den Enden, wo sich
die Zahlen um 1 ändern, schnell in der Mitte, wo sie sich um 2 ändern. So ändert sich der Platz zwischen
den Balken nie, und es genügt, beide Enden des Schwungs zu prüfen: oben 13 Zeilen zwischen `MIDDLE` und
dem goldenen Balken, unten 10 zwischen dem Ende des Eisbalkens (Zeile 184) und `BOTTOM`.

## Stillstehen auf den Punkt

Damit ein Balken stillsteht, muss jede Änderung in jedem Bild im selben **Takt** ihrer Zeile kommen,
sonst springt seine Kante um ein paar Punkte. Ein Interrupt kann nicht mitten in einem Befehl beginnen,
also beginnt er bis zu 7 Takte zu spät, jedes Mal anders; ein Takt sind 8 Punkte des Bildes. Das SDK
macht ihn **stabil**: Es misst die Verspätung mit einem Timer und wartet den Rest ab.

![Ein Farbwechsel in vier Bildern: mit einem Interrupt allein jedes Mal in einem anderen Takt, mit dem stabilen Start immer im selben](pictures/de/stable.svg)

## Das Programm, Stück für Stück

```rust
static GOLD: [Color; 13] = [Brown, Brown, Orange, Orange, Yellow, Yellow, White, Yellow, Yellow, Orange, Orange, Brown, Brown];
```

Die Farben eines Balkens, eine für jede Zeile: 13 Zeilen. Jede Farbe zweimal macht sie 2 Zeilen hoch;
dunkel an den Rändern und weiß in der Mitte lässt den Balken rund aussehen. `ICE` ist dasselbe in Blau.

```rust
static ZONES: Copper<5> = Copper::new([
    copper::border_and_background(MIDDLE, Black, Black),
    copper::bar(GOLD_AT, &GOLD),
    copper::bar(ICE_AT, &ICE),
    copper::border_and_background(BOTTOM, DarkGray, Black),
    copper::border_and_background(LAST, LightBlue, Blue),
]);
```

- `Copper<5>`: fünf Einträge, von oben im Bild nach unten.
- `border_and_background(line, border, background)`: ab `line` diese zwei Farben, bis der nächste Eintrag
  sie ändert.
- `bar(line, colours)`: ab `line` jede Zeile in ihrer eigenen Farbe, für Rahmen und Hintergrund; danach
  sind beide wie vorher.
- Der letzte Eintrag, bei Zeile 295, setzt die Farben des oberen Teils für das **nächste** Bild: Die Liste
  beginnt oben wieder, und was zuletzt gesetzt wurde, gilt dort.

```rust
static SWING: [u8; 32] = [0, 0, 1, 2, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 22, 23, 24, 23, 22, 21, 19, 17, 15, 13, 11, 9, 7, 5, 3, 2, 1, 0];
```

Wie weit unter dem oberen Ende des Schwungs die Balken sind, in 32 Schritten. `u8`: kleine Zahlen, je ein
Byte.

```rust
vic::BORDER.write(LightBlue);
vic::BACKGROUND0.write(Blue);
...
println!(" {BOTTOM} on. The bars above stand still");
ZONES.start();
```

- Die Farben des oberen Teils für das erste Bild: Danach setzt sie der letzte Eintrag der Liste.
- `{BOTTOM}` in `println!` gibt den Wert der Konstante aus: 195.
- `ZONES.start()`: Ab jetzt läuft die Liste in jedem Bild. Beim ersten Mal vermisst sie den C64 eine
  Zehntelsekunde lang, für den stabilen Start.

```rust
let mut time = 0usize;
loop {
    vic::wait_line(BOTTOM + 8);
    time = (time + 1) % 64;
    let swing = SWING[time / 2 % SWING.len()] as u16;
    ZONES.set(1, copper::bar(GOLD_AT + swing, &GOLD));
    ZONES.set(2, copper::bar(ICE_AT + swing, &ICE));
}
```

- `vic::wait_line(BOTTOM + 8)`: Zeile 203, unter beiden Balken. Die Liste darf sich ändern, während sie
  läuft, aber nur dort, wo der Strahl nicht ist, sonst zeigt ein Bild die halbe Änderung.
- `time` zählt die Bilder von 0 bis 63 und wieder von vorn. `time / 2` lässt die Balken nur jedes zweite
  Bild einen neuen Platz nehmen, also dauert der ganze Schwung 64 Bilder, 1,3 Sekunden. (Endlos
  weiterzuzählen ginge schief: Auf dem C64 hat ein `usize` 16 Bits, und nach 22 Minuten hielte
  `time + 1` das Programm mit einem Überlauf an.)
- `% SWING.len()`: der Rest der Division durch 32, damit der Index in der Tabelle bleibt.
- `ZONES.set(1, …)` und `set(2, …)` ersetzen die beiden Balkeneinträge durch dieselben Farben bei tieferen
  Zeilen.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `Copper::new` | die Liste der Änderungen; prüft ihre Regeln beim Übersetzen |
| `copper::border_and_background` | ein Eintrag: ab einer Zeile eine Rahmen- und eine Hintergrundfarbe |
| `copper::bar` | ein Eintrag: ab einer Zeile eine Farbe je Zeile, für Rahmen und Hintergrund |
| `Copper::start` | der C64 arbeitet die Liste ab jetzt in jedem Bild ab |
| `Copper::set` | ersetzt einen Eintrag, während die Liste läuft; prüft die Regeln |
| `vic::wait_line` | wartet, bis der VIC eine bestimmte Zeile zeichnet |
| `vic::BORDER`, `vic::BACKGROUND0` | die Farbregister `$D020` und `$D021` |
| `screen::clear`, `set_text_color`, `move_to`, `println!` | Text |

Im Editor zeigt die Maus auf einem Namen die Beschreibung des SDK, F12 springt dorthin.
**Hilfe > SDK-Referenz** hat sie alle.

## Speicher

| Adresse | Was |
|---|---|
| `$D012`, `$D011` Bit 7 | die Zeile, die der VIC gerade zeichnet, und die Zeile für den Interrupt |
| `$D019`, `$D01A` | der Interrupt des VIC: was geschehen ist, was unterbrechen darf |
| CIA 2, Timer B | die Uhr des SDK für die stabilen Interrupts |
| `$D020`, `$D021` | Rahmen, Hintergrund |

## Probier das

- **Ein größerer Schwung**: Mach die größte Zahl in `SWING` zu 30. Es passt nicht mehr: `set` hält das
  Programm mit einer Meldung an. Welche Regel bricht es, und um wie viele Zeilen?
- **Ein kleinerer Mittelteil**: Schieb `BOTTOM` eine Textzeile nach oben (`51 + 17 * 8`). Um wie viel
  kleiner muss `SWING` werden, damit der Eisbalken noch passt?
- **Ein höherer Balken**: Gib `GOLD` 21 Farben (`[Color; 21]`). Was muss sich noch ändern?
- **Ohne `MIDDLE`**: Nimm den ersten Eintrag heraus (`Copper<4>`, und die Indizes in `set` eins weniger).
  Welche Farbe hat der Bildschirm jetzt zwischen den Balken, und warum?
- **Schneller**: `time` statt `time / 2`. Dann kann aus `% 64` ein `% 32` werden.

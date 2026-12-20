# Offene Ränder

Sprites, wo der C64 keine zeigen kann: Acht Bälle fliegen durch den Rahmen über und unter dem Text,
vom linken Rand des Bilds bis zum rechten.

![Was es zeigt](picture.png)

**Was du hier lernst:** dass der Rahmen ein Schalter im VIC ist, keine Wand; wie ein in der richtigen Zeile
geändertes Register ihn oben und unten ausgeschaltet lässt; wie eines, das im richtigen Zyklus jeder Zeile
geändert wird, ihn an den Seiten ausgeschaltet lässt; warum ein Sprite in einem Bild zweimal zu sehen sein
kann; und wozu der stabile Timer da ist.

## Wie es funktioniert

Der Rahmen ist keine Wand, sondern ein Schalter im VIC. Bei Zeile 251 vergleicht er: Ist der Bildschirm 25
Zeilen hoch (dann beginnt hier der Rahmen)? Ist der Bildschirm in diesem Moment 24 Zeilen hoch, hat der VIC
schon bei Zeile 247 verglichen, es dort auch verpasst, und schaltet den Rahmen nie ein: Er bleibt aus für
den Rest des Bilds und über dem Text des nächsten. Der Trick: zwischen Zeile 247 und 251 auf 24 Zeilen
schalten, und später zurück auf 25. Das öffnet den Rahmen **oben und unten**.

Die **Seiten** gehen genauso, Zeile für Zeile: Der VIC schaltet den seitlichen Rahmen am rechten Rand des
Texts ein, bei X 344 mit 40 Spalten, bei X 335 mit 38. Wird im Zyklus zwischen beiden auf 38 Spalten
geschaltet, verpasst er beide. Also schaltet das Programm in jeder Zeile des unteren Rahmens auf 38 Spalten
und zurück, jedes Mal im selben Zyklus.

![Die zwei Schalter: Zeilen 245 bis 253 mit 25 und 24 Textzeilen, und das Ende einer Zeile mit 40 und 38 Spalten](pictures/de/tricks.svg)

Im offenen Rahmen zeichnet der VIC Sprites und die Hintergrundfarbe; im Textmodus auch das letzte Byte der
Bank, `$3FFF`, als Muster schwarzer Punkte, das auf schwarzem Hintergrund niemand sieht. Das Y eines Sprites
hat 8 Bit, aber ein europäisches Bild hat 312 Zeilen: Ein Ball bei Y 12 wird bei Zeile 13 gezeichnet, im
oberen Rahmen, und noch einmal bei Zeile 269, im unteren. Jeder Ball ist zweimal da.

![Das ganze Bild: der offene Rahmen schwarz, was von den seitlichen Rahmen bleibt, blau, die Bälle oben und unten](pictures/de/opened.svg)

## Zeiten

```text
Zeile 241 ─── der Interrupt; er bereitet sich vor
Zeile 248 ─── an seinem Ende: 24 Zeilen, also verpasst der VIC Zeile 251
Zeile 251 ┬── kein Rahmen: ab hier Sprites und die Hintergrundfarbe
          │   jede Zeile: 38 Spalten in einem genauen Zyklus, wieder 40 → die Seiten bleiben offen
Zeile  47 ┴── (des nächsten Bilds) die seitlichen Rahmen schließen sich; der Text beginnt bei 51
Zeile 100 ─── das Hauptprogramm: die Stellen der Bälle
```

## Das Programm, Stück für Stück

```rust
static TABLE: [Raster; 1] = [fx::open_borders(fx::MOST_SIDE_LINES)];
```

Ein Eintrag macht alles: oben und unten, und die Seiten für `MOST_SIDE_LINES` (109) Zeilen, von Zeile 251
bis Zeile 47 des nächsten Bilds. `fx::open_borders(0)` öffnet nur oben und unten.

```rust
static BOB: [u8; 64] = {
    let mut t = [0; 64];
    let quarter: [u8; 16] = [0, 1, 2, 3, 5, 6, 7, 8, 8, 9, 10, 10, 11, 11, 12, 12];
    let mut i = 0;
    while i < 16 {
        t[i] = 12 + quarter[i];
        t[31 - i] = 12 + quarter[i];
        t[32 + i] = 12 - quarter[i];
        t[63 - i] = 12 - quarter[i];
        i += 1;
    }
    t
};
```

- Das Y der Bälle in 64 Bildern: 12 hinauf bis 24, zurück, hinunter bis 0 und zurück, wie ein Sinus.
- `quarter` ist ein Viertel des Sinus; die vier Zeilen in der Schleife setzen es an seine vier Stellen:
  steigend, fallend (gespiegelt), und dasselbe unter 12.
- Ein `static` mit `{ … }` wird berechnet, während das Programm übersetzt wird. Solcher Code darf `while`
  benutzen, nicht `for`.

```rust
let balls = BALL.load();
for (sprite, color) in SPRITES.iter().zip(COLORS) {
    let mut ball = balls.figure(*sprite);
    ball.actor().set_color(color);
    ball.show_at(0, 0);
}
```

- `BALL.load()`: die Form aus `assets/balls.sprites.ron` in den Speicher des VIC, einmal.
- `balls.figure(sprite)`: eines der 8 Sprites mit dieser Form; `set_color` gibt ihm seine Farbe.
- `show_at(0, 0)` schaltet es ein. Die echten Plätze kommen in der Schleife, direkt in die Register des VIC:
  Der Platz einer Figur endet am Rand des Bildschirms, und diese Bälle müssen darüber hinaus.

```rust
irq::start_stable_timer();
irq::set_rasters(&TABLE);
```

- `start_stable_timer`: ein Timer, der dem Interrupt sagt, wie spät er kam, damit er auf den genauen Zyklus
  warten kann. Die seitlichen Rahmen brauchen in jeder Zeile denselben Zyklus.
- `set_rasters`: Die Tabelle läuft ab jetzt, in jedem Bild.

```rust
let mut time = 0u16;
loop {
    vic::wait_line(100);
    time = (time + 1) % 1600;
    for (k, sprite) in SPRITES.iter().enumerate() {
        let x = (time * 2 + k as u16 * 50) % 400;
        let y = BOB[(time as usize + k * 8) % 64];
        vic::set_sprite_pos(*sprite, x, y);
    }
}
```

- `wait_line(100)`: in den Zeilen des Texts, weit weg von der Arbeit am Rahmen.
- `time` zählt 0 bis 1599 und wieder von vorn: X wiederholt sich nach 200 Bildern, Y nach 64, beide nach
  1600. (Endlos weiterzuzählen ginge schief: Auf dem C64 überschritte `time * 2` nach 11 Minuten 65535 und
  hielte das Programm an.)
- `x`: 2 Punkte pro Bild, jeder Ball 50 Punkte hinter dem vorigen; `% 400` bringt ihn wieder nach links.
  X 0 bis 399 ist die ganze Breite des Bilds; der Text ist X 24 bis 343.
- `y`: aus `BOB`, jeder Ball 8 Schritte weiter, damit sie nicht gemeinsam wippen.
- `vic::set_sprite_pos`: direkt in die Register des VIC, ohne die Grenzen des Bildschirms.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| 24 Zeilen bei der richtigen Rasterzeile | dem Assembler des SDK (`c64-fx`, `asm/borders.s`) | zwischen Zeile 247 und 251, in jedem Bild |
| 38 Spalten in jeder Seitenzeile | dem Assembler des SDK | ein genauer Zyklus in jeder Zeile; einen Zyklus zu spät, und der Rahmen ist zurück |
| der stabile Anfang | dem Assembler des SDK (`c64-irq`) | ein Interrupt beginnt bis zu 7 Zyklen zu spät |
| wo die Bälle sind | Rust, einmal pro Bild | in den Zeilen des Texts ist Zeit |

Das Hauptprogramm verliert seine Zeit von Zeile 241 bis 252, und mit seitlichen Rahmen bis zu deren letzter
Zeile, Zeile 47 des nächsten Bilds. Das ist der Preis dieses Effekts.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `fx::open_borders(side_lines)` | ein Eintrag der Rastertabelle: die Rahmen offen, die Seiten für so viele Zeilen |
| `fx::MOST_SIDE_LINES` | 109: die meisten Zeilen, die die Seiten offen bleiben können |
| `irq::start_stable_timer` | lässt Rastercode in einem genauen Zyklus beginnen |
| `irq::set_rasters(&table)` | führt eine Tabelle von Rastereinträgen in jedem Bild aus |
| `BALL.load()`, `figure`, `actor().set_color`, `show_at` | die Sprites aus `assets/`, siehe das Beispiel *sprites* |
| `vic::set_sprite_pos(sprite, x, y)` | der Platz eines Sprites, direkt in den VIC: X 0 bis 511, Y 0 bis 255 |
| `vic::wait_line` | wartet, bis der VIC eine bestimmte Zeile zeichnet |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$D011` Bit 3 | 25 Textzeilen (1) oder 24 (0) |
| `$D016` Bit 3 | 40 Spalten (1) oder 38 (0) |
| `$D000`–`$D010` | die Plätze der Sprites; `$D010` hält Bit 8 jedes X |
| `$3FFF` | dieses Byte zeigt der VIC im offenen Rahmen, als Muster schwarzer Punkte |

## Probier das

- **Nur oben und unten**: `fx::open_borders(0)`. Die Bälle verschwinden an den Seiten, der Prozessor hat mehr
  Zeit.
- **Ein blauer Hintergrund**: Was zeigt der VIC dann im offenen Rahmen?
- **Abprallen**: Lass die Bälle von den Rändern des Bilds abprallen, statt durchzufliegen.
- **Ein größeres Wippen**: ein `BOB`, das von 0 bis 40 geht: Wo verschwinden die Bälle hinter dem Text?

# Zwei SIDs, zweimal pro Bild

Das Stück aus dem Tracker spielt sechs Stimmen: 1 bis 3 auf dem SID des C64, 4 bis 6 auf einem zweiten bei
`$D420`. Sein Player läuft in jedem Bild zweimal. Ein Balken für jeden SID zeigt, wie laut seine Stimme 3
ist. Öffne `assets/music.song.ron` im Tracker: **Zweiter SID** und **Tempo des Players** stehen in den
Einstellungen des Songs.

![Was es zeigt](picture.png)

**Was du hier lernst:** wo ein zweiter SID im Speicher sitzt und warum `$D420` geht, wie das Programm ein
Register liest, für das das SDK keinen Namen hat, was Multispeed ist und wer den Player wie oft aufruft, und
wie zwei Uhren gezählt werden, Bilder und Aufrufe.

## Ein zweiter SID

Viele C64 haben heute einen, auf einer Platine wie SIDFX oder ARM2SID oder in einem Ultimate, und VICE hat
ihn, wenn die IDE es für dieses Projekt startet. Er ist ein ganzer SID: drei Stimmen mehr und ein eigener
Filter. Der Player schreibt die Stimmen 4 bis 6 dorthin.

![Die 29 Register des ersten SID, die des zweiten, und die 32 Plätze des SID von $D400 bis $D7FF](pictures/de/sids.svg)

Der SID des C64 sieht nur die untersten 5 Bits seiner Adresse, also antwortet er bei `$D400`, `$D420`,
`$D440` und so weiter bis `$D7E0`: 32 Kopien desselben Chips. Ein zweiter SID nimmt einen dieser Plätze
ein (oder einen bei `$DE00`). Ohne ihn sind `$D420` bis `$D43F` nur ein weiterer Blick auf den ersten: Der
zweite Balken zeigt die Stimme 3 des ersten SID.

## Zweimal pro Bild

**Multispeed** gibt feineres Vibrato, feinere Slides und Tabellen: Alles, was der Player in einem Aufruf tut,
geschieht doppelt so oft. Die Zeilen zählen Aufrufe, also ist das Tempo dieses Songs 12 statt 6, und sie
dauern gleich lang. Soundeffekte gehen weiter einen Schritt pro Bild.

![Drei Bilder: der Rasterinterrupt einmal, der Player zweimal, die Effekte einmal in jedem](pictures/de/speed.svg)

`SidTune` des SDK spielt ein Stück über den Timer von CIA 1. Das `init` des Players stellt den Timer auf ein
halbes Bild, und die SID-Datei, die die IDE für so einen Song schreibt, sagt, dass das Stück den Timer
selbst stellt. Das SDK behält ihn und zählt jeden Aufruf auf der Uhr der Musik: `sound::music_time()` läuft
doppelt so schnell wie die Bilder.

## Das Programm, Stück für Stück

```rust
const ENV6: RO<u8> = unsafe { RO::at(0xD43C) };
```

- Das SDK hat `sid::ENV3` für die Hüllkurve der Stimme 3 des ersten SID (`$D41C`), aber keinen Namen für
  die des zweiten. `RO::at(0xD43C)` macht einen: ein Register an dieser Adresse, das das Programm nur lesen
  darf (`RO`, read only).
- `0xD43C` ist `$D41C + $20`: dasselbe Register im zweiten SID.
- `unsafe`: Rust kann nicht prüfen, ob an dieser Adresse etwas ist; der Kommentar darüber sagt, warum es in
  Ordnung ist (`SAFETY`).

```rust
extern "C" fn nothing() {}
static TICK: [Raster; 1] = [Raster::new(251, nothing)];
```

Eine Rastertabelle mit einem Eintrag bei Zeile 251, unter dem Bild, dessen Funktion nichts tut. Das SDK zählt
`irq::frames()` nur, solange eine Rastertabelle läuft: Diese ist nur dafür da.

```rust
fn bar(row: u8, loud: u8) {
    for i in 0..32u8 {
        let place = screen::cell(4 + i, row);
        mem::ram_write(SCREEN + place, if i < loud / 8 { 160 } else { b' ' });
        color_ram::write(place, if i < 20 { Color::Green } else if i < 28 { Color::Yellow } else { Color::Red });
    }
}
```

Der Balken aus dem Beispiel *music*, als Funktion, für zwei Zeilen: `loud / 8` Kästchen von 32, grün, ab 20
gelb, ab 28 rot.

```rust
TITLE.play();
irq::set_rasters(&TICK);
let (calls, frames) = (sound::music_time(), irq::frames());
```

- `TITLE.play()`: der Player und das Stück nach `$A000`; das `init` des Players stellt den Timer, und ab
  jetzt ruft das SDK den Player zweimal pro Bild auf.
- `irq::set_rasters(&TICK)`: Die Rastertabelle läuft, und das SDK zählt Bilder.
- Beide Uhren werden jetzt gemerkt, um von hier an zu zählen.

```rust
vic::wait_frames(1);
bar(12, sid::ENV3.read());
bar(16, ENV6.read());
let n = irq::frames().wrapping_sub(frames);
if n >= 50 {
    screen::move_to(1, 20);
    print!("Calls of the player in a frame: {}", sound::music_time().wrapping_sub(calls) / n);
}
```

- Einmal je Bild, beide Balken.
- `n`: Bilder seit dem Anfang. Nach 50 (einer Sekunde) gibt das Programm Aufrufe geteilt durch Bilder aus: 2.
- `wrapping_sub`: Beide Uhren beginnen nach 65.535 wieder bei 0; die Differenz bleibt darüber hinweg richtig.

## Die Funktionen des SDK und der IDE in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `TITLE.play()` | das Stück mit seinem Player; das SDK ruft ihn so oft auf, wie der Timer sagt |
| `sid::ENV3.read()` | wie laut Stimme 3 ist, 0 bis 255 |
| `RO::at(0xD43C)` | ein Register zum Lesen an einer Adresse: die Hüllkurve der Stimme 3 des zweiten SID |
| `Raster::new(line, function)`, `irq::set_rasters` | eine Rastertabelle: eine Funktion bei einer Zeile in jedem Bild |
| `irq::frames()` | Bilder, solange eine Rastertabelle läuft |
| `sound::music_time()` | Aufrufe des Players |
| `screen::cell`, `mem::ram_write`, `color_ram::write` | die Balken |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$A000`–... | der Player und das Stück, unter dem BASIC-ROM; das Programm muss darunter enden |
| `$D400`–`$D41C` | die Register des ersten SID |
| `$D420`–`$D43C` | die des zweiten |
| `$DC04`–`$DC05` | Timer A der CIA 1: 9827, ein Interrupt alle 9828 Takte, ein halbes Bild |

## Probier das

- **Schneller**: Stell **Tempo des Players** im Tracker auf viermal pro Bild und das Tempo auf 24. Was gibt
  das Programm jetzt aus?
- **Ein anderer Platz**: Leg den zweiten SID im Tracker nach `$D500` und ändere `ENV6` auf `0xD51C`. VICE
  folgt, wenn du das Programm wieder startest.
- **Stimmen tauschen**: Gib Stimme 6 die Melodie und Stimme 3 die Trommel: Die Balken tauschen die Plätze.
- **Ohne zweiten SID**: Stell **Zweiter SID** auf *Keiner* (der Tracker nimmt die Stimmen 4 bis 6 weg;
  Strg+Z bringt sie zurück). Was zeigen die Balken, und warum?

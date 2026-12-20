# Eine Demo

Drei Teile und ein Stück: Farbbalken im Rahmen, ein Lauftext auf einer Welle, und das Ende. Die Teile wechseln nach der
Uhr der Musik, und jeder blendet nach Schwarz ab, bevor der nächste beginnt. Was eine Demo fertig wirken lässt, sind die Übergänge.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie `c64::demo` Teile nacheinander ausführt, jeden in fünf Schritten; wie ein Teil sich
vorbereitet, während der davor noch zu sehen ist; warum die Teile nach der Uhr der Musik wechseln und nicht nach
gezählten Bildern; und wie Farben in vier Stufen nach Schwarz abblenden.

## Wie es funktioniert

`c64::demo` führt eine Liste von Teilen aus. Ein Teil hat bis zu fünf Schritte, nach dem „effect linking framework“
von Spindle, einem bekannten Rahmenwerk der Demoszene:

| Schritt | Wann | Was er darf |
|---|---|---|
| `prepare` | während der Teil davor noch zu sehen ist | Tabellen bauen, Speicher füllen, den der Teil auf dem Bildschirm nicht nutzt; keine Register des VIC |
| `start` | beim Wechsel, mit gesperrten Interrupts | Register des VIC, Farben, die Rastertabelle: alles, was der Teil davor hinterlassen haben kann |
| `run` | immer wieder, solange der Teil zu sehen ist | im Hauptprogramm zeichnen (hier: die Welle) |
| `fade` | nach dem Ende des Teils, bis es true zurückgibt | dunklere Farben, Schritt für Schritt (`demo::darker`) |
| `stop` | bevor der nächste Teil beginnt | zurückgeben, was der Teil genommen hat, einen Timer oder einen NMI (hier keinen) |

Jeder Teil ist zu sehen `Until` etwas: `Until::Music(200)` ist der Moment 200 des Stücks, 4 Sekunden nach Beginn. Die
Musik hat ihre eigene Uhr (`sound::music_time`): Der Interrupt des Players zählt sie, 50 Momente pro Sekunde, während
ein Teil sich vorbereitet oder zeichnet. Ein Teil, der spät kommt, bekommt weniger Zeit, und der nächste beginnt wieder
auf seinem Schlag.

![Die drei Teile nach der Uhr der Musik: was man sieht, was das Hauptprogramm tut, welche Rastertabelle läuft](pictures/de/show.svg)

Die Reihenfolge ist der Trick. Ein Teil, der nur Interrupts nutzt (die Balken), lässt das Hauptprogramm frei: Der
nächste Teil bereitet sich sofort vor, während die Balken zu sehen sind. Ein Teil, der in `run` zeichnet (die Welle),
sagt das mit `runs()`, und der nächste Teil bereitet sich erst nach seinem Abblenden vor.

## Zeiten

```text
Moment    0 ─── das Stück beginnt; Teil 1: 16 Balken von 12 Zeilen im Rahmen, der Bildschirm aus
             ░░░ Teil 2 bereitet sich vor: die Schrift, das Band, die Farben
Moment  200 ─── die Balken blenden ab, 4 Stufen zu 8 Bildern; Teil 2 beginnt: die Welle
Moment 1000 ─── die Welle blendet ab, während sie weiterläuft; Teil 3 beginnt: das Ende, für immer
```

![Teil 1, wie VICE ihn zeigt, die Balken in Bewegung, und die vier Stufen jeder Farbe nach Schwarz](pictures/de/bars.svg)

## Das Programm, Stück für Stück

### Teil 1: die Balken

```rust
mem::zero_page! {
    static BAR: u8 = 0;
    static PHASE: u8 = 0;
    static DIM: u8 = 0;
}
```

Der Zustand der Balken, geteilt von den Raster-Interrupts und dem Hauptprogramm: der Balken, der gerade zu sehen ist,
ein Zähler der Bilder, und wie viele Stufen dunkler. In der Zeropage, weil die Handler 17-mal pro Bild laufen und ein
Byte der Zeropage einen Zyklus schneller ist.

```rust
fn bar_color(n: u8) -> Color {
    let mut c = GRADIENT[((n + (PHASE.get() >> 2)) & 15) as usize];
    for _ in 0..DIM.get() {
        c = demo::darker(c);
    }
    c
}
```

- Balken `n` zeigt die Farbe `n + PHASE / 4` des Verlaufs: Alle 4 Bilder nimmt jeder Balken die Farbe seines unteren
  Nachbarn, und die Farben wandern einen Balken nach oben. 16 Balken in 64 Bildern, 1,28 Sekunden.
- `demo::darker` macht eine Farbe eine Stufe dunkler; von jeder Farbe ist Schwarz höchstens 4 Stufen entfernt.

```rust
static BARS: [Raster; 17] = {
    let mut t = [Raster::new(56, first_bar); 17];
    let mut i = 1;
    while i < 16 {
        t[i] = Raster::new(56 + 12 * i as u16, next_bar);
        i += 1;
    }
    t[16] = Raster::new(56 + 12 * 16, end_bars);
    t
};
```

Die Rastertabelle, beim Übersetzen gemacht: `first_bar` bei Zeile 56 (es zählt auch `PHASE` um 1 hoch), `next_bar`
alle 12 Zeilen, und `end_bars` bei Zeile 248, das den Rahmen schwarz macht bis Zeile 56 des nächsten Bilds. Eine Farbe
alle 12 Zeilen braucht keinen genauen Zyklus: Die Handler sind Rust.

```rust
impl Part for Bars {
    fn start(&mut self) {
        irq::modify_control1(|c| c - Control1::DISPLAY_ON);
        DIM.set(0);
        irq::set_rasters(&BARS);
    }

    fn fade(&mut self) -> bool {
        vic::wait_frames(8);
        DIM.set(DIM.get() + 1);
        DIM.get() == 4
    }
}
```

- `start`: der Bildschirm aus, also füllt die Farbe des Rahmens das ganze Bild; dann die Rastertabelle.
- `fade`: eine Stufe dunkler alle 8 Bilder. `demo::run` ruft es auf, bis es `true` sagt, nach 4 Stufen.
- Kein `prepare`, kein `run`: Die eigenen des Traits tun nichts, und `runs()` sagt `false`.

### Teil 2: die Welle

```rust
const SCREEN: u16 = 0xC000;
const FONT: u16 = 0xC400;
const SET: u16 = 0xC800;
```

Der Bildschirm der Welle und der Zeichensatz, in den sie zeichnet, in der Bank 3 des VIC, und zwischen ihnen die
Schrift: die Buchstaben des C64 mit Kleinbuchstaben, aus dem Zeichen-ROM kopiert. Die Codes 32 bis 90 braucht der Text.

```rust
fn prepare(&mut self, _: Option<&mut Loader>) {
    mem::copy_char_rom(mem::CharSet::LowerUpper, FONT);
    mem::fill(SET, 2048, 0);
    let mut dycp = fx::Dycp::new(SET, 6, FONT);
    mem::fill(SCREEN, 1000, 255);
    dycp.show(SCREEN, 8);
    self.dycp = Some(dycp);
    self.paint();
}
```

Während die Balken zu sehen sind, bei ausgeschaltetem Bildschirm:

- Die Schrift: 2 KB aus dem ROM. Ihre Codes 128 bis 255 landen im Zeichensatz des Bands, der danach gelöscht wird.
- `fx::Dycp::new(SET, 6, FONT)`: ein Band aus 6 Zeilen, das in `SET` zeichnet, Buchstaben aus `FONT`.
  [DYCP](../dycp/README.de.md) erklärt das Band.
- Der Rest des Bildschirms zeigt Zeichen 255, das das Band nie nutzt (es hat 0 bis 239): leer.
- `dycp.show(SCREEN, 8)`: die Codes des Bands auf dem Bildschirm, Zeilen 8 bis 13.
- `paint`: der Regenbogen im Farb-RAM, `dim` Stufen dunkler.

Nichts davon berührt die Register des VIC oder Speicher, den die Balken nutzen: Der VIC zeigt nur den Rahmen.

```rust
fn start(&mut self) {
    vic::BORDER.write(Color::Black);
    vic::BACKGROUND0.write(Color::Black);
    VideoLayout::text(SCREEN, SET).apply();
    vic::CONTROL2.write(Control2::empty());
    irq::modify_control1(|_| Control1::DISPLAY_ON | Control1::ROWS25 | Control1::from_bits_truncate(3));
    irq::set_rasters(&QUIET);
}
```

Der Wechsel: Alles ist fertig, also schaut der VIC nur woandershin. 38 Spalten, der Bildschirm an, 25 Zeilen,
senkrechtes Scrollen 3, das übliche des C64. Ein Teil setzt alle Register, auf die es ankommt: Der Teil davor kann
alles hinterlassen haben. `QUIET` ist ein Eintrag bei Zeile 251, der nichts tut; solange eine Tabelle läuft, zählt
`irq::frames`.

```rust
fn run(&mut self) -> bool {
    let text: &[u8; 40] = LOOPED[self.first..self.first + 40].try_into().unwrap();
    fx::sample(&WAVE, self.phase.wrapping_sub(self.fine), 8, &mut self.heights);
    vic::wait_line(163);
    if let Some(d) = &mut self.dycp {
        d.draw(text, &self.heights);
    }
```

Ein Bild von [DYCP](../dycp/README.de.md): 40 Buchstaben, 40 Höhen aus der Welle, unter dem Band gezeichnet (Zeilen
115 bis 162), fertig bei Zeile 54 des nächsten Bilds. `run` gibt `false` zurück: Der Moment 1000 der Musik beendet den
Teil.

```rust
fn fade(&mut self) -> bool {
    for _ in 0..8 {
        self.run();
    }
    self.dim += 1;
    self.paint();
    self.dim == 4
}
```

Die Buchstaben laufen weiter, während der Regenbogen dunkler wird: 8 Bilder, eine Stufe dunkler, 4-mal.

### Teil 3: das Ende

```rust
fn put(row: u16, column: u16, text: &str) {
    for (i, b) in text.bytes().enumerate() {
        let code = if b.is_ascii_lowercase() { b - 96 } else { b };
        mem::ram_write(0x0400 + 40 * row + column + i as u16, code);
    }
}
```

Text als Bildschirmcodes des Zeichensatzes mit Kleinbuchstaben: Dort sind `a` bis `z` die Codes 1 bis 26 (ASCII 97 bis
122, weniger 96); Großbuchstaben, Ziffern und Zeichen behalten ihre ASCII-Codes. Das `prepare` des Endes schreibt auf den
Bildschirm bei `$0400`, während die Welle abblendet: Der VIC zeigt den bei `$C000`. Sein `start` macht das Farb-RAM
Cyan und schaltet zurück auf `VideoLayout::START`, die Aufteilung, mit der jedes Programm beginnt.

### Alle drei

```rust
fn start() {
    vic::BORDER.write(Color::Black);
    assets::music::TITLE.play();
    irq::set_kernal_tick(false);
    let mut wave = Wave { dycp: None, heights: [0; 40], first: 0, fine: 0, phase: 0, dim: 0 };
    demo::run(
        &mut [
            demo::Step::new(&mut Bars, Until::Music(200)),
            demo::Step::new(&mut wave, Until::Music(1000)),
            demo::Step::new(&mut End, Until::Done),
        ],
        None,
    );
}
```

- `assets::music::TITLE.play()`: das Stück aus `assets/music.song.ron`; die IDE schreibt daraus `src/assets.rs`. Seine
  Uhr beginnt hier.
- `irq::set_kernal_tick(false)`: Der 60-Hz-Takt des KERNAL (Tastatur, Uhr) nähme dem Zeichnen der Welle Zeit.
- `demo::run`: die Teile der Reihe nach. `Until::Done` bei einem Teil ohne `run`: für immer. `None`: kein Lader, nichts
  kommt von der Diskette.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| die Reihenfolge der Teile, die Übergänge | Rust (`c64::demo`) | ein paar Entscheidungen pro Bild |
| die Balken | Rust, in Raster-Interrupts | eine Farbe alle 12 Zeilen braucht keinen genauen Zyklus |
| die Welle | dem Assembler des SDK (`fx::Dycp`, `fx::sample`) | siehe das Beispiel DYCP |
| die Musik und ihre Uhr | dem Player in 6502-Assembler | 50-mal in der Sekunde, was die Teile auch tun |

Nach dem Beispiel `little_demo` des SDK, ohne sein Laden von der Diskette. Mehr im SDK: `docs/effects/demo.md`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `demo::run(steps, loader)` | die Teile der Reihe nach, jeden Schritt zu seiner Zeit |
| `demo::Step::new(part, until)` | ein Teil und wann er endet |
| `demo::Part`: `prepare`, `start`, `runs`, `run`, `fade`, `stop` | die fünf Schritte; alle außer `start` dürfen fehlen |
| `Until::Music(moment)`, `Until::Done` | bis zum Moment des Stücks; für immer (oder bis `run` es sagt) |
| `demo::darker(color)` | eine Farbe eine Stufe dunkler, höchstens 4 bis Schwarz |
| `Raster::new(line, handler)`, `irq::set_rasters(table)` | eine Rastertabelle, und der Wechsel zu ihr |
| `irq::modify_control1`, `Control1::DISPLAY_ON` | der Bildschirm aus und an, ohne den Raster-Interrupt zu stören |
| `irq::set_kernal_tick(false)` | kein Takt des KERNAL |
| `mem::zero_page!` | Variablen in der Zeropage |
| `mem::copy_char_rom(set, address)` | eine Kopie des Zeichen-ROM |
| `mem::fill(address, length, value)`, `mem::ram_write(address, value)` | Speicher gefüllt, ein Byte geschrieben |
| `fx::Dycp::new`, `show`, `draw` | das Band der Welle |
| `fx::sine(middle, amplitude)`, `fx::sample(table, angle, step, heights)` | die Tabelle der Welle, 40 Höhen daraus |
| `color_ram::write`, `screen::cell(column, row)` | eine Farbe an einem Platz des Bildschirms |
| `VideoLayout::text(screen, set).apply()`, `VideoLayout::START` | Bank des VIC, Bildschirm und Zeichen |
| `vic::set_scroll_x`, `vic::wait_line`, `vic::wait_frames` | feines Scrollen, Warten auf eine Zeile, auf Bilder |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

Speicher ist das, was einer Demo zuerst ausgeht.

| Adresse | Was |
|---|---|
| `$0400`–`$07E7` | der Bildschirm des Endes |
| unter `$A000` | das Programm, mit `small = true` erstellt: Es muss enden, wo das Stück beginnt |
| ab `$A000` | das Stück und sein Player |
| unter `$C000` | der Stack des Programms, nach unten zum Stück hin wachsend: `c64::main!(start, stack_top = 0xC000)` |
| `$C000`–`$C3E7` | der Bildschirm der Welle |
| `$C400`–`$C7FF` | die Schrift: Codes 0 bis 127 des Zeichensatzes mit Kleinbuchstaben |
| `$C800`–`$CFFF` | die Zeichen des Bands, in jedem Bild neu gezeichnet |

## Probier das

- **`Until::Space` für die Welle**: Sie ist zu sehen, bis jemand die Leertaste drückt.
- **Ein vierter Teil**: das Plasma oder der Würfel der anderen Beispiele, als `Part` mit `run`.
- **Ein anderes Stück**: Öffne `assets/music.song.ron` im Tracker und leg die Momente auf seine Schläge.

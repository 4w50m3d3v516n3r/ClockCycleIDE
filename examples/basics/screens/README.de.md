# REU und GeoRAM

Vier Bildschirme, jeder einmal gezeichnet und in einer Speichererweiterung weggelegt: Danach holt das Programm sie nur noch
zurück, einen in jeder Sekunde. Ein ganzer Bildschirm mit seinen Farben kommt schneller zurück, als der Strahl ein Zehntel eines
Bildes zeichnet.

![Was es zeigt](picture.png)

**Was du hier lernst:** was eine REU und eine GeoRAM sind, wie das Programm eine findet und einen Teil davon mit einem Namen
bekommt, wie Bytes hinein- und herauskommen, warum die Farben einen eigenen Aufruf brauchen und wie VICE eine Erweiterung bekommt.

## Mehr Speicher, außerhalb des C64

64 KB sind alles, was ein C64 hat: Das Programm, seine Daten und der Bildschirm teilen sie sich. Eine **Erweiterung** wird hinten in den
Port gesteckt und bringt viel mehr. Der Prozessor sieht diesen Speicher nicht direkt: Bytes werden hinein- und herauskopiert.

- Eine **REU** (RAM Expansion Unit) hat einen eigenen Chip, der kopiert: Er nimmt dem Prozessor den Bus und bewegt in jedem Takt
  ein Byte. Die von Commodore hatten 128, 256 oder 512 KB; Nachbauten und die Ultimate-Module haben bis zu 16 MB.
- Eine **GeoRAM** zeigt eine Seite ihres Speichers, 256 Bytes, bei `$DE00`–`$DEFF`; zwei Register wählen, welche Seite. Der Prozessor
  kopiert, etwa 16 Takte pro Byte: langsamer als eine REU, tausendmal schneller als eine Diskette.

`expansion` aus dem SDK hat eine API für beide. Dieses Programm läuft mit jeder.

![Der Speicher des C64 und der der Erweiterung: der Katalog in ihrer ersten Seite, der Teil namens „screens“ mit vier Bildschirmen zu 2 KB und was stash und fetch kopieren](pictures/de/expansion.svg)

## Die Erweiterung in VICE

`project.toml` gibt VICE eine REU mit 512 KB:

```toml
[vice]
model = "pal"
expansion = "reu"
expansion-size = 512
```

Debugging starten (F5) und Starten ohne Debugging (Strg+F5) starten VICE damit. Schreib stattdessen `"georam"`, und dasselbe Programm sagt „kept in the GeoRAM“. Ohne
diese Zeilen hat VICE keine Erweiterung, und das Programm sagt das und endet.

## Mit Namen geteilt

Auch andere Teile eines Programms wollen die Erweiterung vielleicht: `ui` aus dem SDK legt dort ab, was seine Kästen verdecken, eine
RAM-Disk ihre Dateien. Deshalb nimmt sie sich niemand einfach. Die erste Seite der Erweiterung ist ein **Katalog**:
`claim("screens", 8192)` sucht 8 KB, die niemand hat, schreibt den Namen und den Platz in den Katalog und gibt eine `Region`, den Teil,
der dem Programm gehört. Mit demselben Namen noch einmal gefragt, gibt es denselben Teil, auch nach einem Reset: Solange der Strom
bleibt, bleiben auch die Bytes dort.

## Wie lange es dauert

| | zum Start | ein Byte | ein Bildschirm aus 1.000 Bytes |
|---|---|---|---|
| REU | etwa 720 Takte | 1,1 Takte | etwa 2.000 Takte, ein Zehntel eines Bildes |
| GeoRAM | etwa 1.460 Takte | 16 Takte | etwa 17.000 Takte, das meiste eines Bildes |

Das Programm wartet, bis der Strahl unter dem Bild ist (`vic::wait_line(vic::LAST_LINE + 1)`), bevor es kopiert: Mit einer REU sind
beide Kopien fertig, bevor das nächste Bild beginnt, und niemand sieht einen halben Bildschirm.

## Das Programm, Stück für Stück

```rust
const SCREEN: u32 = 2048;
const COLORS: [(Color, Color); 4] = [(Color::Blue, Color::LightBlue), (Color::Brown, Color::Yellow), (Color::Green, Color::LightGreen), (Color::Red, Color::LightRed)];
```

- Jeder Bildschirm bekommt 2 KB der Erweiterung: seine 1.000 Zeichen am Anfang, seine 1.000 Farben 1 KB weiter.
- `COLORS`: die dunkle und die helle Farbe jedes der vier Bildschirme.

```rust
let Some(mut found) = expansion::find() else {
    println!("No REU or GeoRAM here.");
    println!("In VICE: -reu -reusize 512");
    return;
};
```

- `expansion::find()` sucht eine REU und, wenn keine da ist, eine GeoRAM: `Some(Expansion)` oder `None`. Es schreibt ein paar
  Testbytes und legt zurück, was dort war.
- `let ... else`: Ohne Erweiterung sagt das Programm, was VICE braucht, und endet.

```rust
let Ok(screens) = found.claim("screens", 4 * SCREEN) else {
    println!("The expansion is full.");
    return;
};
```

`claim` gibt den Teil von 8 KB namens „screens“ oder einen Fehler: Die Erweiterung ist voll, sie hat schon 15 Namen, oder „screens“
wurde mit einer anderen Länge belegt.

```rust
for n in 0..4u8 {
    draw(n, &found);
    screens.stash(n as u32 * SCREEN, 0x0400, 1000);
    screens.stash_io(n as u32 * SCREEN + 1024, color_ram::BASE, 1000);
}
```

- `draw` malt Bildschirm `n` auf die langsame Art, Zeichen für Zeichen.
- `stash(at, address, len)` kopiert `len` Bytes aus dem Speicher des C64 ab `address` an den Platz `at` in der Region: die 1.000 Zeichen
  ab `$0400`. BASIC 7 von Commodore nannte das STASH.
- `stash_io` tut dasselbe für das Farb-RAM bei `$D800` (`color_ram::BASE`). Es ist ein Chip, kein Speicher: `stash` liest immer das
  RAM, auch wo Chips sind, und bekäme das RAM darunter.

```rust
let mut n = 0;
loop {
    vic::wait_line(vic::LAST_LINE + 1);
    screens.fetch(n * SCREEN, 0x0400, 1000);
    screens.fetch_io(n * SCREEN + 1024, color_ram::BASE, 1000);
    vic::wait_frames(50);
    n = (n + 1) % 4;
}
```

- `fetch` und `fetch_io` kopieren in die andere Richtung: aus der Erweiterung in den Bildschirm und das Farb-RAM.
- `vic::wait_frames(50)`: eine Sekunde auf einem PAL-C64. `% 4` geht von Bildschirm 4 zurück zu Bildschirm 1.

```rust
fn draw(n: u8, found: &expansion::Expansion) {
    screen::clear();
    let (dark, light) = COLORS[n as usize];
    for row in 0..25u8 {
        let mut stripe = [0xA0u8; 40];
        for (column, code) in stripe.iter_mut().enumerate() {
            if (column as u8 + row + 2 * n) % 8 < 4 {
                *code = 0xE0;
            }
        }
        screen::draw_block(0, row, 40, &stripe, |code| if code == 0xE0 { light } else { dark });
    }
```

- Jede Zeile sind 40 Bildschirmcodes: `$A0` und `$E0` sehen beide wie ein volles Kästchen aus. Das Programm nimmt die zwei Codes nur,
  um die Farben auseinanderzuhalten.
- `(column + row + 2 × n) % 8 < 4`: vier Kästchen hell, vier dunkel, in jeder Zeile einen Platz weiter: schräge Streifen. `2 × n`
  verschiebt sie auf jedem Bildschirm.
- `screen::draw_block(column, row, width, codes, colour)` schreibt die Codes und für jeden die Farbe, die die Funktion gibt.

```rust
let kind = match found.kind() {
    expansion::Kind::Reu => "REU",
    expansion::Kind::GeoRam => "GeoRAM",
};
println!("kept in the {kind}");
screen::move_to(8, 13);
println!("of {} KB", found.size() / 1024);
```

`kind()` sagt, welche Erweiterung gefunden wurde, `size()`, wie viele Bytes sie hat: 524.288 bei 512 KB.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `expansion::find()` | eine REU oder eine GeoRAM, oder `None` |
| `Expansion::claim(name, len)` | ein Teil der Erweiterung, der dem Programm gehört, mit einem Namen |
| `Expansion::kind()`, `size()` | welche und wie groß |
| `Region::stash(at, address, len)` | aus dem RAM des C64 in die Erweiterung |
| `Region::fetch(at, address, len)` | aus der Erweiterung ins RAM des C64 |
| `stash_io`, `fetch_io` | dasselbe für das Farb-RAM und die Chips, wie der Prozessor sie sieht |
| `screen::draw_block` | eine Zeile Bildschirmcodes mit ihren Farben |
| `vic::wait_line`, `vic::wait_frames` | wartet auf eine Zeile des Strahls oder auf ganze Bilder |

Im Editor zeigt die Maus über einem Namen seine Beschreibung, F12 springt zu ihm.

## Speicher

| Adresse | Was |
|---|---|
| `$0400`–`$07E7` | der Textbildschirm: was `fetch` zurückholt |
| `$D800`–`$DBE7` | das Farb-RAM: was `fetch_io` zurückholt |
| `$DF00`–`$DF0A` | die Register der REU (die einer GeoRAM sind bei `$DFFE`, `$DFFF`, ihre Seite bei `$DE00`) |
| Erweiterung `$00000`–`$000FF` | der Katalog: wer welchen Teil belegt hat |
| Erweiterung, 8 KB | „screens“: viermal 1.000 Zeichen und 1.000 Farben |

## Probier das

- **Eine GeoRAM**: Schreib `expansion = "georam"` in `project.toml`. Schau genau hin: Die Kopie dauert länger als ein Bild, und einen
  Moment lang zeigt der Strahl einen Teil des alten Bildschirms und einen Teil des neuen.
- **Keine Erweiterung**: Lösch die zwei Zeilen. Was sagt das Programm?
- **Schneller**: `vic::wait_frames(5)` statt 50: zehn Bildschirme in der Sekunde, und mit einer REU immer noch keine halben.
- **Acht Bildschirme**: `claim("screens", 8 * SCREEN)` und `% 8`. VICE behält die Bytes der Erweiterung, solange er offen ist, also hat
  sein Katalog noch „screens“ mit 8 KB vom Lauf davor, und `claim` gibt einen Fehler: Das Programm sagt, die Erweiterung sei voll.
  `found.release("screens");` vor dem Belegen gibt den Namen frei.

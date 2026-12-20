# Disketten-Ein- und -Ausgabe

Drei Level sind Dateien auf der Diskette; das Programm lädt sie nacheinander und zeichnet sie. Der Highscore
ist auch eine Datei auf der Diskette: Er wird am Anfang gelesen, und ein neuer wird gespeichert und wieder
gelesen.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie Dateien vom PC auf die Diskette des Programms kommen, wie das Programm sie lädt,
warum die Bytes eines Textes nicht die Codes des Bildschirms sind, wie eine Zahl zu zwei Bytes wird und
zurück, und wie man eine Datei sicher ersetzt.

## Vom PC auf die Diskette

Ein C64 lädt nicht aus seinem eigenen Speicher, sondern von der **1541**, einem Diskettenlaufwerk mit eigenem
Prozessor, über ein langsames serielles Kabel. Der KERNAL im ROM weiß, wie man mit ihr spricht: eine Datei
mit ihrem Namen öffnen, Bytes lesen, sie schließen. `file::load` tut alle drei.

![Der Weg eines Levels: die Textdatei auf dem PC, die Diskette, die der Build macht, file::load im Programm und die drei Level auf dem Bildschirm](pictures/de/journey.svg)

Der Build macht ein Diskettenabbild mit dem Programm und den Dateien aus `levels/`. `example.toml` zählt sie
auf, und die IDE schreibt sie in die `Cargo.toml` des Projekts:

```toml
[package.metadata.c64]
disk-name = "levels"

[[package.metadata.c64.files]]
path = "levels/level1.txt"
name = "level1"
type = "data"
```

- `disk-name`: der Name der Diskette, bis zu 16 Zeichen.
- `path`: die Datei auf dem PC, von `Cargo.toml` aus gesehen. `name`: ihr Name auf der Diskette.
- `type = "data"`: eine Datei für `file::load`. Auf der Diskette ist sie eine PRG-Datei, die mit zwei Bytes
  einer Adresse beginnt; `file::load` lässt sie wieder weg.

**Debuggen > Starten ohne Debugging** (Strg+F5) legt die Diskette in Laufwerk 8, nicht nur das Programm in
den Speicher, also sind die Dateien da. Das Licht des Laufwerks ist an, während es lädt: Das dauert ein paar
Sekunden, wie auf einem echten C64.

## Von den Bytes des Textes auf den Bildschirm

![Was draw() aus jedem Byte eines Levels macht: seinen Bildschirmcode und seine Farbe](pictures/de/codes.svg)

Die Level sind Text: Zeilen aus 12 Zeichen, jede endet mit `\n`. `draw` setzt jedes Zeichen auf den
Bildschirm, aber der Bildschirmspeicher nimmt nicht die Zeichencodes des PC: Er nimmt die
**Bildschirmcodes** des C64, also wird `@` (64) zu 0, und eine Wand wird zu 160, einem vollen Kästchen.

## Der Highscore

![Die Punkte als zwei Bytes, die drei Schritte von file::replace und das Lesen beim nächsten Start](pictures/de/score.svg)

Ein `u16` sind zwei Bytes. `to_le_bytes` gibt sie mit dem niedrigen zuerst, so wie der 6502 Zahlen ablegt,
und `from_le_bytes` macht wieder die Zahl daraus.

Speichern ist `file::replace`: Eine Diskette kann keine zwei Dateien mit demselben Namen haben, also geht
der alte Highscore zuerst, aber nur, wenn der neue passt. Der zweite Start des Programms findet ihn.

## Das Programm, Stück für Stück

```rust
static LEVELS: [&str; 3] = ["level1", "level2", "level3"];
const BEST: &str = "best";
const SCREEN: u16 = 0x0400;
```

Die Namen der Dateien auf der Diskette, und wo der Textbildschirm im Speicher liegt.

```rust
let mut two = [0u8; 2];
let best = match file::load(BEST, &mut two) {
    Ok(2) => u16::from_le_bytes(two),
    _ => 0,
};
```

- `file::load(name, &mut bytes)` liest die Datei nach `bytes` und gibt, wie viele kamen, oder einen Fehler.
- `Ok(2)`: genau zwei Bytes. Alles andere, auch „keine solche Datei“ auf einer neuen Diskette, gibt 0.

```rust
for (n, name) in LEVELS.iter().enumerate() {
    let mut level = [0u8; 200];
    let length = match file::load(name, &mut level) {
        Ok(l) => l,
        Err(e) => {
            println!("{name}: {e}");
            continue;
        }
    };
    let coins = draw(&level[..length], 1 + n as u8 * 13, 4);
    score += coins as u16 * 10;
}
```

- `enumerate()` gibt jeden Namen mit seiner Nummer `n`: 0, 1, 2.
- `[0u8; 200]`: Platz für ein Level. Eine größere Datei gibt `TooBig`.
- `Err(e)`: `{e}` gibt aus, was schiefging, als Text; `continue` macht mit dem nächsten Level weiter.
- `&level[..length]`: nur die Bytes, die kamen. Level `n` wird bei Spalte `1 + n × 13` gezeichnet, Zeile 4.
- 10 Punkte für jede Münze.

```rust
if score > best {
    match file::replace(BEST, &score.to_le_bytes()) {
        Ok(()) => println!("Saved."),
        Err(e) => println!("Not saved: {e}"),
    }
```

Nur ein neuer Highscore wird gespeichert; dann wird er von der Diskette zurückgelesen, um sicherzugehen.

```rust
fn draw(text: &[u8], column: u8, row: u8) -> u8 {
    let (mut x, mut y, mut coins) = (0u8, 0u8, 0u8);
    for &c in text {
        if c == b'\n' {
            (x, y) = (0, y + 1);
            continue;
        }
        let (code, color) = match c {
            b'#' => (160, Color::Brown),
            b'*' => {
                coins += 1;
                (b'*', Color::Yellow)
            }
            b'@' => (0, Color::White),
            _ => (b' ', Color::Black),
        };
        if x < 12 && row + y < 25 {
            let place = screen::cell(column + x, row + y);
            mem::ram_write(SCREEN + place, code);
            color_ram::write(place, color);
        }
        x += 1;
    }
    coins
}
```

- `x`, `y`: der Platz im Level. `\n` beginnt die nächste Zeile.
- `match` gibt jedem Zeichen seinen Bildschirmcode und seine Farbe und zählt die Münzen.
- `x < 12 && row + y < 25`: nur was passt, damit eine falsche Datei nicht über den Bildschirm hinaus schreibt.
- `screen::cell(column, row)` ist der Platz, `row × 40 + column`; der Code kommt nach `$0400 + Platz`, die
  Farbe ins Farb-RAM.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `file::load(name, &mut bytes)` | liest eine Datei; wie viele Bytes, oder einen Fehler |
| `file::replace(name, &bytes)` | schreibt eine Datei, anstelle der alten, wenn sie passt |
| `file::Error` | was schiefging, als Text: kein Laufwerk, keine Diskette, keine solche Datei, die Diskette ist voll, zu groß |
| `u16::from_le_bytes`, `to_le_bytes` | eine Zahl aus zwei Bytes und zurück (von Rust selbst) |
| `screen::cell`, `mem::ram_write`, `color_ram::write` | ein Zeichen auf dem Bildschirm |
| `[package.metadata.c64]` in `Cargo.toml` | der Name und die Dateien der Diskette |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| im Programm | 200 Bytes für ein Level, 2 für den Highscore: Dorthin werden die Dateien geladen |
| `$0400`–`$07E7` | der Textbildschirm, auf den die Level gezeichnet werden |
| auf der Diskette | 35 Spuren zu 17 bis 21 Blöcken von 256 Bytes: 664 Blöcke frei auf einer leeren Diskette |

## Probier das

- **Ein viertes Level**: Zeichne `levels/level4.txt`, trag es in `Cargo.toml` und in `LEVELS` ein
  (`[&str; 4]`) und gib `draw` einen Platz dafür: Vier Level zu 12 passen nicht nebeneinander.
- **Ein kaputtes Level**: Benenne `level2` in `LEVELS` in `level9` um. Was sagt das Programm?
- **Die Zeit statt der Punkte**: Speichere `irq::frames()` oder einen eigenen Zähler.
- **Drei beste Ergebnisse**: Bewahre sie in einer Datei von 6 Bytes auf.

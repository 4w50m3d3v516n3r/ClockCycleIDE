# AGSP: any given screen position

Eine Welt aus 64 × 64 Zeichen, viermal der Bildschirm, gleitet in jede Richtung vorbei, weich, und der Bildschirm wird
nie kopiert. Nur die Zeichen, die an den Rändern hereinkommen, werden geschrieben.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie drei Tricks des VIC (eine Lücke, Line Crunch und VSP) den Bildschirm bei jedem seiner
1.024 Zeichen beginnen lassen; warum die Lücke so lang ist, wie das Stauchen kurz ist; wie eine Welt, größer als der
Bildschirm, scrollt, indem nur ihre Ränder geschrieben werden; und wohin sie geschrieben werden, damit kein Bild sie
halb fertig zeigt.

## Wie es funktioniert

`fx::agsp` lässt den Bildschirm bei jedem seiner 1.024 Zeichen beginnen: Ein Schritt zur Seite rückt den Anfang um 1,
ein Schritt um eine Zeile um 40. Es verbindet drei Tricks des VIC in einem schwarzen Band über der ersten Zeile:

1. **Eine Lücke** ([FLD](../fld/README.de.md)): Rasterzeilen, in denen keine Textzeile beginnt.
2. **Line Crunch**: `start / 40` Rasterzeilen, von denen jede den Anfang des Bildschirms um eine ganze Zeile rückt.
3. **[VSP](../vsp/README.de.md)**: eine Rasterzeile, die ihn um den Rest rückt, `start % 40` Zeichen.

Die Lücke ist so lang, wie das Stauchen kurz ist, also beginnt die erste Zeile immer bei derselben Rasterzeile, was
`start` auch ist. Das feine Scrollen verschiebt den Rest um Punkte: `$D016` zur Seite, das zweite Argument von
`fx::agsp` nach oben und unten. 38 Spalten und 24 Zeilen verdecken die Ränder, die gerade geschrieben werden.

![Das Band der Zeilen 46 bis 78 für die Starts 0, 517 und 1000, und die 1.024 Bytes, die die Zeilen für Start 517 zeigen](pictures/de/lines.svg)

> [!WARNING]
> **Auf manchen C64 verdirbt VSP den Speicher**: Bytes bei `$xx07`, `$xx0F`, ... können sich ändern. Eine Demo nimmt
> das Risiko in Kauf; ein Spiel, das seine Daten behalten muss, schützt sie. Mit `start % 40` = 0 geschieht kein VSP.
> VICE zeigt den Fehler nur mit `-VICIIvspbug`.

## Zeiten

```text
Zeile  34 ─── der Interrupt: Die Routine bereitet ihre Werte vor
Zeile  48 ░░░ die Lücke: keine Zeile beginnt
          ░░░ Line Crunch: start / 40 Zeilen, je eine Zeile
          ░░░ VSP: eine Zeile, start % 40 Zeichen
Zeile  75 ▓▓▓ die erste Zeile (plus fine), 22 Zeilen der Welt
Zeile 250 ─── Hauptprogramm: der neue Start und das Scrollen, dann die Zeichen, die hereinkommen
```

Von Zeile 34 bis zur ersten Zeile gehört der Prozessor der Routine; der Rest des Bilds gehört dem Hauptprogramm. Auf
PAL bleiben 855 Tausendstel dessen, was ein gewöhnlicher Textbildschirm übrig lässt.

![Die Welt aus Räumen mit dem Bildschirm, der darüber wandert, und wohin die Zeichen eines Schritts geschrieben werden](pictures/de/world.svg)

## Das Programm, Stück für Stück

```rust
static mut WORLD: [u8; SIZE * SIZE] = [0; SIZE * SIZE];
static mut PAINT: [u8; SIZE * SIZE] = [0; SIZE * SIZE];
```

Die Welt: 64 × 64 Bildschirmcodes, und eine Farbe für jeden Platz, je 4 KB.

```rust
let room = (x / 16 + y / 8 * 3) % 8;
let (code, color) = if x % 16 == 0 || y % 8 == 0 {
    (0xA0, ROOMS[room]) // a wall: a reversed space, all colour
} else if x % 4 == 2 && y % 4 == 2 {
    (0x51, Color::White) // a ball
} else if (x + y) % 4 == 0 {
    (0x2E, ROOMS[room]) // a dot on the floor
} else {
    (0x20, Color::Black)
};
```

`build` macht Räume aus 16 × 8 Zeichen: Wände auf jeder 16. Spalte und jeder 8. Zeile, ein Ball alle 4 Plätze, Punkte
auf dem Boden dazwischen. `* 3` gibt benachbarten Räumen verschiedene Farben.

```rust
fn put_row(at: u16, x: u16, y: u16, n: u16) {
```

Kopiert `n` Plätze aus Zeile `y` der Welt, ab Spalte `x`, in den Bildschirm ab seinem Zeichen `at`, und die Farben
ebenso. Der Bildschirm geht bei 1.024 herum und die Welt bei 64: Die Kopie geht in Stücken, in denen keines von beiden
herumgeht, etwa 30 Zyklen pro Platz.

```rust
fn put_column(at: u16, x: u16, y: u16) {
```

Ein Platz in jeder der 22 Zeilen: 40 weiter auf dem Bildschirm, 64 weiter in der Welt. Addieren statt Multiplizieren.

```rust
static HILL: [u8; 512] = {
```

`HILL[x] = x × (512 − x) × 15 / 4.096`: eine Parabel von 0 bis 240 und zurück, beim Übersetzen gemacht. Zwei davon,
eine kopfüber, ergeben `wave`, eine Art Sinus von −240 bis 240 für einen Winkel von 0 bis 1.023. Eine Tabelle, weil die
Multiplikation in 32 Bits jedes Mal 1.000 Zyklen brauchte.

```rust
fn camera(t: u16) -> (u16, u16) {
    let x = 256 + wave(t);
    let y = 256 + wave(t.wrapping_mul(2).wrapping_add(256));
    (x as u16 & 511, y as u16 & 511)
}
```

Wo die linke obere Ecke des Bildschirms in Bild `t` ist, in Pixeln der Welt aus 512 × 512. Auf und ab geht doppelt so
schnell wie zur Seite und ein Viertel weiter: Die Kamera geht auf einem Bogen hin und zurück, herum in 1.024 Bildern.
Höchstens 4 Pixel pro Bild: Ein Zeichen ist das Meiste, dem die Schleife folgen kann.

```rust
VideoLayout::text(0x0400, 0x1000).apply();
vic::CONTROL2.modify(|c| c - vic::Control2::COLS40);
irq::modify_control1(|c| c - vic::Control1::ROWS25);
```

- Der Bildschirm bei `$0400` und das Zeichen-ROM mit Grafikzeichen: Der Ball ist darunter.
- 38 Spalten und 24 Zeilen: Sie verdecken die Ränder, wo die neuen Zeichen hereinkommen. `irq::modify_control1`, nicht
  `vic::CONTROL1`: `$D011` hält auch ein Bit der Zeile des Raster-Interrupts.

```rust
let (right, left) = match (cx / 8).wrapping_sub(x) & 63 {
    0 => (false, false),
    1 => (true, false),
    63 => (false, true),
    _ => unreachable!("the camera moves one character at most"),
};
```

Wie sich das Zeichen der Ecke seit dem letzten Bild bewegt hat: 0, 1 nach rechts, oder 63, das in einer Welt aus 64
gleich −1 ist. Ebenso auf und ab.

```rust
if right {
    (at, x) = ((at + 1) & 1023, (x + 1) & 63);
} else if left {
    (at, x) = (at.wrapping_sub(1) & 1023, x.wrapping_sub(1) & 63);
}
```

Ein Schritt zur Seite: Der Anfang des Bildschirms rückt um 1, die Spalte der Welt um 1. Ein Schritt um eine Zeile: 40
und 1.

```rust
let cols = if right { COLS - 1 } else { COLS };
if left {
    put_column(at, x, y);
}
if down {
    put_row(at + 40 * (ROWS - 1), x, y + ROWS - 1, cols);
} else if up {
    put_row(at, x, y, cols);
}
```

Die neuen Zeichen, geschrieben, während dieses Bild noch läuft: Eine neue linke Spalte liegt in Spalte 39 dieses
Bilds, die 38 Spalten verdecken; eine neue Zeile liegt in den 144 Zeichen unter den 22 Zeilen. Eine neue rechte Spalte
liegt in Spalte 0 dieses Bilds, von der 38 Spalten noch 1 bis 8 Pixel zeigen: Sie wartet.

```rust
let entry = fx::agsp(at, 7 - (cy & 7) as u8);
vic::wait_line(250);
LIST.set(0, entry);
vic::set_scroll_x(7 - (cx & 7) as u8);
if right {
    put_column(at + COLS - 1, x + COLS - 1, y);
}
```

- Der Eintrag wird vor dem Warten gebaut: `LIST.set` braucht dann etwa 600 Zyklen.
- Bei Zeile 250: Der Start, das feine Scrollen nach unten (`7 − cy & 7`, im Eintrag) und das zur Seite ändern sich
  zusammen. In einem Bild geändert, zeigten sie es zerrissen.
- Dann die neue rechte Spalte, jetzt Spalte 39 des Bildschirms, verdeckt.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| Lücke, Crunch und VSP | dem Assembler des SDK (`c64-fx`, `asm/agsp.s`) | Schreibzugriffe in genauen Zyklen in jeder Zeile des Bands |
| die Zeichen, die hereinkommen | Rust | 22 oder 40 Plätze pro Schritt, etwa 30 Zyklen jeder |
| wo die Kamera ist | Rust, mit einer Tabelle für die Welle | einmal pro Bild |

Nach dem Beispiel `wander` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/agsp.md` und `docs/effects/vsp.md`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `fx::agsp(start, fine)` | der Rastereintrag: Der Bildschirm beginnt bei Zeichen `start`, die erste Zeile `fine` Zeilen tiefer |
| `Copper::new`, `LIST.start()`, `LIST.set(index, entry)` | die Rastertabelle: beim Übersetzen geprüft, gestartet, geändert |
| `VideoLayout::text(screen, set).apply()` | der Bildschirm und die Zeichen |
| `vic::CONTROL2`, `Control2::COLS40` | 38 Spalten |
| `irq::modify_control1`, `Control1::ROWS25` | 24 Zeilen, ohne den Raster-Interrupt zu stören |
| `vic::set_scroll_x(dots)` | das feine Scrollen zur Seite |
| `vic::wait_line(line)` | wartet, bis der Strahl diese Zeile erreicht |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$0400`–`$07FF` | der Bildschirm: alle 1.024 Bytes, nicht nur 1.000 |
| `$D800`–`$DBFF` | das Farb-RAM: 1.024 Plätze, mit demselben Zähler gelesen |
| im Programm | `WORLD` und `PAINT`, je 4 KB |

## Probier das

- **Deine eigene Welt**: `build()` füllt `WORLD` mit Zeichen und `PAINT` mit Farben.
- **Eine schnellere Kamera**: höchstens ein Zeichen pro Bild, sonst können die Ränder nicht folgen.
- **Eine Kamera, die du lenkst**, mit dem Joystick: `joystick::port2()`, wie in
  [Tastatur und Joystick](../../basics/input/README.de.md); höchstens 4 Pixel pro Bild.

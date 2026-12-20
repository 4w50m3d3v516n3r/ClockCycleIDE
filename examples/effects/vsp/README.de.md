# VSP: variable screen position

Der ganze Bildschirm gleitet nach links, weich und ohne Ende, und kein Byte davon wird kopiert: Dem VIC wird gesagt,
den Bildschirm weiter hinten in seinem Speicher zu beginnen.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie der VIC eine Textzeile beginnt und ihre Zeichen zählt; wie eine Bad Line, die mitten in
einer Rasterzeile beginnt, den ganzen Bildschirm verschiebt; wie das und das feine Scrollen ein Scrollen um einzelne
Punkte ohne Kopieren ergeben; und warum VSP für Demos ist und nicht für ein Programm, dessen Daten überleben müssen.

## Wie es funktioniert

Der VIC beginnt eine Textzeile in einer *Bad Line*, einer Rasterzeile, deren unterste drei Bits gleich dem senkrechten
Scrollen sind (`$D011`): Dort liest er die 40 Zeichen der Zeile. `fx::vsp` macht die Rasterzeile direkt über der ersten
Textzeile **in ihrer Mitte** zur Bad Line, im richtigen von 40 Zyklen. Der VIC beginnt spät zu lesen, bekommt weniger
als 40 Zeichen, bevor die Rasterzeile endet, und die nächste Textzeile beginnt, wo er aufgehört hat: Der ganze
Bildschirm beginnt 0 bis 39 Zeichen weiter hinten. Das ist "DMA delay". Das feine Scrollen (`$D016`) verschiebt ihn
dazwischen um einzelne Punkte.

![Eine gewöhnliche Bad Line und die VSP-Zeile in Zyklen, und die 1.024 Bytes des Bildschirms mit den Zeilen, die sie zeigen](pictures/de/delay.svg)

Jede Zeile fließt in die darüber: Wo eine Zeile endet, zeigt sich der Anfang der nächsten. Deshalb haben hier alle 25
Zeilen dieselben 40 Zeichen und Farben, und der Schritt von 39 zurück auf 0 sieht aus wie ein Schritt mehr.
[AGSP](../agsp/README.de.md) nimmt Line Crunch dazu und scrollt eine eigene Welt.

> [!WARNING]
> **Auf manchen C64 verdirbt VSP den Speicher**: In jeder Seite können die Bytes bei `$xx07`, `$xx0F`, ... `$xxFF`
> Bits voneinander annehmen. Hier litte nur der Bildschirm. Nimm es für eine Demo, nicht für ein Programm, dessen Daten
> überleben müssen.

## Zeiten

```text
Zeile  40 ─── der Interrupt: Die Routine wartet mit dem Timer auf ihren Zyklus
Zeile  50 ─── die VSP-Zeile: $D011 geschrieben in Zyklus 53 − chars, die Zeile zeigt Schwarz
Zeile  51 ▓▓▓ die Zeilen, chars Zeichen weiter hinten beginnend
Zeile 251 ─── Hauptprogramm: chars und das feine Scrollen für das nächste Bild
```

![Der Fries, der pro Bild einen Punkt gleitet, die Zeilen eines Bilds, und die zerbrechlichen Bytes einer Seite](pictures/de/motion.svg)

Von Zeile 40 bis Zeile 50 gehört der Prozessor der Routine; Sprites müssen aus diesen Zeilen bleiben. Der Rest des
Bilds gehört dem Hauptprogramm, und es braucht nur zwei Schreibzugriffe.

## Das Programm, Stück für Stück

```rust
const SCREEN: u16 = 0x8400;
const CHARS: u16 = 0x9800;
```

- Der Bildschirm in der Bank 2 des VIC. Wo der VIC keine Zeile beginnt, zeigt er das letzte Byte der Bank, `$BFFF`: Das
  Programm legt dort eine 0 hin.
- `$9800`: In den Bänken 0 und 2 sieht der VIC das Zeichen-ROM bei `$1000` bis `$1FFF` und `$9000` bis `$9FFF`; seine
  zweite Hälfte, ab `$9800`, hat Kleinbuchstaben.

```rust
const FRIEZE: [u8; 40] = screen::codes(" Not a byte moves * VSP * DMA delay *   ", 0);
```

Was jede Zeile zeigt: 40 Zeichen. `screen::codes` macht beim Übersetzen Bildschirmcodes aus dem Text.

```rust
for j in 0..1024u16 {
    mem::ram_write(SCREEN + j, FRIEZE[(j % 40) as usize]);
    unsafe { ((0xD800 + j) as *mut u8).write_volatile(RAINBOW[(j % 40 / 5) as usize] as u8) };
}
```

- Alle 1.024 Bytes, nicht 1.000: Wenn der Bildschirm 39 Zeichen weiter hinten beginnt, liest der VIC bis Byte 1.038,
  und sein Zähler geht bei 1.024 herum.
- Das Farb-RAM ebenso: Es wird mit demselben Zähler gelesen, also wandern die Farben mit den Zeichen.

```rust
vic::CONTROL2.modify(|c| c - vic::Control2::COLS40);
LIST.start();
```

38 Spalten: Der Rahmen verdeckt die Spalten, wo das feine Scrollen Zeichen hinein- und hinausschiebt. `LIST.start()`
startet die Rastertabelle und den Timer, mit dem die Routine wartet.

```rust
vic::wait_line(251);
LIST.set(0, fx::vsp(chars));
vic::set_scroll_x(fine);
if fine == 0 {
    fine = 7;
    chars = if chars == 39 { 0 } else { chars + 1 };
} else {
    fine -= 1;
}
```

- Unter dem Bildschirm: Beide ändern sich für das nächste Bild zusammen, sonst zeigte ein Bild sie zerrissen.
- `LIST.set(0, fx::vsp(chars))`: Eintrag 0 der Tabelle mit dem neuen Platz.
- Ein Punkt pro Bild nach links: Das feine Scrollen geht 7, 6, ... 0; dann beginnt der Bildschirm ein Zeichen weiter
  hinten, und das Scrollen ist wieder 7. Nach 40 Zeichen ist er wieder bei 0: 320 Bilder, 6,4 Sekunden.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| das Schreiben mitten in der Zeile | dem Assembler des SDK (`c64-fx`, `asm/vsp.s`) | der richtige von 40 Zyklen |
| wo der Bildschirm beginnt, das feine Scrollen | Rust | einmal pro Bild, unter dem Bildschirm |

Nach dem Bildtest `fx_vsp` des SDK. Mehr im SDK: `docs/effects/vsp.md`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `fx::vsp(chars)` | der Rastereintrag: Der Bildschirm beginnt `chars` Zeichen weiter hinten |
| `Copper::new`, `LIST.start()`, `LIST.set(index, entry)` | die Rastertabelle: beim Übersetzen geprüft, gestartet, geändert |
| `screen::codes(text, 0)` | ein Text als Bildschirmcodes, beim Übersetzen |
| `mem::ram_write(address, value)` | ein Byte des Bildschirms |
| `VideoLayout::text(screen, set).apply()` | Bank des VIC, der Bildschirm und die Zeichen |
| `vic::CONTROL2`, `Control2::COLS40` | 38 Spalten |
| `vic::set_scroll_x(dots)` | das feine Scrollen, 0 bis 7 |
| `vic::wait_line(line)` | wartet, bis der Strahl diese Zeile erreicht |

Im Editor zeigt die Maus auf einem Namen seine Beschreibung, F12 springt dorthin.

## Probier das

- **Zeilen, die sich unterscheiden**: Schreib einen anderen Text in Zeile 5 und sieh seinen Anfang am Ende von Zeile 4.
- **Schneller**: zwei Punkte pro Bild statt einem.
- **Die dunkle Seite**: In VICE emuliert `-VICIIvspbug` einen C64, auf dem VSP den Speicher verderben kann; mit
  `-seed 2` tat es das in den Tests des SDK. Sieh ins Log von VICE.

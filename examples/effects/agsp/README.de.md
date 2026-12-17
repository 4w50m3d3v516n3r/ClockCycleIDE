# AGSP: any given screen position

Eine Welt aus 64 × 64 Zeichen, viermal der Bildschirm, gleitet in jede Richtung vorbei, weich, und der Bildschirm wird
nie kopiert. Nur die Zeichen, die an den Rändern hereinkommen, werden geschrieben.

![Was es zeigt](picture.png)

## Wie es funktioniert

`fx::agsp` lässt den Bildschirm bei jedem seiner 1.024 Zeichen beginnen: Ein Schritt zur Seite verschiebt den Anfang um 1, ein Schritt
um eine Zeile um 40. Es verbindet drei Tricks des VIC in einem schwarzen Band über der ersten Zeile:

1. **Eine Lücke** ([FLD](../fld/README.de.md)): Rasterzeilen, in denen keine Textzeile beginnt.
2. **Line Crunch**: `start / 40` Rasterzeilen, von denen jede den Anfang des Bildschirms um eine ganze Textzeile verschiebt.
3. **[VSP](../vsp/README.de.md)**: eine Rasterzeile, die ihn um den Rest verschiebt, `start % 40` Zeichen.

Die Lücke ist so lang, wie der Crunch kurz ist, also beginnt die erste Textzeile immer bei derselben Rasterzeile, was `start` auch ist.
Das feine Scrollen verschiebt den Rest um Punkte: `$D016` seitwärts, das zweite Argument von `fx::agsp` auf und ab. 38 Spalten
und 24 Zeilen verbergen die Ränder, die gerade geschrieben werden.

**Auf manchen C64 verändert VSP den Speicher**: Bytes bei `$xx07`, `$xx0F`, ... können sich ändern. Eine Demo geht dieses Risiko ein; ein Spiel,
das seine Daten behalten muss, schützt sie. VICE zeigt es nicht.

## Zeiten

```text
Zeile  34 ─── der Interrupt: die Routine bereitet ihre Werte vor
Zeile  48 ░░░ die Lücke: keine Textzeile beginnt
          ░░░ Line Crunch: start / 40 Zeilen, je eine Textzeile
          ░░░ VSP: eine Zeile, start % 40 Zeichen
Zeile  75 ▓▓▓ die erste Textzeile (plus fein), 22 Zeilen der Welt
Zeile 250 ─── Hauptprogramm: der neue Anfang und das Scrollen, dann die Zeichen, die hereinkommen
```

## Der Code

```rust
static LIST: Copper<1> = Copper::new([fx::agsp(0, 0)]);

        let entry = fx::agsp(at, 7 - (cy & 7) as u8);
        vic::wait_line(250);
        LIST.set(0, entry);
        vic::set_scroll_x(7 - (cx & 7) as u8);
```

Der Anfang, das feine Scrollen nach unten und das zur Seite ändern sich zusammen, unter dem Bildschirm: Mitten im Bild geändert,
würden sie es zerrissen zeigen.

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| Lücke, Crunch und VSP | dem Assembler des SDK (`c64-fx`, `asm/agsp.s`) | schreibt in genauen Zyklen in jeder Zeile des Bands |
| die Zeichen, die hereinkommen | Rust | 22 oder 40 Stellen pro Schritt, je etwa 30 Zyklen |
| wo die Kamera ist | Rust, mit einer Tabelle für die Welle | einmal pro Bild |

Nach dem Beispiel `wander` aus `c64-fx` des SDK. Mehr im SDK: `docs/effects/agsp.md` und `docs/effects/vsp.md`.

## Probier das

- Deine eigene Welt: `build()` füllt `WORLD` mit Zeichen und `PAINT` mit Farben.
- Eine schnellere Kamera: höchstens ein Zeichen pro Bild, sonst kommen die Ränder nicht mit.
- Eine Kamera, die du mit dem Joystick steuerst.

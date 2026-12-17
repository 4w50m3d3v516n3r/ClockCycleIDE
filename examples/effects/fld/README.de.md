# FLD: flexible line distance

Ein Logo fällt und springt, und kein Byte davon bewegt sich im Speicher: Dem VIC wird gesagt, seine Textzeilen
später zu beginnen. Der Text darunter bleibt, wo er ist.

![Was es zeigt](picture.png)

## Wie es funktioniert

Der VIC beginnt eine neue Textzeile in einer Rasterzeile, in der die untersten 3 Bits der Zeilennummer dem
senkrechten feinen Scrollen gleichen (`$D011`, Bits 0 bis 2). Ändere das Scrollen in jeder Zeile, bevor das
geschieht, und der VIC beginnt gar keine Textzeile: Er zeichnet leere Zeilen, eine **Lücke**, und alle Textzeilen darunter kommen
später.

Zwei Lücken: eine über dem Logo, 0 bis 40 Zeilen, und eine darunter, 40 Zeilen minus die erste. Zusammen sind sie
immer 40 Zeilen, also beginnen die Textzeilen unter dem Logo dort, wo sie es immer tun. Nach den Lücken ist das
Scrollen für den Rest des Bilds falsch; ein Eintrag bei Zeile 258 stellt es zurück auf 3.

## Zeiten

```text
Zeile  51 ░░░ Lücke 1: 0 bis 40 Zeilen, in jeder das Scrollen geändert
          ▓▓▓ das Logo: Textzeilen 0 bis 4, 40 Zeilen
          ░░░ Lücke 2: 40 Zeilen minus Lücke 1
Zeile 131 ─── Textzeile 5 und darunter: wo sie immer sind
Zeile 251 ─── Hauptprogramm: die Lücken des nächsten Bilds
Zeile 258 ─── senkrechtes Scrollen zurück auf 3
```

## Der Code

```rust
static LIST: Copper<3> = Copper::new([
    fx::fld(ROW_0, 0),                     // die Lücke über dem Logo
    fx::fld(ROW_0 + LOGO_LINES, GAPS),     // die Lücke darunter
    copper::scroll_y(258, 3),              // das Scrollen wie zuvor, für das nächste Bild
]);

let gap = HEIGHT[time % HEIGHT.len()];
LIST.set(0, fx::fld(ROW_0, gap));
LIST.set(1, fx::fld(ROW_0 + gap as u16 + LOGO_LINES, GAPS - gap));
```

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| das Scrollen in jeder Zeile einer Lücke | dem Assembler des SDK (`c64-fx`, `asm/fld.s`) | jedes Schreiben muss vor dem Vergleich des VIC kommen, in jeder Zeile |
| wie groß die Lücken sind | Rust | einmal pro Bild |

FLD braucht keinen genauen Zyklus: Irgendwo in der Zeile vor dem Vergleich des VIC genügt. Sprites
stören es nicht.

## Probier das

- Nur eine Lücke, ohne die zweite: Der Text darunter springt mit dem Logo.
- `fx::line_crunch`: das Gegenteil, Textzeilen auf je eine Rasterzeile zusammengedrückt, und der Bildschirm rückt nach oben.
- Ein Springen, das jedes Mal niedriger wird, wie bei einem Ball.

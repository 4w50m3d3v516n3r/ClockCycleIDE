# Ein Demo-Teil

Musik aus dem Tracker, zwei Rasterbalken, die gegeneinander schwingen, ein Logo, dessen Farben laufen, und ein
Scroller unten: alles auf einmal, 50-mal in der Sekunde. So kommen die Effekte der anderen
Beispiele zusammen.

![Was es zeigt](picture.png)

## Wie es funktioniert

Drei Dinge teilen sich jedes Bild:

- **Die Musik** läuft im Hintergrund-Interrupt des SDK, 50-mal in der Sekunde, neben der Rasterliste.
- **Die Copper-Liste**: zwei Balken, und das feine Scrollen für die Zeile des Scrollers, an und aus.
- **Das Hauptprogramm**, einmal pro Bild unter dem Scroller: die neuen Zeilen der Balken, der nächste Punkt des Scrollers,
  und die Farben des Logos, eine Spalte weiter.

Die Balken bewegen sich gegeneinander, aber sie kreuzen sich nie: Der Copper braucht 10 Zeilen vor einem Balken. Also
schwingt der Goldbalken in der oberen Hälfte (Zeile 110 bis 146), der Meerbalken in der unteren (205 hinauf bis 169).

## Zeiten

```text
Zeile  67 ─── das Logo, Textzeilen 2 bis 6: Farben aus dem Farb-RAM
Zeile 110 ═══ Goldbalken, + 0 bis 36
Zeile 205 ═══ Meerbalken, − 0 bis 36
Zeile 233 ─── $D016: das feine Scrollen des Scrollers
Zeile 235 ─── Textzeile 23: der Scroller
Zeile 245 ─── $D016: 0
Zeile 251 ─── das Hauptprogramm: nächste Zeilen, nächster Punkt, Farben des Logos (160 Bytes)
          ─── die Musik: einmal pro Bild, in ihrem Interrupt
```

## Der Code

```rust
static LIST: Copper<4> = Copper::new([
    copper::bar(GOLD_TOP, &GOLD),
    copper::bar(SEA_BOTTOM, &SEA),
    copper::scroll_x(ROW_LINE - 2, 7),
    copper::scroll_x(ROW_LINE + 10, 0),
]);

assets::music::TITLE.play();   // das Stück läuft ab jetzt von selbst
LIST.start();
loop {
    vic::wait_line(ROW_LINE + 16);
    let s = SWING[time % 64] as u16;
    LIST.set(0, copper::bar(GOLD_TOP + s, &GOLD));
    LIST.set(1, copper::bar(SEA_BOTTOM - s, &SEA));
    LIST.set(2, copper::scroll_x(ROW_LINE - 2, scroller.advance(2)));
    // ... die Farben des Logos
}
```

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| Balken, feines Scrollen | dem Assembler des SDK | Farben und Scrollen in genauen Zyklen ihrer Zeilen |
| der Musik-Player | Assembler (`c64/cc64-player`, mit dem Song erstellt) | 50-mal in der Sekunde, so kurz wie möglich, in einem Interrupt |
| Bewegen, die Zeichen des Scrollers, die Farben des Logos | Rust | einmal pro Bild, nach Zeile 251 |

## Probier das

- Schreib dein eigenes Stück im Tracker: Öffne `assets/music.song.ron`.
- Ein dritter Balken: Wo ist Platz für ihn?
- Lass das Logo mit `fx::fld` springen, wie im Beispiel `fld`.

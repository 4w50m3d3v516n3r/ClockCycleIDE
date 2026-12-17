# Rasterbalken

Farbbalken über das ganze Bild, Farben, die durch sie laufen, und eine Textzeile, die sich wellt.
Nichts auf dem Bildschirm bewegt sich im Speicher: Eine Liste von Änderungen sagt dem VIC bei bestimmten Zeilen neue Farben
und ein neues Scrollen, in jedem Bild.

![Was es zeigt](picture.png)

## Wie es funktioniert

Der VIC zeichnet das Bild Zeile für Zeile, und er kann den Prozessor bei einer Zeile unterbrechen. Ein **Balken** ist ein
Interrupt, der auf seine Zeile wartet und dann in jeder der folgenden 13 Zeilen eine neue Farbe in Rahmen und Hintergrund
schreibt, genau wenn der VIC die Zeile beginnt. **Farbzyklen**: Jeder Balken zeigt 13
Farben eines längeren Regenbogens, in jedem Bild eine weiter beginnend, so laufen die Farben durch ihn.
**Die Welle** schreibt das waagrechte feine Scrollen (`$D016`, 0 bis 7 Punkte) in jede Zeile von zwei Textzeilen:
Jede Rasterzeile wird um ihre eigene Zahl von Punkten verschoben.

## Zeiten

```text
Zeile  70 ═══ Balken: 13 Zeilen, in jeder eine Farbe        ┐
Zeile 100 ═══ Balken: 13 Zeilen                             │ die Copper-Liste, in Interrupts
Zeile 139 ~~~ Welle: 16 Zeilen, in jeder ein Wert für $D016 │
Zeile 200 ═══ Balken: 13 Zeilen                             ┘
Zeile 215 ─── das Hauptprogramm: die Farben des nächsten Bilds (LIST.set)
Zeile 311     die letzte Zeile; dann Zeile 0 des nächsten Bilds
```

In jeder Zeile eines Balkens hat der Prozessor 63 Zyklen, und er braucht sie: Er wartet auf die Zeile, schreibt
zwei Register, nimmt die nächste Farbe. Jede achte Zeile des Textbereichs ist eine **Bad Line**: Der VIC
nimmt sich 40 der 63 Zyklen, um die nächste Zeichenzeile zu lesen. Eine Routine, die in jeder Zeile schreibt, muss
auch in das passen, was dort übrig ist: Deshalb ist sie Assembler mit gezählten Zyklen.

## Der Code

```rust
// Nach Zeilen sortiert. Zwischen zwei Einträgen 8 Zeilen, 10 vor einem Balken oder einer Welle: Zeit, sich vorzubereiten.
static LIST: Copper<4> = Copper::new([
    copper::bar(70, &STEEL),
    copper::bar(100, &STEEL),
    copper::wave(TEXT_LINE, &WAVE),
    copper::bar(200, &STEEL),
]);

loop {
    vic::wait_line(215);                                  // unter dem letzten Balken
    let colors = |from: usize| -> &'static [Color] { &RAINBOW[from % 16..][..13] };
    LIST.set(0, copper::bar(70, colors(time)));            // 13 Farben von einer anderen Stelle
    LIST.set(1, copper::bar(100, colors(time + 5)));
    LIST.set(2, copper::wave(TEXT_LINE, &WAVE[time / 2 % 16..][..16]));
}
```

## Rust oder Assembler

| Teil | In | Warum |
|---|---|---|
| die Balken und die Welle, Zeile für Zeile | dem Assembler des SDK (`c64lib-copper64`) | ein Schreiben im falschen Zyklus verschiebt die Kante einer Farbe; kompilierter Code kann keine Zyklen versprechen |
| der stabile Anfang jedes Interrupts | dem Assembler des SDK (`c64-irq`) | ein Interrupt beginnt bis zu 7 Zyklen zu spät; er wartet das ab |
| welche Farben, wo, wie sie sich bewegen | Rust, einmal pro Bild | Zeit ist da: von Zeile 215 bis Zeile 70 des nächsten Bilds |

## Probier das

- Ein vierter Balken: Er braucht 23 Zeilen Platz, 13 für sich und 10 davor.
- Lass die Balken auf und ab wandern, wie im Grundlagen-Beispiel `raster`.
- Mach die Welle doppelt so hoch: 7 Punkte sind das meiste, was `$D016` hat.

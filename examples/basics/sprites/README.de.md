# Sprites

Zwei Vögel fliegen über den Bildschirm und schlagen mit den Flügeln, ein Ball fällt und springt, und wo der Ball
einen Vogel trifft, knallt es. Die Formen kommen aus dem Sprite-Editor: Öffne `assets/game.sprites.ron`.

![Was es zeigt](picture.png)

## Warum es funktioniert

Ein **Sprite** ist ein Bild aus 24 × 21 Punkten, das der VIC über den Bildschirm zeichnet, wo immer seine
Positionsregister es sagen. Es zu bewegen kostet den Prozessor nichts als zwei Zahlen: Der Bildschirm darunter bleibt,
wie er ist. Der VIC hat acht davon.

Jedes Sprite hat eine **Form**: 63 Bytes, 3 für jede der 21 Zeilen. Ein Vogel schlägt mit den Flügeln, weil das
Programm zwischen drei Formen wechselt, eine nach der anderen und zurück (*hin und her* im Editor). Wie viele
Bilder jede Form bleibt, sagt *Jedes Einzelbild* im Editor; `animate()` zählt sie für dich.

`touches` vergleicht die Formen Punkt für Punkt, nicht nur die Kästen um sie herum: Der Ball muss einen Vogel wirklich
berühren. Das kann auch der VIC (Sprite-Kollisionsregister), aber nur einmal pro Bild und für alle
Sprites auf einmal; der eigene Test des Programms sagt, welche zwei.

Der Ball bewegt sich in Vierteln eines Punkts. Eine Geschwindigkeit von 5 Vierteln pro Bild ist langsamer als 2 Punkte und schneller
als 1: Mit ganzen Punkten ginge das nicht.

## Speicher

| Adresse | Was |
|---|---|
| `$C000`–`$C3E7` | der Textbildschirm: Das SDK legt ihn hierher, neben die Formen |
| `$D000`–`$D7FF` | die Formen, unter den Chips, wo der VIC sie sieht; 32 passen hinein |
| `$D800`–`$DFFF` | eine Kopie der Zeichen |
| `$D000`–`$D02E` | die Register des VIC: Positionen, Farben, welche Sprites an sind |

Der VIC sieht 16 KB auf einmal. Das SDK wählt für Sprites die letzten 16 KB, damit das Programm den Speicher
darunter behält.

## Das SDK und die IDE

| Was | Tut |
|---|---|
| `BIRD.load()` | die Formen in den Speicher; einmal, auch für zwei Vögel |
| `.figure(Sprite::S0)` | eine Figur auf einem der acht Sprites |
| `show_at`, `move_to`, `move_by`, `x()`, `y()` | ihre Stelle, von der linken oberen Ecke des Bildschirms |
| `animate()` | die nächste Form, so wie der Editor sie abspielt |
| `set_frame`, `touches`, `hide` | eine Form, der Test, aus |

Die IDE schreibt `src/assets.rs` aus den Dateien in `assets/`, jedes Mal, wenn sie erstellt.

## Probier das

- Zeichne im Sprite-Editor ein viertes Bild für den Vogel und sieh es dir im Programm an.
- Lass den Ball von den Vögeln abprallen, statt dass es knallt.
- Mach den Ball im Editor doppelt so breit (*Doppelt so breit*): Passt `touches` noch?

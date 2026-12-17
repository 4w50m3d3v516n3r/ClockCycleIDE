# Zwei SIDs, zweimal pro Bild

Das Stück aus dem Tracker spielt sechs Stimmen: 1 bis 3 auf dem SID des C64, 4 bis 6 auf einem zweiten bei `$D420`. Sein
Player läuft in jedem Bild zweimal. Ein Balken für jeden SID zeigt, wie laut seine Stimme 3 ist. Öffne
`assets/music.song.ron` im Tracker: **Zweiter SID** und **Tempo des Players** stehen in den Einstellungen des Songs.

![Was es zeigt](picture.png)

## Warum es funktioniert

**Ein zweiter SID.** Viele C64 haben heute einen, auf einer Platine wie SIDFX oder ARM2SID oder in einem Ultimate, und VICE hat ihn, wenn die
IDE es für dieses Projekt startet. Er sitzt dort, wo der C64 Platz für ihn hat, bei `$D420`, `$D500` oder `$DE00`, und
er ist ein ganzer SID: drei Stimmen mehr und ein eigener Filter. Der Player schreibt die Stimmen 4 bis 6 dorthin. Ohne
zweiten SID sind `$D420` bis `$D43F` nur ein weiterer Blick auf den ersten: Der zweite Balken wäre der erste.

**Zweimal pro Bild** (Multispeed) ergibt feineres Vibrato, feinere Slides und Tabellen: Alles, was der Player bei einem Aufruf tut,
geschieht doppelt so oft. Die Zeilen zählen Aufrufe, deshalb ist das Tempo dieses Songs 12 statt 6. Soundeffekte
gehen weiterhin einen Schritt pro Bild.

Das `SidTune` des SDK spielt ein Stück vom Timer des CIA 1. Das `init` des Players stellt den Timer auf ein halbes Bild, und
die SID-Datei, die die IDE für so einen Song schreibt, sagt, dass das Stück den Timer selbst stellt. Das SDK behält ihn
und zählt jeden Aufruf auf der Uhr der Musik: `sound::music_time()` läuft doppelt so schnell wie die Bilder.

```rust
    TITLE.play();
    irq::set_rasters(&TICK);
        bar(16, ENV6.read());
            print!("Calls of the player in a frame: {}", sound::music_time().wrapping_sub(calls) / n);
```

## Speicher

| Adresse | Was |
|---|---|
| `$A000`–... | der Player und der Song, unter dem BASIC-ROM; das Programm muss darunter enden |
| `$D400`–`$D41C` | die Register des ersten SID |
| `$D420`–`$D43C` | die des zweiten |
| `$DC04`–`$DC05` | Timer A des CIA 1: ein halbes Bild, 9.827 Zyklen |

## Das SDK und die IDE

| Was | Tut |
|---|---|
| `TITLE.play()` | der Song mit seinem Player; das SDK ruft ihn so oft auf, wie der Timer sagt |
| `sid::ENV3.read()` | wie laut Stimme 3 ist, 0 bis 255 |
| `RO::at(0xD43C)` | dasselbe für den zweiten SID |
| `irq::frames()` | Bilder, während eine Rastertabelle läuft |
| `sound::music_time()` | Aufrufe des Players |
| der Tracker | sechs Spalten mit einem zweiten SID; er spielt beide auf deinem PC |

## Probier das

- Stell im Tracker **Tempo des Players** auf 4-mal pro Bild und das Tempo auf 24.
- Leg den zweiten SID nach `$D500`: VICE folgt, wenn du das Programm neu startest.
- Gib Stimme 6 die Melodie und Stimme 3 das Schlagzeug: Die Balken tauschen die Plätze.

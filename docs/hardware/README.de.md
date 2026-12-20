# Die Hardware des C64

Was ein Programm für den C64 über seine Chips wissen muss: wo sie sind, was ihre Register tun und wie lange
Dinge dauern. Zahlen mit `$` sind hexadezimal. Die Hilfe der IDE, neben dem Handbuch und der Referenz des
SDK; die Beispiele in der Galerie zeigen das meiste davon bei der Arbeit.

## Inhalt

- [Zeit](#zeit)
- [Speicher](#speicher)
- [Der Prozessor](#der-prozessor)
- [Der VIC: Grafik](#der-vic-grafik)
- [Der SID: Klang](#der-sid-klang)
- [Die CIAs: Tastatur, Joysticks, Timer](#die-cias-tastatur-joysticks-timer)
- [Interrupts](#interrupts)
- [Das Diskettenlaufwerk](#das-diskettenlaufwerk)

## Zeit

Alles auf dem C64 geschieht in den Takten des Prozessors, und der VIC zeichnet das Bild Zeile für Zeile im
selben Takt.

| | PAL (Europa) | NTSC (Amerika) |
|---|---|---|
| Takt | 985.248 Hz | 1.022.727 Hz |
| Takte in einer Zeile | 63 | 65 |
| Zeilen in einem Bild | 312 | 263 |
| Takte in einem Bild | 19.656 | 17.095 |
| Bilder pro Sekunde | 50,125 | 59,826 |

Der Textbereich hat 25 Reihen zu 8 Zeilen: die Zeilen 51 bis 250. Mit 24 Reihen (`$D011` Bit 3 aus) sind es
die Zeilen 55 bis 246. Darüber und darunter liegt der Rahmen, und die Zeilen, die der VIC gar nicht zeigt.

**Bad Lines.** In der ersten Zeile jeder Textreihe liest der VIC die 40 Zeichen und Farben der Reihe und hält
den Prozessor für 40 bis 43 der 63 Takte der Zeile an. Code, der in jeder Zeile etwas tun muss, hat dort nur
etwa 20 Takte. Auch **Sprites** kosten: etwa 2 Takte für jedes Sprite in einer Zeile, und einige mehr um sie
herum.

## Speicher

| Adresse | Was |
|---|---|
| `$0000`–`$0001` | der Port des Prozessors: welche ROMs zu sehen sind (unten) |
| `$0002`–`$00FF` | die Zeropage: schneller und kürzer zu erreichen |
| `$0100`–`$01FF` | der Stack des Prozessors |
| `$0200`–`$03FF` | die Variablen von BASIC und KERNAL; die Vektoren `$0314` (IRQ) und `$0318` (NMI) |
| `$0400`–`$07E7` | der Bildschirm: 1000 Zeichen, 40 × 25 |
| `$07F8`–`$07FF` | die Formnummern der 8 Sprites (am Ende des Bildschirms) |
| `$0801` | wo ein BASIC-Programm und die Programme des SDK beginnen |
| `$A000`–`$BFFF` | das ROM von BASIC, RAM darunter |
| `$C000`–`$CFFF` | RAM |
| `$D000`–`$D3FF` | der VIC (seine 47 Register wiederholen sich alle 64 Bytes) |
| `$D400`–`$D7FF` | der SID (seine 29 Register wiederholen sich alle 32 Bytes) |
| `$D800`–`$DBFF` | das Farb-RAM: 1000 Farben zu 4 Bits, eine für jedes Zeichen |
| `$DC00`–`$DCFF` | CIA 1 |
| `$DD00`–`$DDFF` | CIA 2 |
| `$DE00`–`$DFFF` | für Module |
| `$E000`–`$FFFF` | das ROM des KERNAL, RAM darunter |
| `$FFFA`, `$FFFC`, `$FFFE` | die Adressen des NMI, des Starts, des IRQ |

Alle 64 KB sind RAM. ROMs und Chips liegen über Teilen davon, wie `$01` sagt. Schreiben geht immer in das RAM
unter einem ROM; Lesen bekommt das ROM.

| `$01` | `$A000` | `$D000` | `$E000` |
|---|---|---|---|
| `$37` (beim Start) | BASIC | Chips | KERNAL |
| `$36` | RAM | Chips | KERNAL |
| `$35` | RAM | Chips | RAM |
| `$34` | RAM | RAM | RAM |
| `$33` | BASIC | Zeichen-ROM | KERNAL |

## Der Prozessor

Der 6510: ein 6502 mit dem Port bei `$00`/`$01`. Die Register A, X und Y mit 8 Bits, der Stackpointer S, die
Flags P, der Programmzähler mit 16 Bits.

Ein Befehl braucht 2 bis 7 Takte. Einige brauchen einen mehr, wenn ein Index eine Seitengrenze überschreitet
(`lda table,x` mit der Adresse und X in verschiedenen Seiten zu 256 Bytes); ein Sprung braucht einen mehr,
wenn er springt, und noch einen, wenn er in eine andere Seite springt. Der Editor zeigt die Takte jeder Zeile
einer `.s`-Datei an seinem Rand (Ansicht > Taktzyklen) und die Statusleiste die Summe der markierten Zeilen.

| Oft benutzt | Takte |
|---|---|
| `lda #1`, `inx`, `nop`, `clc` | 2 |
| `lda $12`, `sta $12` (Zeropage) | 3 |
| `lda $1234`, `sta $1234` | 4 |
| `lda $1234,x` | 4, 5 über eine Seitengrenze |
| `sta $1234,x` | 5 |
| `lda ($12),y` | 5, 6 über eine Seitengrenze |
| `inc $1234` | 6 |
| `jsr`, `rts` | je 6 |
| `bne` | 2, 3, wenn er springt |

## Der VIC: Grafik

Der VIC sieht 16 KB auf einmal, eine von 4 **Bänken**; die Bits 0 und 1 von `$DD00` wählen sie, umgekehrt:
`%11` ist `$0000`, `%10` `$4000`, `%01` `$8000`, `%00` `$C000`. In den Bänken bei `$0000` und `$8000` sieht er
bei `$1000`–`$1FFF` das Zeichen-ROM statt des RAM. `$D018` sagt, wo in der Bank: die Bits 4 bis 7 den
Bildschirm (in Schritten von 1 KB), die Bits 1 bis 3 die Zeichen (in Schritten von 2 KB); für eine Bitmap Bit
3, die ersten oder die zweiten 8 KB.

| Register | Was |
|---|---|
| `$D000`–`$D00F` | X und Y der Sprites 0 bis 7 |
| `$D010` | Bit 8 des X jedes Sprites |
| `$D011` | Bit 7: Bit 8 der Rasterzeile; 6: erweiterte Farben; 5: Bitmap; 4: Bildschirm an; 3: 25 Reihen; 0–2: vertikales Feinscrollen |
| `$D012` | die Rasterzeile (lesen); die Zeile des Raster-Interrupts (schreiben) |
| `$D015` | Sprites an |
| `$D016` | Bit 4: Multicolor; 3: 40 Spalten; 0–2: horizontales Feinscrollen |
| `$D017`, `$D01D` | Sprites doppelt so hoch, doppelt so breit |
| `$D018` | wo Bildschirm und Zeichen sind |
| `$D019` | welcher Interrupt kam: eine 1 in ein Bit schreiben sagt, dass er erledigt ist |
| `$D01A` | welche Interrupts kommen dürfen: Bit 0 Raster, 1 Sprite–Hintergrund, 2 Sprite–Sprite |
| `$D01B` | Sprites hinter dem Vordergrund |
| `$D01C` | Multicolor-Sprites |
| `$D01E`, `$D01F` | Sprites, die ein anderes Sprite berührt haben, den Vordergrund |
| `$D020` | die Farbe des Rahmens |
| `$D021`–`$D024` | die Hintergrundfarben 0 bis 3 |
| `$D025`, `$D026` | die zwei gemeinsamen Farben der Sprites |
| `$D027`–`$D02E` | die Farbe jedes Sprites |

**Modi.**

| Modus | `$D011` Bit 5 | `$D016` Bit 4 | Jeder Block von 8 × 8 Punkten |
|---|---|---|---|
| Text | 0 | 0 | eine Farbe aus dem Farb-RAM und der Hintergrund |
| Multicolor-Text | 0 | 1 | 4 × 8 breite Punkte: drei gemeinsame Farben und eine eigene (Werte 8 bis 15 im Farb-RAM) |
| Hires-Bitmap | 1 | 0 | zwei Farben aus dem Bildschirm |
| Multicolor-Bitmap | 1 | 1 | 4 × 8 breite Punkte: zwei Farben aus dem Bildschirm, eine aus dem Farb-RAM, der Hintergrund |

**Sprites** sind 24 × 21 Punkte, 63 Bytes. Ihre Formnummer am Ende des Bildschirms (`$07F8` für den
Bildschirm bei `$0400`) mal 64 ist, wo ihre Form in der Bank liegt. Die Position eines Sprites zählt vom
linken Rand des Bilds, nicht des Texts: X 24 und Y 50 ist der erste Punkt des Textbereichs.

**Farben.**

| | | | |
|---|---|---|---|
| 0 Schwarz | 4 Lila | 8 Orange | 12 Grau |
| 1 Weiß | 5 Grün | 9 Braun | 13 Hellgrün |
| 2 Rot | 6 Blau | 10 Hellrot | 14 Hellblau |
| 3 Türkis | 7 Gelb | 11 Dunkelgrau | 15 Hellgrau |

**Tricks** mit dem VIC (die Effekte in der Galerie):

- **Der Rahmen** beginnt, wo der VIC in Zeile 251 (25 Reihen) oder 247 (24 Reihen) vergleicht. Schalte
  zwischen den beiden auf 24 Reihen, und er beginnt nie: Sprites sind über und unter dem Text zu sehen.
- **Eine neue Textreihe** beginnt in einer Zeile, deren unterste 3 Bits die des vertikalen Feinscrollens
  sind. Ändere es rechtzeitig, und es gibt keine neue Reihe (FLD), oder eine neue in jeder Zeile (FLI).
- **Rasterbalken**: eine andere Farbe in `$D020`/`$D021` im selben Takt jeder Zeile.

## Der SID: Klang

Drei Stimmen, jede mit einer Wellenform, einer Lautstärkekurve (ADSR) und einer Frequenz; ein Filter. Alle
Register außer den letzten vier lassen sich nur schreiben.

| Register | Stimme 1 | Stimme 2 | Stimme 3 | Was |
|---|---|---|---|---|
| Frequenz | `$D400`/`01` | `$D407`/`08` | `$D40E`/`0F` | unteres, oberes Byte |
| Pulsbreite | `$D402`/`03` | `$D409`/`0A` | `$D410`/`11` | 12 Bits |
| Steuerung | `$D404` | `$D40B` | `$D412` | Bit 0 Gate, 1 Sync, 2 Ring, 3 Test; 4 Dreieck, 5 Sägezahn, 6 Puls, 7 Rauschen |
| Attack, Decay | `$D405` | `$D40C` | `$D413` | je 4 Bits |
| Sustain, Release | `$D406` | `$D40D` | `$D414` | je 4 Bits |

| Register | Was |
|---|---|
| `$D415`, `$D416` | die Frequenz des Filters: 11 Bits, die untersten 3 in `$D415` |
| `$D417` | Bits 4 bis 7 Resonanz; Bits 0 bis 2, welche Stimmen durch den Filter gehen |
| `$D418` | Bits 0 bis 3 die Lautstärke; 4 Tiefpass, 5 Bandpass, 6 Hochpass; 7 Stimme 3 stumm |
| `$D41B`, `$D41C` | Welle und Lautstärke von Stimme 3, zum Lesen |

Eine Note klingt, solange ihr Gate-Bit an ist: zuerst Attack und Decay, dann die Höhe des Sustains, bis das
Gate ausgeht, dann das Release. Das Frequenzregister ist die Frequenz der Note in Hz × 17,03 auf einem C64 mit
PAL (16.777.216 ÷ 985.248). Die beiden SID-Chips, 6581 und 8580, klingen verschieden, vor allem der Filter.

## Die CIAs: Tastatur, Joysticks, Timer

| | CIA 1 | CIA 2 |
|---|---|---|
| Port A | `$DC00`: Spalten der Tastatur hinaus, Joystick in Port 2 | `$DD00`: Bank des VIC (Bits 0, 1), serieller Bus zum Laufwerk |
| Port B | `$DC01`: Reihen der Tastatur herein, Joystick in Port 1 | `$DD01`: Userport |
| Timer A, B | `$DC04`–`$DC07` | `$DD04`–`$DD07` |
| Interrupt | `$DC0D`, zum IRQ | `$DD0D`, zum NMI |

**Joysticks:** Bit 0 oben, 1 unten, 2 links, 3 rechts, 4 Feuer; ein Bit ist 0, solange es gedrückt ist.

Der KERNAL lässt Timer A von CIA 1 60-mal in der Sekunde unterbrechen, um die Tastatur in seinen Puffer bei
`$0277` zu lesen, mit der Zahl der Tasten in `$C6`.

## Interrupts

- **IRQ** vom VIC (Rasterzeile, Sprites) und von CIA 1. Der Prozessor beendet seinen Befehl, was bis zu 7
  Takte mehr braucht, und braucht 7 für den Interrupt selbst. Also beginnt ein IRQ 0 bis 7 Takte zu spät,
  jedes Mal anders viele: Code, der auf den Takt genau sein muss, wartet das zuerst ab (ein *stabiler
  Raster*). Das SDK tut das in `c64-irq`.
- **NMI** von CIA 2 und der Taste RESTORE. `SEI` hält ihn nicht ab.
- `SEI` hält IRQs ab, `CLI` lässt sie herein. Ein Handler des VIC schreibt `$D019`, bevor er endet, sonst
  kommt er sofort wieder.

## Das Diskettenlaufwerk

Die 1541 ist ein eigener Computer, mit einem eigenen 6502, am Ende eines langsamen seriellen Kabels: mit dem
KERNAL etwa 400 Bytes in der Sekunde; Schnelllader schaffen das Zehnfache und mehr. Eine Diskette hat 35
Spuren mit 664 freien Blöcken zu 256 Bytes (254 davon Daten). Eine `.d64`-Datei ist eine solche Diskette,
174.848 Bytes.

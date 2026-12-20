# Ein Bitmap-Bild

Ein Sonnenuntergang in **Multicolor**: 160 × 200 Punkte, jeder doppelt so breit wie hoch, vier Farben in
jedem Feld von 4 × 8 Punkten. Er wurde im Bildeditor aus einem Foto gemacht; öffne
`assets/title.picture.ron`, um ihn dort zu sehen, darauf zu malen und ihn wieder zu starten.

![Was es zeigt](picture.png)

**Was du hier lernst:** was der Bitmap-Modus ist, warum ein Multicolor-Bild vier Farben in jedem Feld hat
und woher sie kommen, in welcher Ordnung die Punkte im Speicher liegen, was eine Datei von Koala Painter
ist und wohin das SDK ein Bild legt, damit der VIC es sieht.

## Punkte statt Zeichen

Auf dem Textbildschirm zeichnet der VIC Zeichen: Ein Byte für jeden der 1000 Plätze sagt, welches von 256
Bildern aus 8 × 8 Punkten dort hinkommt. Im **Bitmap-Modus** zeichnet er stattdessen 8000 Bytes Punkte,
ein oder zwei Bits für jeden Punkt, also kann jeder Punkt des Bildschirms anders sein.

Der C64 hat zwei Bitmap-Modi, beide 8000 Bytes:

| Modus | Punkte | Farben in jedem Feld |
|---|---|---|
| Hires | 320 × 200, je ein Bit | 2 von 16 in jedem Feld von 8 × 8 |
| Multicolor | 160 × 200, je zwei Bits, doppelt so breit | der Hintergrund und 3 von 16 in jedem Feld von 4 × 8 |

Dieses Bild ist Multicolor: breitere Punkte, aber mehr Farben.

## Vier Farben in einem Feld

Im Multicolor-Modus ergeben zwei Bits einen Punkt, und die zwei Bits sagen, **wo** seine Farbe steht, nicht
welche Farbe es ist:

![Ein Teil des Bildes, ein Feld daraus groß mit den Bits jedes Punkts, und woher jedes Bitpaar seine Farbe nimmt](pictures/de/block.svg)

| Bits | Farbe aus |
|---|---|
| `00` | dem Hintergrund, `$D021`: überall derselbe |
| `01` | der oberen Hälfte des Bytes für das Feld im Bildschirmspeicher |
| `10` | der unteren Hälfte desselben Bytes |
| `11` | dem Platz des Felds im Farb-RAM, ab `$D800` |

Das ergibt vier Farben je Feld von 4 × 8 Punkten, aus 16, und ein Bild von 10.003 Bytes. Das nächste Feld
kann drei andere Farben haben: Nur der Hintergrund ist überall derselbe.

Die Regeln für jedes Feld sind der Grund, warum der Umwandler des Editors rastert: Wo ein Foto mehr als vier
Farben in einem Feld hat, mischt er die vier, die er darf. Der Bildeditor markiert jedes Feld mit zu vielen
Farben (**Farbkonflikte anzeigen**, C) und sagt, wie viele es sind; **Farben korrigieren** (Strg+Umschalt+F)
gibt ihren Punkten die nächsten Farben, die passen. Der Build hält bei so einem Feld an, mit seiner Zeile.

## Die Ordnung der Punkte

Die 8000 Bytes liegen nicht Reihe für Reihe über den Bildschirm, sondern Feld für Feld, so wie die Zeichen
des Textbildschirms: die 8 Bytes des Felds links oben, von oben nach unten, dann die 8 Bytes des Felds
rechts daneben.

![Die ersten Bytes des Bildes, nummeriert, und die Adresse einer Reihe Punkte](pictures/de/order.svg)

Das Byte der Reihe `r` (0 bis 7) des Felds in Feldreihe `fy` und Feld `fx` steht bei
`$E000 + fy × 320 + fx × 8 + r`. Das brauchst du nur, um aus dem Programm in ein Bild zu zeichnen; der
Bildeditor und das SDK erledigen es für dich.

## Aus dem Programm auf den Bildschirm

![Die Teile der Koala-Datei, und wohin show() jeden davon kopiert](pictures/de/places.svg)

`PICTURE` steht im Programm als Datei von **Koala Painter**, dem verbreitetsten Bildformat des C64:

| Bytes | Was |
|---|---|
| 2 | die Adresse, von der die Datei gespeichert wurde (`$6000`); das SDK überspringt sie |
| 8000 | die Punkte |
| 1000 | der Bildschirmspeicher: die Farben für `01` und `10` |
| 1000 | das Farb-RAM: die Farbe für `11` |
| 1 | der Hintergrund |

`show()` kopiert die Teile dorthin, wo der VIC sie sucht, und schaltet ihn in den Bitmap-Modus. Was vorher
auf dem Bildschirm war, bleibt dort, während es kopiert, eine Fünftelsekunde lang.

## Das Programm, Stück für Stück

```rust
mod assets;
```

`src/assets.rs`, das die IDE bei jedem Build aus `assets/` schreibt. Für ein Bild macht sie ein Modul, das
wie die Datei heißt, `title`, und darin das Bild als `PICTURE`. Ändere sie nicht von Hand: Der nächste
Build schreibt sie neu.

```rust
assets::title::PICTURE.show();
loop {}
```

- `PICTURE.show()`: der Rahmen in der Farbe des Bildes (schwarz), Punkte, Farben und Hintergrund dorthin, wo
  der VIC sie sieht, und der VIC im Multicolor-Bitmap-Modus.
- `loop {}`: Das Programm hat nichts mehr zu tun, und ein C64-Programm endet nie. Der VIC zeichnet das Bild
  von selbst, 50-mal in der Sekunde.

## Die Funktionen des SDK und der IDE in diesem Beispiel

| Name | Was es hier tut |
|---|---|
| `PICTURE.show()` | legt das Bild dorthin, wo das SDK Bilder hinlegt (`gfx::PLACE`), und zeigt es |
| `PICTURE.show_at(place)` | dasselbe an einem anderen Platz im Speicher, für ein Programm, das `$C000` oder `$E000` selbst braucht |
| `gfx::show_text()` | zurück zum Textbildschirm (hier nicht benutzt) |

`show` und `show_at` stehen in `src/assets.rs`; sie nutzen `gfx::Picture` des SDK. Im Editor zeigt die Maus
auf einem Namen seine Beschreibung, F12 springt dorthin.

## Speicher

| Adresse | Was |
|---|---|
| `$E000`–`$FF3F` | die Punkte, 8000 Bytes, unter dem KERNAL |
| `$C000`–`$C3E7` | der Bildschirmspeicher: zwei Farben für jedes Feld |
| `$D800`–`$DBE7` | das Farb-RAM: die dritte Farbe jedes Felds |
| `$D021` | der Hintergrund, die vierte |
| `$D011` Bit 5, `$D016` Bit 4 | Bitmap-Modus, Multicolor-Modus |

Das Bild liegt auch im Programm; `show()` kopiert es dorthin, wo der VIC es sieht.

## Probier das

- **Mal etwas in den Himmel** im Bildeditor und baue dann neu.
- **Zu viele Farben**: Mal einen Punkt in einer fünften Farbe in ein Feld. Was zeigt der Editor, und was
  sagt der Build?
- **Hires**: Stell das Bild auf Hires um: 320 × 200 Punkte, aber zwei Farben je Feld von 8 × 8.
- **Ein anderer Hintergrund**: Ändere *Hintergrund* im Bildeditor. Welche Teile des Bildes ändern sich, und
  warum nur die?
- **Koala**: Exportiere das Bild als Koala-Datei und öffne es in einem anderen Malprogramm für den C64.

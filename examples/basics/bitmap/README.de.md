# Ein Bitmap-Bild

Ein Sonnenuntergang in **Multicolor**: 160 × 200 Punkte, jeder doppelt so breit wie hoch, vier Farben in jedem Feld von
4 × 8 Punkten. Er wurde im Bildeditor aus einem Foto gemacht; öffne `assets/title.picture.ron`, um ihn
dort zu sehen, darauf zu malen und ihn wieder zu starten.

![Was es zeigt](picture.png)

## Warum es funktioniert

Im **Bitmap-Modus** zeichnet der VIC keine Zeichen, sondern 8000 Bytes aus Punkten. Im Multicolor-Modus ergeben zwei Bits
einen Punkt, so kann er eine von vier Farben haben:

| Bits | Farbe aus |
|---|---|
| `00` | dem Hintergrund, überall gleich |
| `01`, `10` | dem Bildschirmspeicher: zwei Farben für jedes Feld |
| `11` | dem Farb-RAM: eine weitere für jedes Feld |

Das ergibt vier Farben pro Feld von 4 × 8 Punkten, aus 16, und ein Bild von 10.003 Bytes: das Format
von *Koala Painter*, das der Bildeditor auch importieren und exportieren kann.

Die Regeln für jedes Feld sind der Grund, warum der Konverter des Editors rastert: Wo ein Foto mehr als vier
Farben in einem Feld hat, mischt er die vier, die er verwenden darf.

## Speicher

| Adresse | Was |
|---|---|
| `$E000`–`$FF3F` | die Punkte, 8000 Bytes, unter dem KERNAL |
| `$C000`–`$C3E7` | zwei Farben für jedes Feld |
| `$D800`–`$DBE7` | die dritte Farbe jedes Felds |
| `$D021` | der Hintergrund, die vierte |

Das Bild liegt auch im Programm; `show()` kopiert es dorthin, wo der VIC es sieht.

## Das SDK und die IDE

| Was | Tut |
|---|---|
| `assets::title::PICTURE.show()` | kopiert das Bild, schaltet den VIC in den Bitmap-Modus |
| der Bildeditor | Malen nach den Regeln der Felder, Fotos, Koala-Export |

## Probier das

- Mal im Bildeditor etwas in den Himmel und erstelle dann noch einmal.
- Stell das Bild auf **Hires** um: 320 × 200 Punkte, aber zwei Farben pro Feld von 8 × 8.
- Exportier es als Koala-Datei und öffne es in einem anderen Malprogramm für den C64.

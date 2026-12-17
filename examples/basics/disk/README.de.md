# Disketten-Ein- und -Ausgabe

Drei Level sind Dateien auf der Diskette; das Programm lädt sie nacheinander und zeichnet sie. Der Highscore
ist auch eine Datei auf der Diskette: Er wird am Anfang gelesen, und ein neuer wird gespeichert und wieder gelesen.

![Was es zeigt](picture.png)

## Warum es funktioniert

Ein C64 lädt nicht aus seinem eigenen Speicher, sondern von der **1541**, einem Diskettenlaufwerk mit eigenem Prozessor,
über ein langsames serielles Kabel. Das KERNAL im ROM weiß, wie man mit ihm spricht: eine Datei nach ihrem Namen öffnen, Bytes lesen,
sie schließen. `file::load` tut alle drei.

Das Erstellen macht ein Diskettenabbild, `build/disk.d64`, mit dem Programm und den Dateien aus `levels/`.
`example.toml` nennt sie, und die IDE schreibt sie in `Cargo.toml`:

```toml
[package.metadata.c64]
disk-name = "levels"

[[package.metadata.c64.files]]
path = "levels/level1.txt"
name = "level1"
type = "data"
```

Starten startet die Diskette, nicht nur das Programm, damit die Dateien da sind. Das Licht des Laufwerks leuchtet, während es
lädt: Das dauert ein paar Sekunden, wie auf einem echten C64.

Speichern ist `file::replace`: Eine Diskette kann keine zwei Dateien mit demselben Namen haben, also geht der alte Highscore
zuerst. Der zweite Start des Programms findet ihn.

## Speicher

| Adresse | Was |
|---|---|
| im Programm | 200 Bytes für ein Level, 2 für den Highscore: Dorthin werden die Dateien geladen |
| `$0400`–`$07E7` | der Textbildschirm, auf den die Level gezeichnet werden |
| auf der Diskette | 35 Spuren mit 17 bis 21 Blöcken zu 256 Bytes: 664 Blöcke frei auf einer leeren Diskette |

## Das SDK und die IDE

| Was | Tut |
|---|---|
| `file::load(name, &mut bytes)` | liest eine Datei; wie viele Bytes |
| `file::replace(name, &bytes)` | schreibt eine Datei, anstelle der alten |
| `file::Error` | was schiefging, als Text: keine Diskette, keine solche Datei, die Diskette ist voll |
| `[package.metadata.c64]` in `Cargo.toml` | der Name und die Dateien der Diskette |

## Probier das

- Zeichne ein viertes Level in `levels/`, füg es zu `Cargo.toml` und zu `LEVELS` hinzu.
- Speichere die Zeit, die es gedauert hat, statt der Punkte.
- Behalte die drei besten Ergebnisse in einer Datei von 6 Bytes.

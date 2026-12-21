# ClockCycleIDE

[English](README.md) · **Deutsch**

Eine IDE, um Programme für den Commodore 64 in Rust zu schreiben, gemacht wie Visual Studio: echte Menüs und Symbolleisten, ein
Debugger, der den C64 kennt, und Editoren für Sprites, Karten, Bilder und Musik. Deine Programme laufen in VICE, und die IDE zeigt,
was währenddessen im C64 geschieht.

![Der Debugger: ein Programm, angehalten vor Zeile 14, die zuletzt ausgeführten Befehle mit ihren Zyklen und der Bildschirm des C64](docs/manual/pictures/de/graphics.png)

## Was sie kann

**Schreiben, erstellen, starten.** rust-analyzer ergänzt Namen, erklärt, was unter der Maus ist, und zeigt Fehler schon beim
Tippen; F12 springt dorthin, wo ein Name herkommt, auch ins SDK. F5 erstellt das Programm und startet es in VICE. Das Fenster Größe
zeigt, was den Platz einnimmt, und die Speicherbelegung, wo alles liegt und was sich überschneidet. In einer `.s`-Datei zählt der Rand
die Zyklen jedes Befehls.

![Erstellt und gestartet in VICE: was den Platz des Programms einnimmt](docs/manual/pictures/de/run.png)

**Der Debugger.** Haltepunkte an einer Zeile, beim Zugriff auf Speicher oder an einer Zeile des Bildes, jeder mit Bedingung und
Trefferanzahl. Schritte nach Zeilen oder nach Befehlen. Lokal, Überwachen, Register, Speicher, Aufrufliste, Disassembly, die letzten
200 Befehle, VIC-II, SID und beide CIAs Register für Register, und das Bild mit seinen Sprites und Zeichen, wie der C64 sie im
Speicher hat.

**Sprites und Karten.** Zeichne Sprites in Hires oder Multicolor, lass sie sich bewegen und probiere sie auf einer Bühne aus.
Zeichne Zeichen, setze sie zu Kacheln und Karten zusammen und platziere Objekte mit eigenen Feldern. Die IDE schreibt den Rust-Code,
der sie zeigt.

![Der Sprite-Editor](docs/manual/pictures/de/sprites.png)

![Der Karten-Editor mit einem Objekt](docs/manual/pictures/de/maps.png)

**Bilder.** Multicolor, Hires, PETSCII, FLI, AFLI und IFLI und die Zeichenmodi, mit den Regeln des C64 für die Farben in jedem Feld.
Linien, Kurven, Verläufe, Ebenen und Fotos, umgewandelt mit Dithering. Dateien von Koala Painter, Art Studio, Doodle!, Amica Paint,
FLI Graph und AFLI-editor kommen herein und gehen hinaus, und ein Bild kann ein eigenes C64-Programm werden.

![Ein FLI-Bild im Bildeditor, darunter die Speicherbelegung](docs/manual/pictures/de/fli.png)

**Musik.** Ein Tracker mit drei Stimmen, oder sechs auf zwei SIDs, Instrumente mit Wellen-, Puls- und Filtertabellen, und
Soundeffekte. Was du hörst, ist der eigene Player des C64 auf einem emulierten 6502 mit reSID: Dieselben Bytes spielen in deinem
Programm. Songs von GoatTracker 2, SID Factory II und CheeseCutter 2 kommen herein; ein Song geht auch als `.sid`-Datei hinaus.

![Der Tracker, mit einem Klavier unter den Patterns](docs/manual/pictures/de/tracker.png)

**Beispiele.** 35 Projekte, jedes mit einer README, die es mit Zeichnungen erklärt: die Grundlagen, Demo-Effekte von Rasterbalken bis
FLI, VSP und einem Vektorwürfel, und Menüs, Formulare und eine Datenbank auf zwei Laufwerken. **Datei > Neues Projekt** macht dir
eine eigene Kopie.

![Die Galerie der Beispiele](docs/manual/pictures/de/gallery.png)

**Lektionen.** Fünf Kurse über den C64 und das SDK. Jede Übung wird geprüft, indem sie erstellt wird und in einem C64 läuft, den
du nicht siehst.

![Eine Lektion, deren Übung noch nicht fertig ist](docs/manual/pictures/de/lessons.png)

**Claude.** Die IDE bringt einen MCP-Server mit: Claude kann deine Projekte erstellen und starten, sich Bildschirm und Speicher
ansehen und Lektionen prüfen.

**Englisch und Deutsch.** Das Fenster, die Meldungen, das Handbuch, die Hardware-Referenz, die Beispiele und die Lektionen.

Das [Handbuch](docs/manual/README.de.md) beschreibt alles.

## Installieren

1. Lade `ClockCycleIDE_<version>_x64-setup.exe` aus den Releases herunter und starte es. Es installiert die IDE nur für dich, ohne
   Administratorrechte. Das C64-SDK kommt mit, mit seiner Anleitung und Referenz (**Hilfe > SDK-Anleitung**), ebenso das
   Handbuch, die Kurse und der MCP-Server für Claude.
2. Die IDE öffnet sich mit ihrer Seite Einrichtung. Je ein Klick holt, was sie nicht mitbringen kann:
   - **den Compiler** für den C64, etwa 750 MB, einmal;
   - **die C++-Buildtools von Microsoft**, die Rust unter Windows braucht: Windows fragt einmal nach Administratorrechten;
   - **VICE 3.10**, den Emulator, der deine Programme ausführt, von der Seite seiner Macher.
3. **Datei > Neues Projekt**, dann F5.

Windows 10 oder 11. Kein WSL, und nichts von Hand einzurichten. Ein eigenes VICE oder SDK lässt sich stattdessen auf der Seite
Einrichtung auswählen.

## Selbst erstellen

Du brauchst Windows 11, [Rust](https://rustup.rs), Node.js 22 und das C64-SDK in einem Ordner `c64power` neben diesem. Kein WSL:
Die Einrichtung der IDE installiert den Compiler des SDK für Windows.

```powershell
scripts\build-toolhost.ps1     # der Tool-Host, gegen das SDK
cd app
npm ci
npx tauri dev                  # oder: npx tauri build
```

`scripts\check.ps1` führt die Tests aus, `scripts\release.ps1` macht den Installer mit dem SDK darin.

## Lizenz

Die IDE steht unter der GPL, Version 3 oder neuer ([LICENSE](LICENSE)). Was Teil deiner C64-Programme wird, steht unter MIT oder
Apache-2.0, damit deine Programme dir gehören.

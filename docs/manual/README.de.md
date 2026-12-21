# Handbuch von ClockCycleIDE

ClockCycleIDE ist dafür da, Programme für den Commodore 64 in Rust zu schreiben, mit dem C64-SDK. Dieses Handbuch beschreibt, was
es heute gibt: Projekte, den Editor, das Erstellen, das Starten in VICE, den Debugger, die Editoren für Sprites, Karten, Bilder und
Musik, die Beispiele, die Lektionen und was Claude mit der IDE tun kann.

## Installieren

`ClockCycleIDE_<version>_x64-setup.exe` installiert die IDE nur für dich, ohne Administratorrechte, in
`%LOCALAPPDATA%\ClockCycleIDE`, mit einem Eintrag im Startmenü. Mit ihr kommen das C64-SDK mit seiner Anleitung und Referenz, das
Handbuch, die Referenz zur Hardware des C64, die Kurse und `cc-mcp.exe`, der Server für [Claude](#claude). Windows 11 hat das
WebView2, das das Fenster braucht; unter Windows 10 lädt der Installer es herunter, wenn es fehlt. **Einstellungen > Apps** entfernt
die IDE wieder; deine Projekte und Einstellungen bleiben.

Was der Installer nicht mitbringen kann, holt die [Einrichtung](#einrichtung) mit je einem Klick: den Compiler, die C++-Buildtools
von Microsoft und VICE. Die IDE braucht kein WSL und kein Linux.

## Einrichtung

Beim ersten Start zeigt die IDE, was sie braucht und was fehlt. Du findest diese Seite wieder unter **Extras > Einrichtung**.

| | Wofür | Wenn es fehlt |
|---|---|---|
| **Compiler** | Macht aus Rust ein Programm für den C64: der Compiler des SDK (rust-mos-sync, mit llvm-mos) und rust-analyzer für den Editor. | Klick auf **Herunterladen und installieren**. Er lädt etwa 750 MB herunter, prüft jede Datei und braucht etwa 3,5 GB auf der Festplatte, in `%LOCALAPPDATA%\viceboot` (wohin ihn auch das eigene `cargo c64` des SDK legt) und `%LOCALAPPDATA%\clockcycle`. Du kannst abbrechen und später weitermachen. |
| **C++-Buildtools** | Jedes Programm des SDK hat ein Build-Skript, ein kleines Programm für den PC, das beim Erstellen läuft. Unter Windows linkt Rust es mit dem Linker von Microsoft und dem Windows SDK. | Klick auf **Installieren**. winget installiert Microsofts *Buildtools für Visual Studio 2022* nur mit diesen beiden Teilen, etwa 3 GB. Windows fragt nach Administratorrechten, dann zeigt der Installer von Visual Studio, wie weit er ist. Es gelten Microsofts Lizenzbedingungen (visualstudio.microsoft.com/license-terms). Ist Visual Studio schon ohne C++ da, füge stattdessen im Visual Studio Installer *Desktopentwicklung mit C++* hinzu. |
| **C64-SDK** | Die Bibliothek für Bildschirm, Sprites, Klang und Diskette. | Es kommt mit der IDE, in `sdk\c64-rs` neben ihr: Die Einrichtung zeigt, aus welchem Release es stammt. **Auswählen…** nimmt stattdessen den Ordner eines anderen SDK, etwa eines Klons von github.com/4w50m3d3v516n3r/VICEBOOT (sein Ordner `c64-rs`), und **Das der IDE verwenden** geht zurück. Die IDE liest es nur. |
| **VICE** | Der Emulator, der deine Programme ausführt. | Klick auf **VICE 3.10 herunterladen**: Es kommt von vice-emu.sourceforge.io (etwa 50 MB), seine SHA-256 wird geprüft, und es wird nach `%LOCALAPPDATA%\clockcycle\vice` entpackt. Oder klick auf **Auswählen…** und nimm den Ordner eines VICE 3.10 oder neuer, das du hast. Ein älteres VICE kann daneben bleiben. |

Darunter:

- **Sprache**: English oder Deutsch für Menüs, Dialoge, Meldungen, Lektionen und dieses Handbuch, oder **Wie Windows**. Die IDE
  startet beim nächsten Mal darin.

  ![Die IDE auf Deutsch, mit einer Lektion](pictures/de/german.png)

- **Kurse**: woher die Lektionen kommen (siehe [Lektionen](#lektionen)).

Ein neues Projekt nimmt das hier gewählte SDK: Seine `Cargo.toml` nennt dessen Ordner (`c64 = { path = "…/c64-rs/c64" }`).
Wählst du später ein anderes SDK, ändern sich Projekte nicht, die es schon gibt. Öffnest du eines, dessen SDK ein anderer Ordner
ist, fragt die IDE, ob sie das der Einrichtung verwenden soll; nur dieser Pfad in `Cargo.toml` ändert sich. **Projekt > SDK der
Einrichtung verwenden** tut dasselbe auch später. Ein Ordner hinter einer Verknüpfung (`F:\src` für `E:\src`) zählt als derselbe.
Meldungen des Programms nennen die Dateien des SDK mit dem Pfad aus `Cargo.toml`.

VICE bekommt seine eigenen Einstellungen von der IDE. Sie beginnen als Kopie deiner; dein eigenes VICE bleibt, wie es ist. Sie liegen
in `%APPDATA%\com.clockcycle.ide\vice.ini`: Lösch die Datei, und der nächste Start kopiert deine wieder. Welche ROMs du auch gewählt
hast, etwa JiffyDOS: VICE legt dein Programm direkt in den Speicher und startet es, ohne das Diskettenlaufwerk.

## Dein erstes Programm

1. Klick auf **Neues Projekt** oder wähle **Datei > Neues Projekt**.
2. Wähle **hello**, gib ihm einen Namen und einen Ordner und klick auf **Projekt anlegen**.
3. Klick in der Symbolleiste auf **Starten ohne Debugging** oder drück Strg+F5. Mit F5 startet es im [Debugger](#der-debugger).

![Die IDE, nachdem das Programm gestartet wurde, mit der Größe darunter](pictures/de/run.png)

Die IDE speichert deine Dateien, erstellt das Programm und startet es in VICE. Das erste Erstellen dauert einige Sekunden länger,
weil auch das SDK erstellt wird. Starte es noch einmal, und es läuft im selben Fenster von VICE. Das fertige Programm liegt im Ordner
`build` des Projekts, als `.prg`-Datei, die auch auf einem echten C64 läuft.

**Abbrechen** in der Symbolleiste oder Strg+Pause beendet ein Erstellen, das zu lange dauert.

**Erstellen > Neu erstellen** (Strg+Alt+F7) übersetzt das Programm von Neuem. **Erstellen > Bereinigen** nimmt weg, was ein Erstellen
gemacht hat: den Ordner `build` und den übersetzten Code des Projekts. Das SDK bleibt übersetzt, also dauert das nächste Erstellen
Sekunden, nicht Minuten.

## Der Projekt-Explorer

Links stehen die Dateien des Projekts. Der Ordner `build` ist grau: Ein Erstellen hat ihn gemacht, mit dem Programm als `.prg`-Datei
(und einer `.d64`, wenn `project.toml` eine Diskette will). Ein Doppelklick oder die Eingabetaste startet eine solche Datei in VICE, wie
sie ist, ohne sie vorher zu erstellen.

Ein Klick mit der rechten Taste auf eine Datei oder einen Ordner öffnet dieses Menü:

| Eintrag | Was er tut |
|---|---|
| **In VICE starten** | Nur bei `.prg`, `.d64`, `.t64` und `.crt`: startet die Datei |
| **Neue Datei hinzufügen…**, **Neuen Ordner hinzufügen…** | In diesem Ordner |
| **Ordner in Datei-Explorer öffnen** | Der Datei-Explorer von Windows öffnet sich mit dieser Datei gewählt, oder in diesem Ordner |
| **Vollständigen Pfad kopieren** | Der Ort der Datei auf der Platte, für andere Programme |
| **Umbenennen…**, **Löschen** | Wie F2 und Entf |

![Das Menü des Projekt-Explorers auf dem Programm, das ein Erstellen gemacht hat](pictures/de/explorer.png)

Ein Klick mit der rechten Taste auf eine Registerkarte über dem Editor: **Schließen** (Strg+F4), **Alle außer diesem schließen**,
**Alle schließen**, **Vollständigen Pfad kopieren** und **Enthaltenden Ordner öffnen**.

## Beispiele

**Datei > Neues Projekt** bietet auch 35 Beispiele: ganze Projekte, die so, wie sie sind, erstellt werden und laufen. Zu jedem gehört
eine `README.md`, die sich mit ihm als Seite öffnet, in der Sprache der IDE: was du daraus lernst, wie es funktioniert, mit Zeichnungen
des Bildschirms, der Zeilen und des Speichers, das Programm Stück für Stück, welche Funktionen des SDK es nutzt und was du als Nächstes
probieren kannst. Die Zeichnungen der Demo-Effekte bewegen sich wie der C64; mit ausgeschalteten Animationen von Windows stehen sie still. **Erstellen und in VICE starten** unter der Liste tut das sofort, wie Strg+F5.

![Die Beispiele auf der Seite Neues Projekt](pictures/de/gallery.png)

| Beispiele: das SDK Schritt für Schritt | Was es zeigt |
|---|---|
| Hallo C64 | Text, die 16 Farben, der Rahmen und der Hintergrund |
| Tastatur und Joystick | Ein Quadrat, das der Joystick oder die Cursortasten bewegen, und was jemand tippt |
| Sprites | Sprites aus dem Sprite-Editor: fliegend, animiert, springend, zusammenstoßend |
| Karten und weiches Scrollen | Eine Karte aus dem Karteneditor: ein Bildschirm, dann scrollt die ganze Karte vorbei |
| Ein Bild | Ein Multicolor-Bild aus dem Bildeditor, gezeigt vom SDK |
| Musik und Soundeffekte | Ein Stück und drei Soundeffekte aus dem Tracker |
| Zwei SIDs, zweimal pro Bild | Sechs Stimmen auf zwei SIDs und ein Player, der in jedem Bild zweimal läuft |
| Raster-Interrupts | Ein Bildschirm in drei Teilen und Balken, die auf den Punkt genau stillstehen |
| Disketten-Ein- und -Ausgabe | Level, die von der Diskette geladen werden, ein Highscore, der auf ihr gespeichert wird |
| Münzhöhle | Ein kleines Spiel, gemacht mit jedem Editor: Bild, Karte, Sprites und Musik |
| REU und GeoRAM | Vier Bildschirme, die in einer Speichererweiterung liegen und nacheinander gezeigt werden, jeder im Nu |

| Beispiele: Demo-Effekte | Stufe | Was es zeigt |
|---|---|---|
| Rasterbalken | ●○○ | Farbbalken, Farbzyklen und eine wehende Textzeile aus einer Copperliste |
| Weicher Scroller | ●○○ | Eine Textzeile, die Punkt für Punkt vorbeigleitet |
| FLD | ●●○ | Ein Logo, das hüpft, ohne dass sich ein Byte bewegt |
| Offene Ränder | ●●○ | Sprites im Rahmen über und unter dem Text |
| Sprite-Multiplexer | ●●○ | 24 Bälle auf den 8 Sprites des VIC |
| Ein Demo-Teil | ●●○ | Musik, Balken, ein Logo und ein Scroller auf einmal |
| FLI-Bild | ●●● | Ein Bild mit eigenen Farben in jeder Zeile |
| DYCP | ●●○ | Ein Lauftext auf einer Welle: jeder Buchstabe in seiner eigenen Höhe |
| Sinus-Scroller | ●●● | Buchstaben, die sich Punkt für Punkt an einer Welle entlang biegen |
| DYSP | ●●● | Acht Sprites, die durch die seitlichen Ränder wehen |
| Tech-Tech | ●●○ | Ein Logo, in dem jede Zeile für sich schwankt |
| Plasma | ●●○ | Feuer, das über den ganzen Bildschirm fließt |
| Rotozoomer | ●●○ | Ein gekachelter Boden, der sich dreht und zoomt |
| Vektorwürfel | ●●● | Ein Würfel aus Linien, der in Perspektive taumelt |
| VSP | ●●● | Der ganze Bildschirm gleitet zur Seite, und kein Byte wird kopiert |
| AGSP | ●●● | Eine Welt, viermal so groß wie der Bildschirm, gleitet in jede Richtung vorbei |
| Eine Demo | ●●○ | Drei Teile, ihre Übergänge und ein Stück, mit `c64::demo` aus dem SDK |

Die Demo-Effekte erklären mit einem Zeitdiagramm, was in welcher Zeile geschieht, welcher Teil Assembler braucht, der auf den Takt
genau ist (das SDK hat ihn), und wo Rust genügt. VSP und AGSP können auf manchen echten C64 den Speicher verderben; ihre READMEs
sagen, was das bedeutet.

| Beispiele: Menüs, Formulare und Listen | Stufe | Was es zeigt |
|---|---|---|
| Ein Schreibtisch mit Menüs | ●○○ | Menüs, ein Fenster und eine Frage, bevor etwas verloren geht, aus Punkten gezeichnet wie bei GEOS |
| Ein Formular | ●○○ | Felder für einen Namen, eine Auswahl, Geld, eine Zahl, ein Datum und Ja oder Nein, jedes mit seiner Regel |
| Ein Lager in einer Datenbank | ●●○ | Eine Liste von Artikeln aus einer Datenbank auf der Diskette: mit den Cursortasten einen wählen, verkaufen oder entfernen |
| Ein Terminal | ●○○ | Das Aussehen der großen Rechner: eine Aktionsleiste, ein Panel, eine Befehlszeile und die Funktionstasten |
| Ein Formular im Terminal | ●○○ | Dasselbe Formular im Aussehen des Terminals: Beschriftungen mit Punkten und Meldungen unter dem Panel |
| 80 Spalten | ●●○ | Das Terminal mit 80 Spalten auf einem C64, mit Buchstaben von 4 Punkten Breite |
| Ein Laden auf zwei Laufwerken | ●●● | Artikel und Kunden in einer Datenbank, die Datensätze in Laufwerk 8 und die Indizes in Laufwerk 9, auf dem Schreibtisch oder im Terminal |

Das ist `ui` aus dem SDK: Ein Programm kann wie der Schreibtisch aussehen oder wie das Terminal, mit denselben Menüs, Formularen und
Listen. *Ein Laden auf zwei Laufwerken* zeigt beides: Sein `TERMINAL` schaltet zwischen ihnen um. *REU und GeoRAM* läuft in einem VICE
mit einer REU und *Ein Laden auf zwei Laufwerken* in einem mit einer zweiten 1541 als Laufwerk 9; beides gibt die IDE VICE von selbst
(siehe [Die Datei project.toml](#die-datei-projecttoml)).

## Lektionen

**Hilfe > Kurse** öffnet die Lektionen rechts, auch auf der Startseite vor jedem Projekt; **Ansicht > Lektionen** zeigt und
verbirgt sie. Die Lektionen gibt es auf Englisch und auf Deutsch, in der [Sprache](#einrichtung) der IDE. Fünf Kurse lehren den C64
und das SDK vom ersten Programm an: *C64 & SDK: Grundlagen*, *Grafik & Sprites*, *Musik machen*, *Dein erstes Spiel* und
*Rastertricks & Demo-Effekte*. **Weiter** macht dort weiter, wo du aufgehört hast. Ein Kurs listet seine Lektionen mit ihrer Zeit;
eine Lektion, die du vorher brauchst, wird genannt, aber nichts ist gesperrt.

![Eine Lektion neben ihrer Übung](pictures/de/lessons.png)

Eine Lektion ist eine Reihe von Schritten; die Punkte oben und **Weiter** gehen durch sie hindurch. Ein Schritt erklärt, zeigt ein
ganzes Programm, fragt etwas oder gibt eine Übung:

- **Als Projekt öffnen** macht aus einem Programm in der Lektion ein Projekt und startet es in VICE.
- Ein **Quiz** fragt, welche Antwort stimmt, welchen Wert ein Register haben wird oder in welcher Zeile der Fehler steckt. Klick auf
  die Zeile oder tipp den Wert: `$D020`, `0xD020` und `53280` sind dasselbe.
- **Übung öffnen** macht ein Projekt mit dem Anfang der Übung, im Ordner für neue Projekte, und öffnet es. Ändere es, wie der
  Schritt es verlangt, dann **Erstellen > Übung prüfen** oder **Prüfen** in der Lektion. Die IDE erstellt das Programm und führt
  es in einem VICE aus, das niemand sieht, für einige Sekunden der Zeit des C64, und schaut dann, was der C64 getan hat: seine
  Register, seinen Speicher, seine Sprites, den Text und das Bild auf seinem Bildschirm. Sie sagt, was stimmt und was nicht: „Der
  Rahmen sollte rot (2) sein, ist aber blau (6).“
- Nach einer Prüfung, die fehlschlägt, kommt ein **Tipp**; nach der nächsten ein weiterer. Wenn die Übung gelöst ist, sind alle da.

Öffnest du die Übung noch einmal, öffnet sich dasselbe Projekt, mit deinen Änderungen. Dein Fortschritt und die Abzeichen für einen
Kurs, den du abgeschlossen hast, und für anderes bleiben in `%APPDATA%\com.clockcycle.ide\progress.json`.

### Vorgeschlagene Änderungen

Claude kann Änderungen an Lektionen vorschlagen, zum Beispiel wenn sich das SDK geändert hat (siehe [Claude](#claude)). Nichts
ändert sich von selbst: **Hilfe > Kurse** sagt, dass Vorschläge warten, und **Ansehen** zeigt den alten und den neuen Text jeder
Datei nebeneinander. **Annehmen** schreibt sie, **Ablehnen** wirft sie weg.

![Ein Vorschlag von Claude](pictures/de/review.png)

Die Kurse kommen mit der IDE. Unter **Extras > Einrichtung** kannst du stattdessen einen eigenen Ordner wählen, zum Beispiel eine
Kopie von ihnen, die du änderst; **Die eigenen der IDE nehmen** geht zurück.

## Claude

Die IDE bringt einen MCP-Server mit, `cc-mcp`, für Claude Code, Claude Desktop und andere Programme, die das Model Context Protocol
sprechen. Mit ihm kann Claude deine Projekte erstellen und starten, ansehen, was VICE zeigt und was im Speicher des C64 steht,
Assets exportieren, die Beispiele ausführen und die Lektionen mit dem SDK vergleichen. Claude bekommt seine Antworten auf Englisch.

**Extras > Claude verbinden** zeigt, wo `cc-mcp.exe` liegt, und kopiert, was Claude braucht:

- **Für Claude Code kopieren**: ein Befehl, `claude mcp add clockcycle -- "…\cc-mcp.exe"`. Führ ihn einmal in einem Terminal aus.
- **Für Claude Desktop kopieren**: Zeilen für `%APPDATA%\Claude\claude_desktop_config.json`. Setz sie in die Datei (oder füg sie
  mit den `mcpServers` dort zusammen) und starte Claude Desktop neu.

`cc-mcp` nutzt die Einstellungen der IDE: Richte zuerst die IDE ein. `docs/MCP.md` im Repository sagt, was jedes Werkzeug tut.

## Der Editor

rust-analyzer hilft dir beim Tippen mit Rust: Er ergänzt Namen, erklärt, was unter der Maus ist, und zeigt Fehler. Er braucht
einige Sekunden, nachdem ein Projekt geöffnet wurde. Die Statusleiste unten sagt dann **Rust-Hilfe: bereit**. Ein Klick dort
startet ihn neu.

![Eine Erklärung zu println aus dem SDK](pictures/de/hover.png)

F12 springt dorthin, wo ein Name herkommt, auch ins SDK. Solche Dateien sind nur zum Ansehen.

**Takte.** In einer `.s`-Datei zeigt der Rand, wie viele Takte jeder Befehl braucht, so wie die Kommentare des SDK sie zählen: `4`,
`4+`, wenn ein Index eine Seitengrenze überschreiten kann (dann ein Takt mehr), `2/3` für einen Sprung (3, wenn er springt, 4 in
eine andere Seite). Markier Zeilen, und die Statusleiste zählt sie zusammen: die wenigsten und die meisten. **Ansicht > Taktzyklen**
schaltet den Rand aus und ein.

![Takte am Rand einer .s-Datei und ihre Summe in der Statusleiste](pictures/de/cycles.png)

Die Zahl einer Zeile kommt nur aus der Zeile. Eine Adresse liegt in der Zeropage, wenn sie eine Zahl unter 256 ist, eines der
Register von llvm-mos, mit `.zeropage` deklariert, ein Label in einem Abschnitt `.zp` oder eine Konstante, die eines davon ist, auch
eine aus einer Datei, die `.include` von daneben holt (`.set status, $90` in `drive.inc`). Eine Adresse aus dem Argument eines
Makros könnte beides sein: Eine solche Zeile zeigt nichts.

**Markdown.** Eine `.md`-Datei öffnet sich als Seite: Überschriften, Tabellen, Bilder, Code in den Farben des Editors und Kästen
für Hinweise und Warnungen (`> [!NOTE]`, `> [!TIP]`, `> [!WARNING]`). Ein Link auf eine andere `.md`-Datei öffnet sie, ein Link auf
eine Überschrift springt dorthin, ein Link ins Web öffnet den Browser. **Ansicht > Code** (F7) zeigt den Text der Datei, um ihn zu
ändern, **Ansicht > Vorschau** (Umschalt+F7) wieder die Seite; sie steht, wo die Editoren **Ansicht > Designer** haben. Eine Stelle im Text, aus einer Suche oder einem Fehler, zeigt den Text.

## Wenn etwas nicht stimmt

![Ein Fehler im Editor und in der Fehlerliste](pictures/de/problem.png)

Die **Fehlerliste** zeigt, was der Compiler und rust-analyzer gefunden haben. Klick auf eine Zeile, und der Editor geht dorthin.
Lass die Maus auf einer Zeile, um die ganze Erklärung zu lesen. **Ausgabe** zeigt alles, was der Compiler gesagt hat.

## Suchen und zurückgehen

### In Dateien suchen

**Bearbeiten > Suchen und ersetzen > In Dateien suchen** (Strg+Umschalt+F) durchsucht alle Dateien des Projekts auf einmal; die
**Schnellsuche** (Strg+F) durchsucht die Datei, die vorne ist. Der Dialog beginnt mit dem Wort am Cursor.

- **Suchen in**: das gesamte Projekt, das aktuelle Dokument, alle geöffneten Dokumente oder das SDK, um nachzulesen, wie es etwas
  macht. Der Ordner `build` und was Werkzeuge anlegen (`target`, `.git`) bleiben weg.
- **Dateitypen**: zum Beispiel `*.rs;*.s`. Ein `!` davor lässt Dateien weg: `!*.ron` überspringt Sprites, Karten, Bilder und Musik.
- **Groß-/Kleinschreibung beachten**, **Nur ganzes Wort suchen** und **Reguläre Ausdrücke verwenden** (die von Rust: `\d+`, `^fn`,
  `(\w+) = (\w+)`).

![Suchergebnisse: jede Datei mit ihren Zeilen, der Treffer markiert](pictures/de/find.png)

**Alle suchen** listet jede gefundene Zeile in den **Suchergebnissen** auf, Datei für Datei. Ein Klick auf eine Zeile zeigt sie im
Editor. **F8** geht zur nächsten Zeile der Liste und **Umschalt+F8** zur vorherigen, durch alle Dateien: Solange die Suchergebnisse
unten zu sehen sind, gehen diese Tasten durch sie statt durch die Fehler. Geöffnete Dateien zählen mit dem, was in ihnen getippt ist,
auch bevor sie gespeichert sind.

**In Dateien ersetzen** (Strg+Umschalt+H) hat dazu **Ersetzen durch**; mit einem regulären Ausdruck steht `$1` darin für das, was das
erste Klammerpaar gefunden hat. **Alle suchen** zeigt zuerst, was sich ändern würde, durchgestrichen und neu, und ändert nichts.
**Alle ersetzen** ändert jede Datei im Editor, als einen Schritt, den **Rückgängig** zurücknimmt: Die Dateien bleiben mit ihren
Änderungen offen, und du speicherst sie, wenn sie stimmen. Ohne **Geänderte Dateien nach „Alle ersetzen“ geöffnet lassen** werden sie
sofort gespeichert, und die, die nicht offen waren, wieder geschlossen; das lässt sich nicht rückgängig machen. Das SDK lässt sich
nicht ändern.

### Lesezeichen

Ein Lesezeichen merkt sich eine Zeile, um zu ihr zurückzukommen. **Bearbeiten > Lesezeichen > Lesezeichen umschalten** (Strg+K,
Strg+K) setzt eins in die Zeile des Cursors oder nimmt es weg: ein blaues Zeichen neben den Zeilennummern. **Nächstes Lesezeichen**
(Strg+K, Strg+N) und **Vorheriges Lesezeichen** (Strg+K, Strg+P) gehen von einem zum nächsten in allen Dateien, in der Reihenfolge der
Liste, immer im Kreis. **Lesezeichen löschen** (Strg+K, Strg+L) löscht alle, nachdem es gefragt hat.

![Das Lesezeichenfenster mit zwei Lesezeichen](pictures/de/bookmarks.png)

**Ansicht > Lesezeichenfenster** (Strg+K, Strg+W) listet sie mit ihrer Datei und Zeile auf. Ein Klick geht dorthin; F2 oder ein
Doppelklick gibt einem einen eigenen Namen; Entf löscht es. Lesezeichen wandern mit ihren Zeilen, während du tippst, und jedes
Projekt behält seine in `.clockcycle/bookmarks.json`, auch fürs nächste Mal.

### Rückwärts und vorwärts navigieren

Die IDE merkt sich, wo du warst: in einer anderen Datei oder zehn Zeilen und mehr entfernt in derselben, nach einem Sprung mit F12,
einem Klick auf ein Suchergebnis oder einen Fehler, einem Lesezeichen oder einem Klick mit der Maus. **Ansicht > Rückwärts navigieren**
(Strg+-) geht dorthin zurück und **Vorwärts navigieren** (Strg+Umschalt+-) wieder vor; das tun auch die Seitentasten der Maus und die
beiden Pfeile links in der Symbolleiste. Eine Datei mit Sprites, eine Karte, ein Bild oder Musik zählt als eine Stelle.

Solange der Bildeditor oder der Karteneditor den Fokus hat, kommen seine eigenen Tasten zuerst, wie in den Designern von Visual Studio:
Strg+- macht das Bild kleiner, und im Bildeditor korrigiert Strg+Umschalt+F die Farben. Anderswo navigieren und suchen sie.

## Optionen

**Extras > Optionen** hat, was ändert, wie die IDE für dich arbeitet, in allen Projekten. Die Änderungen zählen, wenn du **OK**
drückst.

![Extras > Optionen mit den Einstellungen des Text-Editors](pictures/de/options.png)

| Seite | Was |
|---|---|
| **Umgebung** | Beim Start der IDE das letzte Projekt öffnen; die Sprache, wie in der Einrichtung |
| **Schriftarten** | Die Schriftart des Editors und ihre Größe, mit einem Beispiel |
| **Text-Editor** | Lange Zeilen umbrechen, Zeilennummern, Leerzeichen und Tabstopps zeigen, eine Übersicht der Datei neben der Bildlaufleiste, Taktzyklen in `.s`-Dateien, die Hilfslinie bei Spalte 100 |
| **Tabstopps** | Die Tabulatorgröße, Leerzeichen oder Tabstopps und ob eine Datei die Einrückung behält, die sie schon hat |
| **Projekte** | Wohin neue Projekte kommen |
| **Debuggen** | Nur eigener Code und In Interrupts springen, wie im Menü **Debuggen** |

**Editor-Einstellungen zurücksetzen** bringt den Editor zurück, wie er kommt.

## Der Debugger

Der Debugger hält dein Programm an, wo du willst, und zeigt, was in diesem Moment im C64 ist. VICE steht in der Zeit still.

Drück F5, um das Programm zu erstellen und zu starten. Oder drück F10: Dann hält es in seiner ersten Zeile an. Während du debuggst,
ist die Statusleiste orange.

![Der Debugger in der ersten Zeile eines Programms](pictures/de/debugger.png)

Der gelbe Pfeil steht in der Zeile, die als Nächstes kommt. Von dort aus:

| Tasten | Was |
|---|---|
| F5 | Weiter, bis zum nächsten Haltepunkt |
| F10 | Eine Zeile weiter. Eine Funktion, die aufgerufen wird, läuft als Ganzes |
| F11 | Eine Zeile weiter, auch in eine Funktion hinein, die aufgerufen wird |
| Umschalt+F11 | Laufen, bis die Funktion fertig ist |
| Strg+F10 | Bis zur Zeile mit dem Cursor laufen |
| Strg+Alt+Pause | Sofort anhalten, wo das Programm gerade ist |
| Umschalt+F5 | Das Debuggen beenden, und VICE mit ihm |
| Strg+Umschalt+F5 | Neu erstellen und starten |

**Debuggen > Trennen** beendet das Debuggen und lässt das Programm weiterlaufen. **Debuggen > An Prozess anhängen…** (Strg+Alt+P)
übernimmt ein Programm, das schon läuft. Es fragt, wo:

- **Im VICE, das die IDE gestartet hat**, mit Strg+F5 oder vor einem Trennen.
- **In einem VICE an einer Adresse**: VICEBOOT oder ein VICE, das mit `-binarymonitor` gestartet wurde, auf diesem PC oder einem
  anderen. Schreib seinen Namen oder seine Nummer und den Port, wie in `192.168.1.20:6502`.
- **Auf einem Ultimate 64 oder 1541 Ultimate**, mit seiner Adresse in deinem Netzwerk und seinem Netzwerkpasswort, falls es eines
  hat. Es braucht die Firmware 3.11 oder neuer. **Das Programm zuerst dort starten** schickt es hinüber. Ein Ultimate kann nicht an
  Haltepunkten anhalten, nicht Schritt für Schritt gehen und keine Register zeigen: Dort lässt du laufen, schaust und patchst.
  **Alle unterbrechen** hält ihn an, und die Fenster zeigen und ändern seinen Speicher; **Weiter** lässt ihn weiterlaufen. Schritte
  und Haltepunkte sind in der Zeit ausgegraut.

In jedem Fall muss das Programm das zuletzt erstellte sein: Der Debugger nimmt seine Namen und Zeilen von dort.

### Haltepunkte

Klick neben eine Zeilennummer oder drück F9 in der Zeile: Ein roter Punkt erscheint, und das Programm hält dort an. Ein hohler Punkt
ist ausgeschaltet, oder die Zeile hat keinen Maschinencode; lass die Maus auf ihm, um zu sehen, warum. Klick mit der rechten Taste
darauf für seine Einstellungen.

**Debuggen > Neuer Haltepunkt…** macht die anderen Arten:

![Ein Haltepunkt an einer Zeile des Bilds](pictures/de/breakpoint.png)

| Anhalten | Wofür |
|---|---|
| **wenn Speicher benutzt wird** | Findet heraus, wer eine Variable oder eine Adresse ändert: `PLAYER.lives`, `$D020`, `$0400-$07E7` |
| **an einer Zeile des Bilds** | Hält an, wenn das Bild bis dorthin gezeichnet ist. Gut für Rastereffekte |
| **an einer Adresse** | Für Maschinencode |

Jeder Haltepunkt kann eine Bedingung und eine Trefferanzahl haben:

- **Nur wenn** `lives == 0 && X > 10`. Du kannst Variablen benutzen, die Register `A X Y SP PC`, `LINE` und `CYCLE` des Bilds und
  Speicher, wie in `[$D012]`.
- **Trefferanzahl**: nur beim fünften Mal anhalten, ab dem fünften Mal oder bei jedem fünften Mal.

Wenn VICE eine Bedingung nicht selbst prüfen kann, tut es die IDE. Das Programm hält dann jedes Mal kurz an und läuft langsamer.

Haltepunkte bleiben im Ordner des Projekts, in `.clockcycle/debug.json`.

### Was die Fenster zeigen

| Fenster | Tasten | Was darin ist |
|---|---|---|
| **Lokal** | Strg+Alt+V, L | Die Variablen dieser Funktion und die `static`-Variablen des Programms |
| **Überwachen** | Strg+Alt+W, 1 | Was du dort hineinschreibst: eine Variable oder eine Rechnung wie `[$0400] + X` |
| **Register** | Strg+Alt+G | Der Prozessor, seine Flags und wo das Bild gerade gezeichnet wird |
| **Speicher** | Strg+Alt+M, 1 | Alle 64 KB. Wähle, was du sehen willst: was der Prozessor sieht, RAM, ROM oder die Chips |
| **Aufrufliste** | Strg+Alt+C | Wer wen aufgerufen hat. Klick auf eine Zeile, um dorthin zu gehen |
| **Haltepunkte** | Strg+Alt+B | Alle Haltepunkte und wie oft jeder getroffen wurde |
| **Disassembly** | Strg+Alt+D | Der Maschinencode mit deinen Zeilen dazwischen. Darin gehen F10 und F11 Befehl für Befehl |
| **Befehlsverlauf** | | Die letzten 200 Befehle vor dem Anhalten, mit Registern. Klick auf eine deiner Zeilen, um dorthin zu gehen. Nur in VICE |
| **Chips** | | Der VIC-II, der SID und beide CIAs: jedes Register und was sein Wert bedeutet |
| **Grafik** | | Das Bild, wie VICE es zeigt, die acht Sprites und die Zeichen, alles aus dem Speicher des C64 gelesen |
| **Module** | Strg+Alt+U | Was die Debug-Informationen des Programms haben und was ihnen fehlt |

Was sich seit dem letzten Anhalten geändert hat, ist rot. Klick auf einen Wert, um ihn zu ändern. Lass im Editor die Maus auf einem
Namen, um seinen Wert zu sehen.

Die Register des SID lassen sich nicht zurücklesen: **Chips** zeigt, was laut VICE zuletzt geschrieben wurde. **Debuggen >
C64-Bildschirm speichern unter…** speichert das Bild, mit den Farben, die im Sprite-Editor gewählt sind, als PNG.

![Der Bildschirm des C64, seine Sprites und Zeichen, während das Programm stillsteht](pictures/de/graphics.png)

Zwei Dinge im Menü **Debuggen** ändern, wie Schritte gehen. **Nur eigener Code** ist zuerst an: Schritte halten nicht im SDK an.
**In Interrupts springen** ist zuerst aus: Ein Interrupt läuft zwischen zwei Schritten als Ganzes.

### Was seltsam aussehen kann

Der Compiler macht Programme klein und schnell, und der Debugger zeigt, was wirklich da ist:

- Er fügt Zeilen zusammen und ändert ihre Reihenfolge. Ein Schritt kann eine Zeile überspringen oder zu einer zurückgehen.
- Er lässt Variablen weg, die er nicht braucht. Dann fehlen sie in **Lokal**. Eine `static`-Variable ist meistens da.
- **Aufrufliste** sagt *(wahrscheinlich)*, wo der Stack des C64 es nicht sicher verrät.
- Wenn du beim Debuggen tippst, wandern die Markierungen mit ihren Zeilen. Neue Zeilen kommen mit dem nächsten Erstellen ins Programm.

Wo die Debug-Informationen fehlen, zeigt der Debugger, was er kann: den Namen der Funktion, den Maschinencode, den Speicher. Wenn das
Debuggen beginnt, listet **Ausgabe**, was fehlt, und **Module** sagt dasselbe und was es dich kostet. Jeder Eintrag ist ein Wunsch an
die, die den Compiler oder das SDK machen: **Als Wünsche kopieren** legt sie in die Zwischenablage.

![Was den Debug-Informationen fehlt](pictures/de/modules.png)

## Sprites

**Projekt > Neue Sprites hinzufügen…** macht eine Datei für Sprites im Ordner `assets` und öffnet sie im Sprite-Editor. Eine Datei
kann viele Sprites haben, zum Beispiel alle eines Levels.

![Der Sprite-Editor](pictures/de/sprites.png)

| Teil | Was du dort tust |
|---|---|
| Links | Ein Sprite wählen oder eines hinzufügen. Sein Name ist der Name in deinem Programm: `space ship` wird zu `SPACE_SHIP`. |
| Mitte | Zeichnen. Die linke Taste setzt Punkte in der gewählten Farbe, die rechte nimmt sie weg. |
| Unten | Die Einzelbilder der Animation |
| Rechts | Name, Größe, Farben und wie die Animation spielt. Das kleine Bild zeigt das Sprite in seinen echten Proportionen. |

- **Multicolor**: Punkte sind doppelt so breit, und es gibt drei Farben. Zwei davon teilen sich alle Multicolor-Sprites der Datei,
  weil der C64 sie nur einmal für den ganzen Bildschirm hat. Multicolor ein- oder auszuschalten behält die Bytes, also sieht das Bild
  anders aus.
- **Overlay**: ein zweites Sprite vor dem ersten, mit feinen Punkten in einer Farbe. Es ist gut für Umrisse und Augen. Ein solches
  Sprite braucht zwei der acht des C64.
- **Hintergrund** ist nur zum Ansehen des Sprites im Editor. Im Programm ist das Sprite dort durchsichtig.
- Um eine Farbe zu ändern, wähle sie über der Palette und klick dann auf die neue.
- **Palette** wählt, wie die 16 Farben in den Editoren aussehen, hier und im Bildeditor: Colodore (zuerst), Pepto oder eine der
  Paletten deines VICE (seine `.vpl`-Dateien, aus dem VICE, das die IDE nutzt). Ein Foto wird mit der Palette umgewandelt, die du
  siehst.

### Zeichnen

**Rechteckauswahl** (A) wählt einen Teil des Einzelbilds. Zieh darin, um ihn zu verschieben: Er zählt dort, wo du loslässt, ein Schritt
für Strg+Z. Strg+C kopiert ihn, Strg+X schneidet ihn aus, Strg+V setzt ihn in dieses Einzelbild, ein anderes oder ein anderes Sprite:
Er liegt lose an der Stelle der Auswahl; zieh ihn dorthin, wo er hingehört, und die Eingabetaste oder ein Klick außerhalb setzt ihn ab.
Entf leert die Auswahl, oder das Einzelbild, wenn es keine gibt; Esc gibt auf. Ohne Auswahl kopieren Strg+C und Strg+V das ganze
Einzelbild.

**Sprite > Beim Zeichnen spiegeln** zeichnet ein zweites Mal auf der anderen Seite: links und rechts (M), oben und unten (Umschalt+M)
oder beides, für Formen, die auf beiden Seiten gleich sind. Gestrichelte Linien zeigen die Mitte.

**Umkehren** (I) setzt die leeren Punkte und leert die gesetzten; in Multicolor tauschen die Farben paarweise ihre Plätze. **Farben
tauschen** gibt den Punkten einer Multicolor-Farbe eine andere und umgekehrt. Mit **Für alle Einzelbilder** (Umschalt+A) ändern
Spiegeln, Verschieben, Umkehren, Farben tauschen und Leeren jedes Einzelbild des Sprites, ein Schritt für Strg+Z. **Sprite leeren**
(Strg+Entf) leert jedes Einzelbild und behält sie.

Die Zeile unter den Punkten zeigt den Punkt unter der Maus, seine Farbe und sein Byte: seine Nummer unter den 63, hexadezimal und in
Bits, wie der C64 es hat. **Bytes anzeigen** (Y) zeigt alle 63 neben den Punkten, drei in einer Zeile; das unter der Maus ist markiert.

**Kombinierte Sprites** zeichnet mehrere Sprites als ein Bild: zwei nebeneinander, zwei übereinander oder vier. Es sind das gewählte
Sprite und die nach ihm in der Liste, im selben Einzelbild; Linien zeigen, wo eines endet. Was du zeichnest, kommt in jedes von ihnen,
ein Schritt für Strg+Z. Sie müssen alle Multicolor sein oder keines. In deinem Programm setzt du sie selbst zusammen: 24 Punkte
auseinander und 21 Zeilen (doppelt so viel, wenn sie **Doppelt so breit** oder **Doppelt so hoch** sind).

![Zwei Sprites nebeneinander, als eines gezeichnet, mit den Bytes dessen unter der Maus](pictures/de/joined.png)

### Animationen

**Einfg** macht ein neues Einzelbild als Kopie von diesem, so zeichnest du nur, was sich bewegt. **Einzelbild davor zeigen** lässt
das Einzelbild davor durchscheinen. **Jedes Einzelbild** sagt, wie viele Bilder des Bildschirms lang ein Einzelbild gezeigt wird.
Darunter gibt **Einzelbild 3** (die Nummer des gewählten) diesem Einzelbild eine eigene Zeit, länger oder kürzer; leer nimmt es **Jedes
Einzelbild**. In der Reihe der Einzelbilder zeigt ein solches seine Zeit nach seiner Nummer. `animate` in deinem Programm spielt sie
genauso lang. Die Eingabetaste spielt die Animation.

**Sprite > Animation > In Einzelbilder drehen** macht 4, 8 oder 16 Einzelbilder nach diesem, jedes einen Schritt weiter gedreht: für ein
Schiff oder ein Auto, das sich dreht. Es dreht das Sprite so, wie der C64 es zeigt, mit seinen breiten Punkten; eine kleine Form verliert
in manchen Winkeln Punkte, also sieh dir jedes Einzelbild an. **Gespiegelte Kopie aller Einzelbilder** fügt ein Sprite hinzu, dessen
Einzelbilder alle gespiegelt sind: Eines, das nach rechts läuft, bekommt eines, das nach links läuft.

### In deinem Programm

Die IDE schreibt `src/assets.rs` aus den Dateien in `assets`, bei jedem Erstellen und immer, wenn du Sprites speicherst. Ändere sie
nicht. Für ein Sprite `SPACE_SHIP` in `assets/game.sprites.ron`:

```rust
let mut ship = assets::game::SPACE_SHIP.load().figure(Sprite::S0);
ship.show_at(0, 100);
loop {
    vic::wait_frames(1);
    ship.move_by(1, 0);
    ship.animate();
}
```

- `load` legt die Formen dorthin, wo der Grafikchip des C64 sie sieht. Einmal reicht für mehrere Figuren mit denselben Formen.
- `figure` setzt Farben und Größe. Mit einem Overlay nimmt es auch das nächste Sprite, hier `S1`.
- `animate` spielt die Animation wie im Editor. Ruf es einmal für jedes Bild auf.
- Es gibt auch `hide`, `move_to`, `set_frame`, `touches` und `set_behind`. `actor()` gibt dir den `Actor` des SDK für alles Übrige.
- Die Formen allein gibt es auch: `assets::game::SPACE_SHIP_SHAPES`.

### Änderungen, während das Programm läuft

Wenn du ein Sprite speicherst, während das Programm in VICE läuft, erscheinen seine neuen Punkte dort sofort. Farben, eine neue Größe
und neue Einzelbilder brauchen einen neuen Start.

### Die Bühne

Der C64 hat acht Sprites und zeigt nicht mehr als acht in einer Zeile. **Sprite > Bühne** zeigt den Bildschirm: Setz Sprites darauf
und beweg sie mit der Maus oder den Pfeiltasten (mit Umschalt: 8 Punkte auf einmal). Zeilen mit zu vielen Sprites werden rot. Mit
mehr als acht Sprites insgesamt muss das Programm einige von ihnen weiter unten auf dem Bildschirm noch einmal benutzen. Die Bühne
ist nur ein Plan; sie kommt nicht in dein Programm.

![Zu viele Sprites in einigen Zeilen](pictures/de/stage.png)

### Andere Programme

**Sprite > Importieren…** und **Sprite > Exportieren…** kennen diese Dateien:

| Datei | Was sie hat |
|---|---|
| `.png` | Sprites nebeneinander ohne Lücken, je 24 x 21 Punkte. Sie werden die Einzelbilder eines Sprites. Farben werden zu den nächsten des C64; durchsichtige Punkte, sonst die Farbe der Ecke oben links, sind der Hintergrund. Der Export schreibt die Einzelbilder in eine Reihe und ein Overlay in eine zweite Reihe darunter. |
| `.bin`, `.prg` | Nur Bytes, 64 oder 63 für jede Form. Der Export schreibt `.bin`, auch mit den Formen des Overlays hinter den anderen. |
| `.spd` | SpritePad, nur seine Formatversion 1. Hat es mehrere Animationen, wird jede Form ein eigenes Sprite. |

### Der Text dahinter

**Ansicht > Code** (F7) zeigt die Datei als Text, **Ansicht > Designer** (Umschalt+F7) geht zurück. Der Text ist für Menschen
gemacht: Du kannst ihn lesen, ändern und in Git sehen, was sich geändert hat. Rückgängig wirkt über beide hinweg.

### Tasten im Sprite-Editor

| Tasten | Was |
|---|---|
| P, L, F | Stift, Linie, Füllen |
| R, B, E, D | Rechteck, gefülltes Rechteck, Ellipse, gefüllte Ellipse |
| A | Rechteckauswahl |
| M, Umschalt+M | Beim Zeichnen spiegeln: links und rechts, oben und unten |
| 1 bis 4 | Farbe zum Zeichnen |
| Pfeiltasten, Leertaste | Über die Punkte gehen, einen setzen. Für Linien und Formen: Leertaste an beiden Enden |
| H, V, T | Horizontal spiegeln, vertikal spiegeln, um eine Vierteldrehung drehen |
| I, Umschalt+A | Umkehren; für alle Einzelbilder an oder aus |
| Strg+Pfeiltasten | Alle Punkte verschieben. Was auf einer Seite hinausgeht, kommt auf der anderen zurück |
| Entf | Die Auswahl leeren, oder das Einzelbild. In der Liste links: das Sprite löschen |
| Strg+Entf | Das Sprite leeren: jedes Einzelbild |
| , und . | Einzelbild davor, nächstes Einzelbild |
| < und > | Das Einzelbild nach links, nach rechts verschieben |
| Einfg, Umschalt+Einfg | Neues Einzelbild als Kopie, neues leeres Einzelbild |
| Umschalt+Entf | Das Einzelbild löschen |
| Strg+X, Strg+C, Strg+V, Strg+A | Die Auswahl oder das ganze Einzelbild ausschneiden, kopieren, einfügen; alles auswählen |
| Eingabe | Einen losen Teil absetzen; sonst abspielen, anhalten |
| Esc | Die Auswahl aufgeben, oder einen losen Teil |
| O, G, S, Y | Einzelbild davor zeigen, Gitter zeigen, Bühne, Bytes anzeigen |

## Karten

**Projekt > Neue Karte hinzufügen…** macht eine Datei für Zeichen, Kacheln und Karten im Ordner `assets` (`world.tiles.ron`) und
öffnet sie im Karteneditor. Alle Karten einer Datei teilen sich ihre Zeichen und Kacheln, zum Beispiel alle Level eines Spiels.

![Der Karteneditor](pictures/de/maps.png)

| Teil | Was du dort tust |
|---|---|
| Links | Die Zeichen: Wähle oben eines und zeichne es unten. Die linke Taste zeichnet in der gewählten Farbe, die rechte nimmt Punkte weg. **Multicolor** macht Punkte doppelt so breit, mit drei Farben. Die **Flags** sagen, wofür ein Zeichen in deinem Programm da ist, zum Beispiel `SOLID` oder `LADDER`; schreib ihre Namen in das Feld darunter, durch Leerzeichen getrennt. |
| Mitte | Die Karten, je eine Registerkarte, und die gewählte. Der gestrichelte Rahmen ist, was der Bildschirm am Anfang zeigt. |
| Rechts | Die Kacheln: Wähle eine oder mit Strg mehrere für das Werkzeug **Zufällig**. Darunter die gewählte Kachel: Ein Klick setzt das gewählte Zeichen dorthin, ein Klick mit der rechten Taste nimmt das Zeichen von dort. Dann Name und Größe der Karte, die Farben und die Arten von Objekten. |

Eine Kachel hat 2 x 2 Zeichen oder mehr: **Karte > Kachelgröße…** (2, 4, 6 oder 8 auf jeder Seite). Ihre Farben gehören zu Blöcken
von 2 x 2 Zeichen, weil der C64 eine Karte nur so weich scrollt: Klick auf eine Stelle der Kachel, um ihren Block zu wählen, dann auf
eine Farbe. Unter der Karte sagt der Editor, was der C64 so nicht zeigen kann, zum Beispiel Multicolor und andere Zeichen in einem
Block. Dann lässt sich das Programm nicht erstellen.

### Werkzeuge

| Werkzeug | Was es tut |
|---|---|
| Stift | Setzt die gewählte Kachel dorthin. Mit einem Stempel den ganzen Stempel |
| Linie, Gefülltes Rechteck | Von dort, wo du die Taste drückst, bis dort, wo du sie loslässt |
| Füllen | Alle Stellen rundum mit derselben Kachel |
| Zufällig | Ein Rechteck, mit einer der gewählten Kacheln an jeder Stelle, nach Zufall |
| Objekte | Ein Klick setzt ein Objekt der gewählten Art dorthin oder wählt eines. Zieh es, um es zu bewegen, Entf nimmt es weg |

Die rechte Taste nimmt die Kachel unter der Maus. Mit Umschalt nimmt Ziehen einen Teil der Karte als **Stempel**, den der Stift dann
in einem Stück absetzt.

### Objekte

Gegner, Münzen, Türen: **Karte > Neue Art von Objekten…** macht eine Art, **+ Neues Feld** gibt ihr Werte, etwa `speed` (eine Zahl)
oder `boss` (ja oder nein). Das Werkzeug **Objekte** setzt sie auf die Karte. In deinem Programm ist jede Art ein Struct, und jede
Karte hat eine Liste ihrer Objekte:

```rust
for coin in assets::world::LEVEL_1_COIN.iter() {
    // coin.x, coin.y: where it is on the map, in dots; coin.value
}
```

### Vorschau

**Karte > Scrollen vorschauen** (S) zeigt die Karte, wie der C64 sie zeigt: 38 x 24 Zeichen. Die Pfeiltasten bewegen sie, mit
Umschalt schneller. Esc geht zurück.

![So, wie der C64 es zeigt](pictures/de/preview.png)

### In deinem Programm

Für eine Karte `LEVEL_1` in `assets/world.tiles.ron`:

```rust
let mut view = assets::world::LEVEL_1.show(0, 0);
let mut x = 0;
loop {
    x += 2;
    view.scroll_to(x, 0); // waits for the next picture
    view.place(&mut ship, x + 100, 60);
    if view.flags_at(x + 100, 81) & assets::world::flags::SOLID != 0 {
        // the ship stands on something
    }
}
```

- `show` legt die Zeichen in den Speicher, setzt die Farben und zeichnet die Karte ab dieser Stelle. Die Karte bedeckt den ganzen
  Bildschirm.
- `scroll_to` bewegt sie weich, bis zu 8 Punkte jedes Mal. Bei 4 Punkten zur Seite und 2 schräg (PAL) bleibt noch Zeit für deinen
  eigenen Code.
- `place` setzt ein Sprite an eine Stelle der Karte und verbirgt es, solange es nicht auf dem Bildschirm ist. Sprites funktionieren
  wie immer, mit bis zu 32 Formen.
- `flags_at` sagt die Flags des Zeichens an einer Stelle der Karte; `width` und `height` ihre Größe in Punkten.
- `leave` gibt den Bildschirm dem Text zurück.

Die IDE macht aus deinen Kacheln die des SDK (`c64::tiles`): Jeder andere Block von 2 x 2 Zeichen wird einer. Der C64 kann 256 davon
scrollen; unter der Karte sagt der Editor, wie viele deine Karten brauchen.

### Andere Programme

**Karte > Zeichen oder Bild importieren…**:

| Datei | Was geschieht |
|---|---|
| `.bin`, `.64c`, `.chr`, `.prg` | Zeichen als Bytes, 8 für jedes. Sie treten an die Stelle der ersten Zeichen. Zwei Bytes mehr am Anfang, die Adresse, machen nichts. |
| `.png` | Ein Bild einer ganzen Karte. Es wird zu Zeichen und Kacheln, hinter denen, die schon da sind, und zur gewählten Karte. Jedes Zeichen darf eine Farbe außer dem Hintergrund haben und jeder Block eine; der Hintergrund ist die Farbe, die am häufigsten vorkommt. Bilder in Multicolor lassen sich noch nicht lesen. |

**Zeichen exportieren…** schreibt 8 Bytes für jedes Zeichen, **Karte als Bytes exportieren…** ein Byte für jede Kachel der Karte,
Zeile für Zeile.

### Tasten im Karteneditor

| Tasten | Was |
|---|---|
| P, L, B, F, R, O | Stift, Linie, gefülltes Rechteck, Füllen, Zufällig, Objekte |
| 1 bis 4 | Farbe, mit der Zeichen gezeichnet werden |
| S | Scrollen vorschauen. Pfeiltasten bewegen, Umschalt ist schneller, Esc geht zurück |
| G | Gitter zeigen |
| Strg+=, Strg+- | Größer, kleiner |
| Entf | Das gewählte Objekt löschen |
| Strg+C, Strg+V | Das Zeichen kopieren, in ein anderes einfügen |

Noch nicht da: der Extended Color Mode, Regeln, die Kacheln nach ihren Nachbarn wählen (Auto-Tiling), Karten kleiner packen und die
Dateien von CharPad.

## Bilder

**Projekt > Neues Bild hinzufügen…** macht ein Bild im Ordner `assets` (`title.picture.ron`) und öffnet es im Bildeditor. Ein neues
Bild ist in Multicolor; **Bild > In anderen Modus umwandeln…** macht es zu Hires, PETSCII, FLI, AFLI, IFLI oder einem der Modi aus
Zeichen.

![Der Bildeditor](pictures/de/image.png)

| Modus | Punkte | Farben |
|---|---|---|
| **Multicolor** | 160 x 200, doppelt so breit wie hoch | In jedem Feld von 4 x 8 Punkten drei Farben, und überall der Hintergrund |
| **Hires** | 320 x 200 | In jedem Feld von 8 x 8 Punkten zwei Farben |
| **PETSCII** | 40 x 25 Zeichen des C64 | Eine Farbe für jedes Zeichen, und der Hintergrund. **Kleinbuchstaben** nimmt den anderen Zeichensatz des C64 |
| **FLI** | 160 x 200, doppelt so breit wie hoch | In jedem Stück von 4 x 1 Punkten drei Farben, und der eigene Hintergrund der Zeile. Jede Zeile kann einen anderen Hintergrund haben |
| **AFLI** | 320 x 200 | In jedem Stück von 8 x 1 Punkten zwei Farben |
| **IFLI** | Zwei FLI-Bilder, je 160 x 200 | Wie FLI in jedem Bild; beide haben dieselbe dritte Farbe in jedem Feld (das Farb-RAM) und dieselben Hintergründe der Zeilen |
| **Zeichen** | 320 x 200 | In jedem Feld von 8 x 8 Punkten eine Farbe auf dem Hintergrund. Bis zu 256 verschiedene Felder |
| **Multicolor-Zeichen** | 160 x 200, doppelt so breit wie hoch | In jedem Feld von 4 x 8 Punkten der Hintergrund, zwei **gemeinsame Farben** und eine der ersten acht Farben. Bis zu 256 verschiedene Felder |
| **ECM** | 320 x 200 | In jedem Feld von 8 x 8 Punkten eine Farbe auf einem von vier Hintergründen. Bis zu 64 verschiedene Felder |

![Ein FLI-Bild: oben ein Verlauf, Zeilen mit blauem Hintergrund, links schraffiert der FLI-Bug](pictures/de/fli.png)

**FLI und AFLI** ändern die Farben in jeder Zeile, wo die anderen Modi sie alle 8 Zeilen ändern. Das kann der C64 nur mit einem
Programm, das seinem Grafikchip in jeder Zeile sagt, wo die nächsten Farben sind; das SDK hat es (`c64::fx::Fli`). Es kostet etwas:

- **Der FLI-Bug.** Die 24 Punkte links in jeder Zeile außer der ersten können keine eigenen Farben haben: FLI zeigt dort den
  Hintergrund der Zeile, AFLI Hellgrau. Der Editor zeichnet Linien darüber und hält sie so.
- Die letzten drei Zeilen behalten die Farben der Zeile über ihnen.
- Während das Bild gezeigt wird, hat das Programm ein Drittel der Zeit des Prozessors und keine Sprites in den Zeilen des Bilds.
- Das Bild braucht den Speicher von $C000 bis $FFFF, also beginnt das Programm mit `c64::main!(start, stack_top = 0xC000)`. Die
  **Speicherbelegung** sagt es, wenn nicht.

**Zeichen** sind Bilder aus einem eigenen Zeichensatz, wie Spiele ihre Bildschirme zeichnen: Jedes Feld ist ein Zeichen, und der
Satz hat Platz für 256 davon (ECM: 64). Felder, die gleich aussehen, brauchen ein Zeichen, also passt ein Bild mit großen Flächen einer
Farbe leicht hinein. Sie brauchen nur 3 KB, und der Prozessor hat seine ganze Zeit. Rechts wählen **Gemeinsame Farbe** 1 und 2
(Multicolor) oder **Hintergrund** 2 bis 4 (ECM) die Farben, die alle Felder teilen, und die Zeile darunter sagt, wie viele Zeichen das
Bild hat. Mehr, als der Satz Platz hat, zählen als Farbkonflikte: **Farben korrigieren** fasst Formen zusammen, die sich ähneln.

**IFLI** zeigt zwei FLI-Bilder abwechselnd, jedes 25-mal in der Sekunde, das zweite einen Hires-Punkt weiter rechts. Das Auge mischt
sie: Wo die beiden Bilder verschiedene Farben haben, sieht es eine Farbe dazwischen, und die Punkte wirken halb so breit. Es flimmert
ein wenig, umso mehr, je mehr sich die beiden Farben in der Helligkeit unterscheiden. **Zeichnen auf** rechts wählt, ob die Werkzeuge
auf beide Bilder zeichnen (eine eigene Farbe) oder auf eines davon (eine Mischung). Der Editor zeigt, was das Auge sieht. Dein Programm
kann IFLI noch nicht zeigen, weil das SDK kein IFLI hat (seine Effekte haben FLI und AFLI): **Exportieren** macht daraus ein eigenes
Programm oder Bytes. IFLI-Bilder haben keine Ebenen.

**Bild > Werkzeug > Hintergrund der Zeilen** (K, nur in FLI und IFLI) gibt Zeilen ihren eigenen Hintergrund: Zieh mit der linken Taste
für ihre Farbe darüber, mit der rechten für die andere. **Alle Zeilen** rechts setzt den Hintergrund jeder Zeile.

Die linke Taste zeichnet mit der ersten Farbe, die rechte mit der zweiten. Klick unten auf eine Farbe für die linke Taste, Rechtsklick
für die rechte. In PETSCII setzen die Werkzeuge das gewählte Zeichen; **Zeichnet** sagt, ob sie das Zeichen, seine Farbe oder beides
setzen.

**Die Regeln des C64.** Wo du zeichnest, gewinnt deine Farbe: Bekommt ein Feld eine Farbe zu viel, wird die Farbe, die dort am
wenigsten benutzt ist, zu deiner, so bleiben Formen, wie sie sind. Bilder aus anderen Programmen oder aus dem Text können die Regeln
brechen: Solche Felder bekommen einen roten Rahmen (**Bild > Farbkonflikte anzeigen**, C), und das Programm lässt sich nicht
erstellen, bis sie stimmen. In FLI und AFLI sind die Rahmen eine Zeile hoch: Jedes Stück einer Zeile hat seine eigenen Farben.
**Bild > Farben korrigieren** (Strg+Umschalt+F) gibt jedem die Farben, die am nächsten aussehen.

Die Zeichen des C64 für PETSCII kommen aus deinem VICE; die IDE hat keine Kopie davon.

### Werkzeuge

| Werkzeug | Was es tut |
|---|---|
| Stift | Zeichnet, wo die Maus hingeht |
| Linie, Rechteck, Gefülltes Rechteck, Ellipse, Gefüllte Ellipse | Von dort, wo du die Taste drückst, bis dort, wo du sie loslässt |
| Kurve | Von dort, wo du die Taste drückst, bis dort, wo du sie loslässt, gebogen durch die Mitte des Wegs, den die Maus gegangen ist: Zeichne einen Bogen, und du bekommst einen glatten |
| Polygon, Gefülltes Polygon | Eine Ecke mit jedem Klick; ein Doppelklick oder die Eingabetaste beendet es mit einer letzten Ecke, Esc gibt es auf. Ein gefüllter Stern hat ein Loch in der Mitte |
| Füllen | Alle Punkte rundum mit derselben Farbe |
| Verlauf füllen | Füllt die Fläche derselben Farbe, wo du die Taste drückst, von der Farbe der linken Taste zu der der rechten, über alle Farben dazwischen nach Helligkeit. **Verlauf**: entlang der Linie, die du ziehst, um den ersten Punkt oder vom Rand der Fläche in ihre Mitte. **Dithering**: geordnet 4 x 4, Schachbrett, Floyd–Steinberg, Atkinson oder keins für Bänder. Mit der rechten Taste läuft er andersherum |
| Sprühdose | Punkte nach Zufall um die Maus herum. Der Regler sagt, wie weit |
| Hintergrund der Zeilen | FLI: Die Zeilen, über die du ziehst, bekommen die Farbe der Taste als Hintergrund |
| Farbe aufnehmen | Ein Klick nimmt die Farbe unter der Maus für die linke Taste, ein Rechtsklick für die rechte |
| Rechteckauswahl | Nimmt einen Teil als **Pinsel**: Die zweite Farbe ist darin leer. Ein Klick setzt ihn ab, so oft du willst; Esc lässt ihn fallen |

**Bild > Spiegeln** zeichnet ein zweites Mal auf der anderen Seite, links und rechts (M) oder oben und unten (Umschalt+M) oder beides.
**Ohne Nähte** (W) lässt, was auf einer Seite hinausgeht, auf der anderen hereinkommen, für Bilder, die sich als Kacheln wiederholen.

**Bild > Schablone**: Die Farben darin bleiben, wie sie sind, was du auch darüber zeichnest. **Zweite Farbe schützen** (Umschalt+S)
nimmt die Farbe der rechten Taste hinein oder heraus; die Reihe der Farben rechts zeigt die Schablone, und ein Klick dort tut dasselbe
für jede Farbe. **Schablone leeren** leert sie. Die Regeln des C64 gehen vor: Wo ein Feld keinen Platz für eine Farbe der Schablone
hat, ändert sie sich trotzdem.

Horizontal spiegeln, Vertikal spiegeln (H, V) drehen den Pinsel, wenn es einen gibt, sonst das ganze Bild. **Bild > Pinsel**: Um 90°
drehen (T) sowie **Doppelt so groß** (]) und **Halb so groß** ([): Ein kleinerer Pinsel mischt die Farben der Punkte, die er
zusammenlegt, und nimmt die Farbe, die dem am nächsten ist. Strg+X, Strg+C, Strg+V und Strg+A arbeiten mit dem Pinsel; Strg+A nimmt das
ganze Bild.

**Bild > Lupe** (Z) zeigt die Punkte um die Maus herum fünfmal so groß, neben dem Bild.

**Bild > Stiftspitze** stellt ein, wie dick die Werkzeuge zeichnen, 1 bis 5 Punkte, rund oder eckig, und ein **Muster**: Von den
Punkten, die ein Werkzeug erreicht, bekommen nur jeder zweite, einer von vier, drei von vier, jede zweite Zeile oder jede zweite Spalte
die Farbe, und die anderen bleiben, wie sie sind. Füllen nimmt das Muster, nicht die Größe. Dieselben Einstellungen stehen rechts, solange
ein solches Werkzeug gewählt ist.

**Bild > Pinsel > Aus Text…** (Umschalt+T) schreibt Text in den Zeichen des C64 als Pinsel in der Farbe der linken Taste; ein Klick setzt
ihn ab. Die Zeichen kommen aus deinem VICE; mit kleinen Buchstaben im Text nimmt es den Zeichensatz des C64 mit kleinen Buchstaben. In
PETSCII ist der Pinsel die Zeichen selbst.

**Bild > Farbe ersetzen** gibt jedem Punkt in der Farbe der rechten Taste die der linken: in der Auswahl oder überall. Die Regeln des C64
behalten die neue Farbe, wo sie können. **Bild > Bild verschieben** verschiebt das Bild um einen Punkt (Strg+Pfeiltasten) oder um ein
Feld (Strg+Umschalt+Pfeiltasten); was auf einer Seite hinausgeht, kommt auf der anderen herein. Um ein Feld bleiben die Farben richtig;
um einen Punkt mischen sich zwei Felder, und die Regeln entscheiden.

Entf leert die Auswahl in der Farbe der rechten Taste, oder das ganze Bild, wenn es keine gibt (auf einer Ebene: die Ebene). **Bild >
Auswahl exportieren…** speichert die Auswahl allein: als PNG oder als die Bytes des C64 der Felder, die sie berührt (Hires, Multicolor
und PETSCII).

**Bild > Vorlage > Öffnen…** legt ein Foto oder ein Bild des C64 über die Zeichnung, durchscheinend, um es abzuzeichnen. **Vorlage**
rechts stellt ein, wie viel du davon siehst; **Anzeigen** schaltet sie aus und an. Sie bleibt im Fenster: Nichts davon kommt in die
Datei.

Die Zeile unter dem Bild zeigt den Punkt unter der Maus, sein Feld und die Farben, die dieses Feld hat; rot, wenn es mehr sind, als der
C64 dort zeigen kann. In PETSCII: das Zeichen und seine Farbe.

### Ebenen

Ein Bild kann **Ebenen** über seiner eigenen haben: eine Sonne über einem Himmel, eine Figur, die du herumschiebst, ohne zu verderben,
was hinter ihr ist. **Bild > Ebenen > Neue Ebene** (Umschalt+N) legt eine leere über die Ebene, auf der du zeichnest, und du zeichnest
auf der neuen. Die Liste rechts zeigt sie, die oberste zuerst: Ein Klick wählt die, auf der du zeichnest, ein Doppelklick benennt sie
um, das Kästchen zeigt oder verbirgt sie. **Bild** ist die eigene Ebene des Bilds, mit jedem Punkt; die anderen haben nur Punkte, wo du
gezeichnet hast. Auf ihnen nimmt eine weitere Farbe, **Leer** (das Schachbrett nach den 16), Punkte weg, sodass die Ebenen darunter
wieder zu sehen sind.

Der C64 zeigt ein Bild: was du siehst, alle angezeigten Ebenen übereinander. Seine Regeln gelten für dieses eine. Wo sie einen Punkt
ändern, ändert er sich in der Ebene, die dort zu sehen ist; eine Ebene zu verbergen oder zu verschieben kann Farbkonflikte bringen, die
**Farben korrigieren** richtig macht. Der Export und dein Programm nehmen, was du siehst. Eine neue Hintergrundfarbe ändert ihre Punkte
in jeder Ebene, wie auf dem C64.

| Ebenen | Was |
|---|---|
| Neue Ebene (Umschalt+N), Ebene löschen, Ebene umbenennen… | Über der, auf der du zeichnest; löschen und umbenennen die, auf der du zeichnest |
| Ebene anzeigen | Zeigt oder verbirgt sie. Eine verborgene Ebene bleibt in der Datei |
| Nach oben (Strg+]), Nach unten (Strg+[) | Ihr Platz unter den anderen. Die eigene des Bilds bleibt unten |
| Mit der unteren verbinden (Strg+E) | Ihre Punkte gehen in die Ebene darunter, und sie ist weg |
| Ebene darüber (Alt+]), Ebene darunter (Alt+[) | Die Ebene wählen, auf der du zeichnest |

In der Datei hat jede Ebene ihren Namen und ihre Zeilen, mit `.`, wo sie keinen Punkt hat. PETSCII-Bilder haben keine Ebenen.

### Fotos

**Bild > Bild oder Foto importieren…** nimmt ein PNG, JPG, GIF, BMP, WebP oder TGA oder ein Bild des C64 (siehe unten). Ein Foto öffnet
sich in einem Fenster: links das Foto, rechts, was der C64 zeigt. Jede Änderung ist sofort zu sehen.

![Ein Foto umwandeln](pictures/de/convert.png)

| Einstellung | Was sie tut |
|---|---|
| Modus | Multicolor, Hires, PETSCII, FLI, AFLI, IFLI oder Zeichen. FLI wählt für jede Zeile einen Hintergrund, den, dem die meisten ihrer Punkte am nächsten sind; IFLI macht sein erstes Bild als FLI, dann das zweite aus dem, was dem ersten fehlt, sodass beide zusammen am nächsten kommen; Zeichen wählen die gemeinsamen Farben, die zu den meisten Feldern passen. Sie werden am besten mit den Rastern von Bayer, die sich wiederholen: Floyd–Steinberg macht fast jedes Feld anders, und sie zusammenzufassen kostet mehr |
| Einpassen | **Bildschirm füllen** schneidet ab, was zu viel ist, **Ganzes Foto** setzt Schwarz darum, **Strecken** ändert seine Form. Die Punkte des C64 sind ein wenig schmaler als hoch (PAL); die IDE weiß das |
| Dithering | Mischt zwei Farben, wo der C64 keine dazwischen hat: geordnete Raster (2 x 2, 4 x 4, 8 x 8), Schachbrett, Floyd–Steinberg oder Atkinson. **Stärke des Ditherings** sagt, wie viel. Die Farben werden beurteilt, wie Licht sie mischt: Ein Raster aus zwei Farben wird nach der Farbe verglichen, die es aus der Ferne zeigt, so behalten helle und satte Teile eines Fotos ihre Farben. |
| Hintergrund | Aus dem Foto gewählt, oder der, den du wählst |
| Helligkeit, Kontrast, Sättigung | Bevor die Farben gewählt werden |

**Übernehmen** legt das Ergebnis ins Bild, als einen Schritt: Strg+Z holt das alte zurück. Danach ist es ein Bild wie jedes andere:
Zeichne darauf, um es aufzuräumen.

### In deinem Programm

Für ein Bild in `assets/title.picture.ron`:

```rust
assets::title::PICTURE.show();
```

Ein Bild in Multicolor oder Hires legt seine Punkte nach $E000 und seine Farben nach $C000, wie es `Picture` aus dem SDK tut, und setzt
den Rahmen. Die **Speicherbelegung** zeigt diese Orte. `show_at` nimmt einen anderen Ort (`VideoLayout`). Ein PETSCII-Bild steht auf
dem normalen Textbildschirm bei $0400. `print!` schreibt auch dorthin.

Ein Bild aus Zeichen ist Text, wie bei `Characters` aus dem SDK: Sein Zeichensatz kommt unter die Chips bei $D800, sein Bildschirm nach
$C000. `vic::set_mode(vic::Mode::Text)` und `Characters::start()` bringen den normalen Text zurück.

Ein FLI- oder AFLI-Bild ist `fx::Fli` aus dem SDK. `show()` legt seine 8 Bildschirme nach $C000 und seine Punkte nach $E000 und
startet eine Rastertabelle, die nur den Eintrag für FLI hat. Ein Programm mit einer eigenen Rastertabelle ruft stattdessen `place()`
auf und setzt `c64::fx::fli()` an den Anfang seiner Tabelle:

```rust
c64::main!(start, stack_top = 0xC000);

fn start() {
    assets::sunset::PICTURE.show();
    loop {}
}
```

### Andere Programme

| Datei | Import | Export |
|---|---|---|
| Koala Painter (`.koa`, `.kla`, 10003 Bytes) | ja | Multicolor |
| Advanced Art Studio (`.ocp`, 10018 Bytes) | ja | Multicolor |
| Art Studio (`.art`, 9009 Bytes) | ja | Hires |
| Doodle! (`.dd`, `.ddl`, 9218 Bytes) | ja | Hires |
| Amica Paint (`.ami`, gepackt) | ja | Multicolor |
| FLI Graph 2.2 (`.bml`, `.fli`, 17474 Bytes), die Datei, die `fx::Fli` aus dem SDK nimmt | ja | FLI |
| AFLI-editor 2.0 (`.afl`, 16386 Bytes), die `fx::Fli` auch nimmt | ja | AFLI |
| Bytes (`.bin`): Punkte, Farben des Bildschirms und in Multicolor das Farb-RAM und der Hintergrund, jedes in einer eigenen Datei. FLI: die 8 Bildschirme in einer Datei, das Farb-RAM und der Hintergrund jeder Zeile; IFLI: beide Bitmaps in einer Datei, die 16 Bildschirme beider Bilder in einer anderen. Zeichen: der Satz, der Bildschirm und das Farb-RAM, gefolgt vom Hintergrund und den gemeinsamen Farben | | alle außer PETSCII |
| PETSCII-Bytes (`.bin`, `.pet`, 2002 Bytes): Zeichen, Farben, Rahmen, Hintergrund | ja | PETSCII |
| PETSCII als Rust (`.rs`): die Codes und die Farben als Tabellen, für ein Programm des SDK | | PETSCII |
| Ein Programm für den C64 (`.prg`), das das Bild zeigt: LOAD und RUN, eine Taste beendet es | | alle |
| PNG, 320 x 200 Punkte, wie der C64 sie zeigt | als Foto | alle |

Die IDE erkennt ein Bild des C64 an seiner Länge (Amica Paint an seinem Namen, weil gepackte Dateien verschieden lang sind), also
funktioniert auch eine Datei mit einer dieser Längen und einem anderen Namen. **Bild > Exportieren…** fragt nach dem Format über den Typ
der Datei.

Das Programm, das das Bild zeigt, ist das eigene der IDE, in `c64/cc64-viewer` (MIT oder Apache-2.0, wie du willst): Es ist etwa 30 KB
groß, weil das Bild darin liegt, wie der Grafikchip es liest, ein IFLI-Bild etwa 46 KB. Sein FLI, AFLI und IFLI funktionieren auf C64
mit PAL und NTSC, auch auf den ersten mit NTSC (6567R56A): Das Programm findet heraus, auf welchem es läuft.

### Tasten im Bildeditor

| Tasten | Was |
|---|---|
| P, L, R, B, E, D, F, A | Stift, Linie, Rechteck, gefülltes Rechteck, Ellipse, gefüllte Ellipse, Füllen, Sprühdose |
| U, O, Umschalt+O, Umschalt+F | Kurve, Polygon, gefülltes Polygon, Verlauf füllen |
| K | Hintergrund der Zeilen (FLI) |
| I, S | Farbe aufnehmen, Rechteckauswahl |
| M, Umschalt+M, W | Spiegeln links und rechts, oben und unten; ohne Nähte |
| Umschalt+S | Die zweite Farbe schützen (Schablone) |
| H, V, T | Horizontal spiegeln, vertikal spiegeln, den Pinsel um 90° drehen |
| ], [ | Den Pinsel doppelt so groß, halb so groß |
| Umschalt+T | Text als Pinsel |
| Strg+Pfeiltasten, Strg+Umschalt+Pfeiltasten | Das Bild um einen Punkt, um ein Feld verschieben |
| Z | Lupe |
| Eingabe, Doppelklick | Ein Polygon beenden |
| Entf | Die Auswahl leeren, oder das Bild |
| Strg+Umschalt+F | Farben korrigieren |
| C, G | Farbkonflikte anzeigen, Gitter anzeigen |
| Strg+=, Strg+- | Größer, kleiner. Auch Strg und das Mausrad |
| Pfeiltasten, Leertaste | Die Markierung um einen Punkt bewegen; dort zeichnen, wie ein Klick |
| Esc | Den Pinsel fallen lassen oder aufhören, was gerade gezeichnet wird |
| Strg+X, Strg+C, Strg+V, Strg+A | Ausschneiden, kopieren, einen Pinsel einfügen, das ganze Bild nehmen |
| Umschalt+N, Strg+E | Neue Ebene, mit der unteren verbinden |
| Strg+], Strg+[, Alt+], Alt+[ | Die Ebene nach oben, nach unten; auf der darüber, darunter zeichnen |

## Musik

**Projekt > Neue Musik hinzufügen…** macht eine Song-Datei im Ordner `assets` (`music.song.ron`) und öffnet sie im Tracker. Eine neue
Datei hat ein kurzes Stück für drei Stimmen, drei Instrumente und einen Soundeffekt, damit **Musik > Stück abspielen** (Leertaste)
etwas zu spielen hat. Was du hörst, ist der eigene Player des C64, der auf einem emulierten 6502 mit reSID läuft: Dieselben Bytes
spielen in deinem Programm.

![Der Tracker](pictures/de/tracker.png)

Eine Datei enthält **Stücke**, **Patterns**, **Instrumente** und **Soundeffekte**. Ein Stück hat eine **Orderlist** für jede der drei
Stimmen des C64: die Patterns, die diese Stimme spielt, eines nach dem anderen. Ein Pattern ist eine Liste von **Zeilen**; im **Tempo**
des Stücks (Frames für jede Zeile, 6 sind in Europa 125 Zeilen in der Minute) geht der Player von Zeile zu Zeile. Jede Stimme spielt
ihre eigenen Patterns, so kann ein Bass ein Pattern wiederholen, während die Melodie weitergeht.

**Tempo des Players** in den Einstellungen des Songs ruft den Player 2- bis 8-mal in jedem Frame auf (Multispeed): Vibrato, Slides und
die Tabellen der Instrumente gehen so viel öfter einen Schritt, und das Tempo zählt Aufrufe, also ist Tempo 12 bei zweimal pro Frame so
schnell wie 6 bei einmal. Soundeffekte gehen weiter einmal pro Frame einen Schritt. Das `init` des Players stellt dafür den Timer von
CIA 1; das Programm, die `.sid` und die `.prg` behalten ihn.

**Zweiter SID** gibt dem Song drei Stimmen mehr, 4 bis 6, auf einem zweiten SID bei `$D420`, `$D500` oder `$DE00`, mit einem eigenen
Filter: Die Patterns bekommen sechs Spalten, jedes Stück sechs Orderlists, und ein Filterbefehl auf den Stimmen 4 bis 6 ändert den
Filter des zweiten SID. Viele C64 haben heute einen (SIDFX, ARM2SID, ein Ultimate). Wenn ein Song des Projekts einen zweiten SID hat,
startet die IDE VICE mit einem an derselben Adresse. Auf einem C64 ohne ihn sind die Adressen des zweiten SID nur wieder die des
ersten. Ihn auszuschalten nimmt die Stimmen 4 bis 6 weg; Strg+Z holt sie zurück.

Links sind das Stück, seine Orderlists und die Einstellungen des Songs; in der Mitte die Patterns, die die Stimmen an den gewählten
Stellen ihrer Orderlists spielen; rechts das Instrument und was der SID tut.

### Patterns

Eine Zeile hat drei Teile: `C-4 01 425` ist die Note C in Oktave 4 mit Instrument 01 und Befehl 4 mit dem Wert 25. `...` ist nichts,
`===` beendet die Note: Das Gate geht aus, und die Note klingt mit ihrem Release aus. `+++` schaltet das Gate ohne neue Note wieder ein:
Die Hüllkurve beginnt noch einmal, die Tonhöhe und die Tabellen des Instruments gehen weiter.

Klick in ein Pattern oder drück Tab, um von Stimme zu Stimme zu gehen. In der Spalte der Note sind die Tasten des PCs ein Klavier: Y bis
M sind die Oktave, die die Leiste zeigt, S, D, G, H, J die schwarzen Tasten dazwischen, und Q bis P mit 2, 3, 5, 6, 7, 9, 0 die Oktave
darüber. 1 beendet eine Note, Umschalt+1 schreibt `+++`. Die Note klingt, solange du die Taste hältst. In den anderen Spalten tippst du
hexadezimale Ziffern. Der Cursor geht um **Schritt** Zeilen weiter.

| Befehl | Was er mit dem Wert XY tut |
|---|---|
| 1, 2 | Slide nach oben, nach unten: XY mal 4 in jedem Frame |
| 3 | Tone Portamento: Die Note wird nicht neu gespielt, die Frequenz gleitet um XY mal 4 in jedem Frame zu ihr. 300: sofort, eine gebundene Note |
| 4 | Vibrato: X Frames hinauf und hinunter, Y tief |
| 5, 6 | Attack/Decay, Sustain/Release |
| 7 | Wellenform, bis zur nächsten Note |
| 8 | Pulsbreite: XY0 |
| 9 | Cutoff des Filters |
| A | Resonanz (X) und die Stimmen, die durch den Filter gehen (Y: 1, 2, 4 addiert) |
| B | Filter: 10 Tiefpass, 20 Bandpass, 40 Hochpass, addiert für eine Mischung |
| C | Lautstärke, 0 bis F |
| D | Die Wellen-, Puls- und Filtertabellen des Instruments XY beginnen, die es hat; die Note bleibt. Für einen Akkord oder einen Pulse-Sweep mitten in einer Note |
| E | Funktempo für alle Stimmen: Zeilen von X Frames und von Y Frames im Wechsel, ab dieser Zeile. E00: wieder die letzten |
| F | Tempo: Frames für jede Zeile. Mit 80 addiert nur für diese Stimme (F86: diese Stimme 6 Frames); F00: wieder Funktempo |

**Tempo und Groove.** Jede Stimme zählt ihre eigenen Zeilen, also gibt Befehl F mit 80 addiert einer Stimme ein eigenes Tempo. Das
**Tempo** eines Stücks kann auch ein **Groove** sein: mehrere Werte, die die Zeilen der Reihe nach nehmen, wie `4 4 6` (2 bis 8 Werte).
Funktempo (Befehl E) ist ein Groove aus zweien.

**Orderlists.** `00 01 +5 02 loop 0`: Pattern 00, dann 01, dann 02 fünf Halbtöne höher, dann wieder vom ersten Eintrag an. `-3` und `+0`
transponieren die Patterns danach, `end` lässt die Stimme aufhören. Ein Song hat bis zu 190 Patterns, `00` bis `BD`. Klick auf einen
Eintrag, um sein Pattern zu sehen; **Neues Pattern** setzt ein leeres dahinter, **Pattern aus der Orderlist nehmen** nimmt es weg.

### Instrumente

| Einstellung | Was sie tut |
|---|---|
| Attack, Decay, Sustain, Release | Die Hüllkurve, je 0 bis F: wie schnell eine Note beginnt, auf ihre Lautstärke fällt und ausklingt, wenn sie endet |
| Gate aus | Frames vor der nächsten Note, in denen das Gate aus ist, damit das Release zu hören ist |
| Hard Restart | In diesen Frames bekommt die Hüllkurve auch die Werte **Hard Restart** des Songs (meist 00 00), damit jede Note sauber beginnt. Ohne ihn können Noten auf einem echten SID stolpern |
| Erster Frame | Die Wellenform im ersten Frame jeder Note, bevor die Wellentabelle beginnt: 09 setzt den Oszillator mit dem Testbit zurück, damit jede Note gleich beginnt; FF behält die Wellenform mit dem Gate an; 00 ist nichts |
| Vibrato | Nach **Verzögerung** Frames geht die Tonhöhe hinauf und hinunter, **Geschwindigkeit** Frames in jede Richtung, **Tiefe** 0 bis F |
| Welle | Ein Schritt bei jedem Aufruf des Players: die Wellenform (11 Dreieck, 21 Sägezahn, 41 Puls, 81 Rauschen, mit dem Gate) und die Tonhöhe: `+0` die Note, `+12` eine Oktave höher, `=` wie zuvor, oder eine Note wie `C-7` für Schlagzeug. `..` behält die Wellenform. `wait 3 +12`: 3 Frames ohne Änderung, dann die Tonhöhe. `loop 1` geht zurück zu Schritt 1. Ein Arpeggio: `41 +0`, `41 +4`, `41 +7`, `loop 0` |
| Puls | `set 800` die Pulsbreite (000 bis FFF), `sweep +20 30` ändert sie 30 Frames lang, `loop 1` |
| Filter | `set low 80 F 1`: low, band, high, eine Mischung wie `low+high`, oder `off`; der Cutoff, die Resonanz und die Stimmen. `cutoff 60` nur der Cutoff. `sweep -2 40` |

**Musik > Neues Instrument aus der Bibliothek** fügt ein Instrument hinzu, das für eine Technik gemacht ist, auch mit einem Pattern, das
sie zeigt: den Bass mit Hard Restart, Akkorde als schnelle Arpeggios (Dur, Moll), das Lead mit Pulsbreite, den Filterbass, Schlagzeug
aus dem Rauschen und einer fallenden Tonhöhe (Kick, Snare), eine Flöte mit einem Vibrato, das wartet, und ein Lead, das gleitet. Der
Teil **Bibliothek** des Instruments sagt, was jedes tut und wer die Technik bekannt gemacht hat; **Anhören** spielt sein Pattern. Keines
davon kopiert einen Song.

Das Klavier unter den Patterns spielt das Instrument auf der Stimme des Cursors: vier Oktaven um die der PC-Tasten, auf jeder Taste die
Taste des PCs, die sie spielt, im Layout deiner Tastatur. Während ein Stück spielt, leuchten die Noten, die die Stimmen spielen, in
ihren Farben: Stimme 1 blau, 2 orange, 3 grün, und 4 bis 6 wie 1 bis 3. Ein MIDI-Keyboard funktioniert wie die Tasten des PCs:
**Musik > MIDI-Eingang**.

### Soundeffekte

**Soundeffekte** (über den Patterns, oder Musik > Neuer Soundeffekt) zeigt den Designer. Ein Effekt hat einen Schritt für jeden Frame:
seine Frequenz, seine Wellenform und seine Pulsbreite. Beginne mit einer der Vorlagen (Blip, Münze, Sprung, Laser, Schuss, Explosion,
Treffer, Power-up, Alarm, Motor, Teleport, Menüauswahl, Kick, Snare, Hi-Hat), zeichne dann die Frequenz mit der Maus und klick die
Wellenformen an und aus. **Abspielen** spielt ihn, wie dein Programm es tun wird. **Zufällig** (Musik > Zufälliger Soundeffekt) macht
einen neuen; **Abwandeln** (Strg+Umschalt+M) ändert den gezeigten ein wenig, jedes Mal anders: Drück es, bis dir gefällt, was du hörst,
Strg+Z geht zurück.

![Der Designer für Soundeffekte](pictures/de/effects.png)

Ein Effekt leiht sich seine **Stimme** von der Musik, solange er klingt, und gibt sie danach zurück. Einer, der klingt, wird nur von
einem Effekt mit derselben oder einer höheren **Priorität** unterbrochen.

### Was es kostet

Während etwas spielt, zeigt die rechte Seite die **Rasterzeit**: wie viele der 19.656 Takte eines Frames der Player braucht, im Schnitt
und höchstens; bei einem Tempo des Players über 1 die aller Aufrufe im Frame. Eine Rasterzeile hat 63 Takte. **Speicher** sagt, wie
viele Bytes der Player und der Song ab $A000 brauchen. Das Oszilloskop, die Lautstärke der Stimmen und die Register des SID zeigen, was
der SID tut, und die des zweiten SID darunter. Ein Klick auf den Namen einer Stimme schaltet sie stumm, Strg und ein Klick lässt nur sie
hören.

### In deinem Programm

Für eine Song-Datei `assets/music.song.ron`:

```rust
assets::music::TITLE.play();      // a tune: its name in the file
assets::music::COIN.play();       // a sound effect
c64::sound::stop_tune();
```

`SidTune` aus dem SDK legt den Player und den Song nach $A000, wenn das Stück beginnt, und ruft ihn 50-mal in der Sekunde auf, oder so
oft, wie **Tempo des Players** sagt: Die IDE gibt ihm eine SID-Datei, deren Stücke den Timer von CIA 1 stellen. Dein Programm muss
unter $A000 enden; die **Speicherbelegung** zeigt den Ort und sagt es, wenn nicht. Ein Soundeffekt startet den Player still, wenn kein
Stück spielt.

### Import und Export

**Musik > Song importieren…** liest einen Song von GoatTracker 2 (`.sng`), SID Factory II (`.sf2`, sein Standardtreiber 11) oder
CheeseCutter 2 (`.ct`) in die Song-Datei, die offen ist; er tritt an ihre Stelle, und Strg+Z holt die alte zurück. Was nicht oder nur
beinahe herüberkam, wird danach aufgelistet. **Musik > Song exportieren…** schreibt den Song als:

| Endung | Was |
|---|---|
| `.sid` | Eine PSID-Datei mit allen Stücken, die SID-Player auf dem PC und auf dem C64 spielen: Version 2NG, oder 3 mit einem zweiten SID |
| `.prg` | Ein Programm für den C64, das den Song von selbst spielt: Lade es und gib RUN ein |
| `.wav` | Der Klang des Stücks, das gezeigt wird, höchstens zehn Minuten, und er endet, wo es wieder beginnt |
| `.sng` | Ein Song für GoatTracker 2 |

**Musik > Songformate…** zeigt, was jedes Format kann und wie nahe die Songs, die probiert wurden, nach dem Import klingen:

| Format | Import | Export | SID-Player | Wie nahe |
|---|---|---|---|---|
| GoatTracker 2 | ja | ja | — | 99,4 % der 14 Beispiele von GoatTracker; hin und zurück 99,5 % |
| SID Factory II | Treiber 11 | — | jeder Treiber | 89,6 % von 53 Songs; 1 Song zu groß für unseren |
| CheeseCutter 2 | das Stück, das offen war | — | ja | 94,0 % von 14 Songs, auch die mit Multispeed |
| SID-Wizard | noch nicht | — | — | — |

„Wie nahe“ wird gemessen, indem ein Song eine Minute lang mit seinem eigenen Player und, importiert, mit unserem gespielt wird und die
Register des SID Frame für Frame verglichen werden: der Anteil der Frames, in denen eine Stimme dieselbe Note spielt, einen Frame
früher oder später erlaubt. Was sich unterscheidet: Unserer hat eine Tiefe des Vibratos für alle Noten; er slidet zwischen Zeilen, nicht
im ersten Frame einer Zeile (Importe machen die Slides ein wenig schneller, um das auszugleichen); Filter-Sweeps, die feiner sind als
unsere, Tempoprogramme von mehr als 8 Zeilen und Befehle, die unserer nicht hat (der Fret Slide von SID Factory II, das Detune von
CheeseCutter), werden weggelassen. Ein Song, dessen Instrumente mehr als 508 Schritte in ihren Wellentabellen brauchen, oder 254 in ihren
Puls- oder Filtertabellen, passt nicht und wird abgelehnt. GoatTracker hat einen SID und kein eigenes Multispeed: Der Export lässt die
Stimmen 4 bis 6 weg und sagt, welches Tempo du wählen sollst, wenn GoatTracker den Song packt.

### Der SID-Player

**Datei > SID-Datei öffnen…** spielt eine `.sid`-Datei sowie Songs von SID Factory II und CheeseCutter mit ihrem eigenen Player. Er
zeigt, was die Datei sagt (Name, Autor, Adressen, PAL oder NTSC, der SID), spielt jedes Stück und zeigt die Stimmen und Register wie der
Tracker. **Analysieren** listet die Techniken, die der Player in einem Stück benutzt (Hard Restart, Arpeggios, Puls- und Filter-Sweeps,
Vibrato, Slides, Samples), und auf welchen Stimmen; **Als WAV speichern** nimmt es auf. Eine `.sid`-Datei im Projekt öffnet sich auch
hier.

### Der Text dahinter

```
patterns: [
    [ // 00
        "E-4 01 ...",
        "... .. ...",
```

Jede Zeile ist eine Zeile, jeder Schritt einer Tabelle ein String. F7 zeigt den Text, Umschalt+F7 wieder den Tracker.

### Tasten im Tracker

| Tasten | Was |
|---|---|
| Leertaste, Umschalt+Leertaste | Das Stück abspielen, ab den gezeigten Patterns abspielen; noch einmal Leertaste oder Esc hält an |
| Rollen | Der Cursor folgt der Musik |
| Y bis M, Q bis P | Noten |
| 1 | Die Note beenden (`===`) |
| Umschalt+1 | Das Gate wieder an (`+++`) |
| 0 bis 9, A bis F | Instrument und Befehl |
| Pfeiltasten, Bild auf, Bild ab, Pos1, Ende | Bewegen; mit Umschalt Zeilen wählen |
| Tab, Umschalt+Tab | Nächste Stimme, vorige Stimme |
| Entf, Einfg, Umschalt+Entf | Leeren, eine Zeile einfügen, die Zeile löschen |
| Strg+Pfeil nach oben, Strg+Pfeil nach unten | Einen Halbton transponieren: die gewählten Zeilen oder das ganze Pattern |
| Strg+Umschalt+Pfeil nach oben, Strg+Umschalt+Pfeil nach unten | Eine Oktave transponieren |
| \*, / | Oktave höher, tiefer (auf dem Ziffernblock) |
| +, - | Nächstes Instrument, voriges Instrument |
| Strg+Bild ab, Strg+Bild auf | Die nächsten und vorigen Patterns der Stimmen |
| Strg+1, Strg+2, Strg+3 | Eine Stimme stumm schalten |
| Strg+Alt+1, Strg+Alt+2 | Tracker, Soundeffekte |
| Strg+Eingabe | Den Soundeffekt abspielen |
| Strg+X, Strg+C, Strg+V, Strg+A | Zeilen ausschneiden, kopieren, einfügen, das ganze Pattern wählen |

Noch nicht da: die Songs von SID-Wizard.

## Größe

Ein C64 hat wenig Speicher. **Größe** zeigt nach jedem Erstellen:

- wie viel Speicher das Programm und seine Variablen brauchen und wie viel frei ist. Lass die Maus auf dem Balken, um die Adressen zu
  sehen.
- welche Teile den meisten Platz brauchen, zum Beispiel dein eigener Code oder die Ausgabe von Zahlen.
- die größten Funktionen und Tabellen. Tipp in **Filter**, um eine zu finden.

**Speicherbelegung** zeigt alle 64 KB: dein Programm, seine Variablen und seinen Stack und die Orte, an die das SDK Grafik legt,
während das Programm läuft, die Größe nicht kennt. Wenn zwei Dinge denselben Ort brauchen, sagt sie es, und es steht in der
**Fehlerliste**. Ein Beispiel: Das SDK hat Platz für 32 Formen von Sprites auf einmal. Für ein Programm mit Menüs (`ui`) zeigt sie
das Bild des Schreibtischs oder des Terminals, die Sprites des Zeigers und wo Menüs und Boxen aufbewahren, was sie verdecken; der
Schreibtisch und das Terminal mit 80 Spalten zeichnen dort, wo `under_kernal!` Code ablegen würde.

![Die Speicherbelegung](pictures/de/memory.png)

## Deine Arbeit ist sicher

- Eine Datei mit einem Punkt ● in ihrem Reiter hat Änderungen, die nicht gespeichert sind. Erstellen speichert alle Dateien.
- Wenn die IDE oder der PC abstürzt, bietet die IDE an, ungespeicherte Änderungen zurückzuholen, wenn du das Projekt wieder öffnest.
- Wenn ein anderes Programm eine Datei ändert, die offen ist, lädt die IDE sie neu. Hast du sie auch geändert, fragt sie, welche sie
  behalten soll.
- Gelöschte Dateien kommen in den Papierkorb.

## Die Datei project.toml

```toml
format = 1

[target]
# "prg": a program. "d64": also a disk with it, which Run then starts.
output = ["prg"]
# true: a third smaller, but an error stops the program without saying why.
small = false

[vice]
# "pal" (Europe, 50 pictures per second) or "ntsc" (America, 60).
model = "pal"
# A RAM expansion in the cartridge port, for the SDK's expansion::find(): "reu" (128 to 16384 KB)
# or "georam" (64 to 4096 KB), and its size in KB. Without these lines: none.
# expansion = "reu"
# expansion-size = 512
```

`output` ist `"prg"` für ein Programm oder auch `"d64"` für eine Diskette damit, die Starten dann startet. `model` ist `"pal"`
(Europa, 50 Bilder in der Sekunde) oder `"ntsc"` (Amerika, 60). Der Name der Diskette und die Dateien darauf stehen in `Cargo.toml`,
mit Erklärungen. Projekte lassen sich auch ohne die IDE erstellen, mit `cargo c64 build` (`--small` für `small = true`).

`small` lässt die Texte von Fehlermeldungen weg und legt Code, der sich wiederholt, in Unterprogramme: Das Beispiel *game* braucht es,
um unter seine Musik bei `$A000` zu passen. Dafür hält ein Fehler das Programm an, ohne zu sagen, warum. Debug-Informationen
(`debug = 2` in `Cargo.toml`, für den Debugger) machen es nicht größer: Das kleine Erstellen schrumpft ein Programm mit ihnen so
weit wie eines ohne.

`expansion` gibt dem VICE, den Starten und Debuggen starten, eine Speichererweiterung: `"reu"`, die RAM Expansion Unit von Commodore,
die selbst kopiert, ein Byte in jedem Takt, oder `"georam"`, die eine Seite von 256 Bytes bei `$DE00` zeigt. `expansion-size` ist ihre
Größe in KB: 128, 256, 512, 1024, 2048, 4096, 8192 oder 16384 für eine REU, 64 bis 4096 für eine GeoRAM. Ohne `expansion` hat VICE
keine, was auch immer seine eigenen Einstellungen sagen. Ein Projekt mit einer Erweiterung hat `format = 2`: Ältere Versionen der IDE
kennen sie nicht. Im Menü von VICE steht dasselbe unter Settings > Cartridge.

Eine Diskette für Laufwerk 9, 10 oder 11 ist in `Cargo.toml` ein `[[package.metadata.c64.disks]]` mit ihrem `drive`; eine Datei kommt mit
`drive = 9` darauf. Der Build macht jede Diskette, und Starten und Debuggen legen jede in eine eigene 1541, mit deren genauer Emulation:
VICE behält eine solche Diskette so, wie sie beim Einlegen war, deshalb startet die IDE jedes Mal einen neuen VICE. Jeder Build
schreibt die Disketten neu nach `build`: Was ein Programm darauf gespeichert hat, eine Datenbank etwa, ist beim nächsten Start weg.
`RUN` in VICE startet das Programm noch einmal mit dem, was darauf ist.

## Hilfe

Wie in Visual Studio öffnet sich die Hilfe im Browser, in der Sprache der IDE.

- **Hilfe > Hilfe anzeigen** (Strg+F1): dieses Handbuch.
- **Hilfe > C64-Hardware-Referenz**: Speicher, der Prozessor, der VIC, der SID, die CIAs, Interrupts und ihre Zeiten; was die
  Beispiele benutzen.
- **Hilfe > SDK-Anleitung**: die eigene Dokumentation des SDK, eine Website auf Deutsch und Englisch: dein erstes Programm, die
  Maschine, Grafik, Joystick und Tastatur, Klang, Interrupts, Speicher, Disketten, Demo-Effekte und Fehler finden; die Beispiele mit
  ihren Bildern und Werkzeuge zum Ausprobieren (ein Sprite-Editor, die 16 Farben, die Hüllkurve des SID). Sie kam mit der IDE, aus
  dem Release des SDK, auf dem ihr SDK beruht (die Einrichtung nennt es).
- **Hilfe > SDK-Referenz**: jede Funktion, jeder Typ und jede Konstante des SDK, mit Erklärung und einem Beispiel: der API-Teil
  derselben Website, sofort. Ein SDK, das du in der Einrichtung gewählt hast, bringt seine eigene Website mit, wenn es aus dem
  Installer des SDK kam (sein Ordner `doc` neben `c64-rs`). Ein Klon des Repositorys des SDK hat keine: Dort zeigt **SDK-Anleitung**
  die der IDE, und **SDK-Referenz** wird mit rustdoc aus diesem SDK erstellt, auf Englisch. Beim ersten Mal dauert das einige
  Sekunden; Ausgabe zeigt, was geschieht. Der Compiler für den C64 hat kein rustdoc, also braucht das außerdem Rust für den PC, mit
  der Version, die das SDK in seiner `rust-toolchain.toml` nennt: Installier `rustup` (rustup.rs) und dann `rustup toolchain
  install` mit dieser Version. Die IDE liest das SDK nur; was sie erstellt, kommt nach `%LOCALAPPDATA%\clockcycle\reference`.
- **Hilfe > Kurse**: die [Lektionen](#lektionen), rechts.

## Menüs, Symbolleiste und Fenster

Alles, was die IDE kann, steht in ihren Menüs, mit der Tastenkombination daneben. Die Symbolleiste hat, was am meisten gebraucht wird;
lass die Maus auf einer Schaltfläche, um ihren Namen zu sehen.

![Das Menü Bearbeiten](pictures/de/menu.png)

| Menü | Was darin ist |
|---|---|
| **Datei** | Projekte, auch die letzten; speichern und schließen |
| **Bearbeiten** | Rückgängig, Zwischenablage, Suchen und Ersetzen, auch in allen Dateien, Lesezeichen und was beim Code hilft: zu einer Definition gehen, umbenennen, formatieren, Kommentare |
| **Ansicht** | Code oder Designer einer Datei mit Sprites, Karten, einem Bild oder Musik; holt ein Fenster zurück, das du mit × geschlossen hast, auch die Suchergebnisse und das Lesezeichenfenster; die Lektionen; rückwärts und vorwärts navigieren; die nächste und vorherige Stelle; Symbolleiste und Taktzyklen an und aus |
| **Projekt** | Neue Sprites, Karten, Bilder, Musik, Dateien und Ordner, die Einstellungen des Projekts, das SDK der Einrichtung für das Projekt |
| **Sprite** | Nur, während der Sprite-Editor vorne ist: alles für Sprites und ihre Einzelbilder |
| **Karte** | Nur, während der Karteneditor vorne ist: Zeichen, Kacheln, Karten, Objekte, Werkzeuge, Vorschau |
| **Bild** | Nur, während der Bildeditor vorne ist: Import, Export, Modi, Werkzeuge, Stiftspitzen, Spiegeln, Drehen, Verschieben, Text, Farben, eine Vorlage, Farbkonflikte |
| **Musik** | Nur, während der Tracker vorne ist: Abspielen, Patterns, Stücke, Instrumente, Soundeffekte, Stimmen, MIDI, Export |
| **Erstellen** | Erstellen ohne Starten, neu erstellen, bereinigen, die Übung einer Lektion prüfen, ein Erstellen abbrechen |
| **Debuggen** | Ein Programm mit und ohne Debugger starten, Schritte, Haltepunkte und die Fenster des Debuggers |
| **Extras** | Einrichtung mit der Sprache, die Rust-Hilfe neu starten, Claude verbinden, Optionen |
| **Fenster** | Die offenen Dateien |
| **Hilfe** | Dieses Handbuch, die Hardware des C64, die Referenz des SDK: im Browser; die Kurse |

Mit der Tastatur: Alt und der unterstrichene Buchstabe öffnen ein Menü, zum Beispiel Alt+D für **Datei**. Dann gehen die
unterstrichenen Buchstaben oder die Pfeiltasten weiter, die Eingabetaste wählt, und Esc schließt. Alt allein geht zur Menüleiste. Ein
Klick mit der rechten Taste auf eine Datei oder in den Editor öffnet ein Menü mit dem, was dort passt.

Tab erreicht jedes Fenster, auch die, die nur etwas zeigen, wie **Größe** oder **Ausgabe**; die Pfeiltasten scrollen sie dann. Listen,
Reiter und die Patterns des Trackers sagen einem Screenreader, was sie sind und was gewählt ist.

## Tasten

Die des Debuggers stehen in [seinem Kapitel](#der-debugger), die des Sprite-Editors in [seinem](#tasten-im-sprite-editor), die des
Karteneditors [dort](#tasten-im-karteneditor), die des Bildeditors [in seinem Kapitel](#tasten-im-bildeditor), die des Trackers [bei
der Musik](#tasten-im-tracker). Es sind die von Visual Studio. Strg+K, Strg+D heißt: eine nach der anderen.

| Tasten | Was |
|---|---|
| F5 | Alle speichern, erstellen und in VICE debuggen |
| Strg+F5 | Dasselbe ohne den Debugger |
| F9, Strg+F9, Strg+Umschalt+F9 | Haltepunkt in dieser Zeile an oder aus, ihn aus- und einschalten, alle löschen |
| Strg+Alt+P | Den Debugger an ein Programm anhängen, das schon läuft |
| Strg+Alt+U | Was den Debug-Informationen fehlt (Module) |
| Strg+Umschalt+B | Alle speichern und erstellen |
| Strg+Alt+F7 | Alle speichern und neu erstellen: Der übersetzte Code des Projekts geht vorher weg |
| Strg+Pause | Das Erstellen abbrechen |
| Strg+Umschalt+N, Strg+Umschalt+O | Neues Projekt, Projekt öffnen |
| Strg+Umschalt+A | Eine neue Datei hinzufügen |
| Strg+S, Strg+Umschalt+S | Diese Datei speichern, alle speichern |
| Strg+F4 | Die Datei schließen |
| Strg+Tab, Strg+Umschalt+Tab | Nächste Datei, vorherige Datei |
| Strg+Alt+L, Strg+Alt+O | Projekt-Explorer, Ausgabe |
| Strg+Z, Strg+Y | Rückgängig, wiederholen |
| Strg+F, Strg+H, Strg+G | Suchen, ersetzen in dieser Datei; zu einer Zeile gehen |
| Strg+Umschalt+F, Strg+Umschalt+H | In Dateien suchen, in Dateien ersetzen |
| Strg+-, Strg+Umschalt+- | Rückwärts navigieren, vorwärts navigieren; auch die Seitentasten der Maus |
| Strg+K, Strg+K | Ein Lesezeichen in dieser Zeile, oder keins |
| Strg+K, Strg+N und Strg+K, Strg+P | Nächstes Lesezeichen, vorheriges Lesezeichen |
| Strg+K, Strg+L | Alle Lesezeichen löschen |
| Strg+K, Strg+W | Lesezeichenfenster |
| Strg+Leertaste | Einen Namen vervollständigen |
| F12, Umschalt+F12 | Dorthin gehen, wo ein Name herkommt, zeigen, wo er benutzt wird |
| Strg+R, Strg+R | Umbenennen, in allen Dateien |
| Strg+. | Vorschläge für einen Fehler (Glühbirne) |
| Strg+K, Strg+D | Die Datei formatieren (mit rustfmt, das mit Rust von rustup.rs kommt; der Compiler für den C64 hat keins) |
| Strg+K, Strg+C und Strg+K, Strg+U | Die gewählten Zeilen zu Kommentaren machen, und das zurücknehmen |
| F7, Umschalt+F7 | Sprites, Karten, Bilder, Musik: den Text zeigen, den Editor zeigen. Markdown: den Text zeigen, die Seite zeigen |
| F8, Umschalt+F8 | Nächste und vorherige Zeile der Suchergebnisse, solange sie zu sehen sind; sonst nächster und vorheriger Fehler |
| F2, Entf | Im Projekt-Explorer: umbenennen, in den Papierkorb verschieben |
| Strg+F1 | Dieses Handbuch |

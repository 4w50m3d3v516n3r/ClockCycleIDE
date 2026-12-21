# Ein Laden auf zwei Laufwerken

Ein kleiner Laden mit seinen Artikeln und seinen Kunden, in einer Datenbank auf den Disketten zweier Laufwerke: die
Datensätze in Laufwerk 8, die Indizes in Laufwerk 9. Listen zeigen sie, Formulare legen sie an und ändern sie, und
dasselbe Programm läuft auf dem Schreibtisch oder im Terminal. Es setzt zusammen, was die anderen Beispiele dieser
Gruppe einzeln zeigen.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie eine Datenbank zwei Tabellen aufbewahrt, wie sie sich über zwei Laufwerke verteilt, wie
ein Projekt ein zweites Laufwerk bekommt, wie ein Programm für beide Gesichter geschrieben wird und was ein großes
Programm passend macht.

Der erste Start dauert mit einer 1541 etwa zwei Minuten: Die Datenbank wird auf beiden Disketten angelegt, und die
ersten Artikel und Kunden kommen hinein. Jedes Erstellen schreibt neue Disketten in den Ordner `build` des Projekts,
und F5 und Strg+F5 erstellen zuerst: Jeder Start beginnt also mit einer neuen Datenbank. Um das Programm mit der
Datenbank, die es hat, noch einmal zu starten, tippe `RUN` in VICE.

## Zwei Tabellen in einer Datenbank

```rust
data::table! {
    /// Somebody who buys here.
    struct Customer in "customers" {
        #[index] name: Text<20>,
        city: Text<14>,
    }
}
```

Ein zweites `data::table!` neben `Article` (siehe [Ein Lager in einer Datenbank](../stock/README.de.md)): Jede Tabelle
ist ein struct, und eine Datenbank bewahrt bis zu 8 davon auf. Jede hat ihre eigenen Datensätze und Indizes; `count`,
`all` und `add` wissen am Typ, welche Tabelle gemeint ist.

## Auf zwei Laufwerken

`Database::open_on(&[8, 9], name, memory)` verteilt eine Datenbank über die Disketten mehrerer Laufwerke. Die
Datensätze gehen abwechselnd auf die Laufwerke und die Indizes auf das letzte: Mit zwei Laufwerken liegen die
Datensätze in Laufwerk 8 und die Indizes in Laufwerk 9.

![Die zwei Laufwerke mit ihren Disketten, was auf jeder liegt, der Aufruf, der die Datenbank öffnet, der Weg einer Zeile durch beide Laufwerke und wie die IDE einem Projekt sein Laufwerk 9 gibt](pictures/de/drives.svg)

- **Doppelt so viel Platz**: Eine Diskette der 1541 hat 664 Blöcke. Zwei Disketten fassen doppelt so viele
  Datensätze.
- **Kaum schneller**: Der C64 spricht mit einem Laufwerk auf einmal, weil alle an einem Kabel hängen.
- **Die Disketten gehören zusammen**: Seite 0 der Datei in Laufwerk 9 sagt, zu welcher Datenbank sie gehört. Eine
  Diskette, die fehlt oder im falschen Laufwerk steckt, gibt `Error::WrongDisk`.
- **Dem Programm ist es egal**: Es fragt nach einer Liste oder einem Datensatz, und die Datenbank weiß, auf welcher
  Diskette er liegt.

## Ein zweites Laufwerk in der IDE

Die `Cargo.toml` des Projekts verlangt eine Diskette in Laufwerk 9:

```toml
[[package.metadata.c64.disks]]
drive = 9
```

Erstellen schreibt `shop.d64` für Laufwerk 8, mit dem Programm, und eine leere `shop-9.d64`. Debugging starten (F5) und
Starten ohne Debugging (Strg+F5) starten VICE mit einer 1541 als Laufwerk 9 und dieser Diskette darin. Solange ein
Projekt solche Disketten hat, beginnt jeder Start ein neues VICE: Einem, das schon läuft, wird kein Laufwerk
hinzugefügt. Die Laufwerke 9, 10 und 11 können eine haben; eine Diskette kann ihren eigenen `disk-name` und `disk-id`
haben.

Die Datenbank heißt „shop data“. Das Programm liegt auf der Diskette von Laufwerk 8 unter dem Namen des Projekts,
„shop“, und eine Datenbank namens „shop“ fände das Programm und gäbe `Error::NoDatabase`. Ein Name mit Leerzeichen kann
kein Programmname sein.

## Ein Programm, zwei Gesichter

Das Programm ist einmal geschrieben, für `ui::Screen`: das, was Schreibtisch und Terminal beide können. Eine Konstante
wählt, welches es öffnet:

![Die Liste der Artikel auf dem Schreibtisch und im Terminal, start(), das das Aussehen wählt, und eine Tabelle, was anders ist](pictures/de/looks.svg)

- `fn shop(ui: &mut impl Screen)`: Alles nach `start` bekommt das Aussehen als `ui` und ruft `ui.browse`, `ui.form`,
  `ui.confirm` und `ui.message` auf.
- `impl Screen` kostet nichts: Der Compiler macht den Code für das Aussehen, das benutzt wird, und nur der kommt ins
  Programm.
- `ui.memory()` gibt 1 KB für die Seiten der Datenbank. Auf dem Schreibtisch ist das der Textbildschirm, den niemand
  sieht: kostenlos. Im Terminal ist es 1 KB vom Speicher des Programms.
- Die Einträge haben Buchstaben als Tasten: S verkauft einen. Auf dem Schreibtisch wählt ein Buchstabe sofort. Im
  Terminal gehören Buchstaben der Befehlszeile: Man tippt `sell` und RETURN. Die Tastenleiste zeigt nur die Einträge mit
  einer Funktionstaste.

## Das Programm, Stück für Stück

```rust
const TERMINAL: bool = false;

fn start() {
    if TERMINAL { shop(&mut Terminal::open("Shop")) } else { shop(&mut Desk::open("Shop")) }
}
```

`true` macht daraus ein Terminal-Programm. Der andere Zweig bleibt aus dem Programm heraus.

```rust
fn shop(ui: &mut impl Screen) {
    let memory = ui.memory().expect("the first time");
    if work(ui, memory).is_err() {
        ui.message("The database", "doesn't work. Are there disks in drives 8 and 9?");
    }
}
```

`memory()` gibt sein Kilobyte einmal; `expect` hielte das Programm mit diesem Text an, wenn es zweimal gefragt würde.

```rust
let mut shop = Database::open_on(&[8, 9], "shop data", memory)?;
```

Die Datensätze in Laufwerk 8, die Indizes in Laufwerk 9.

```rust
let mut customers = false;
loop {
    let action = if customers { customer(ui, &mut shop)? } else { article(ui, &mut shop)? };
    match action {
        Action::Other => customers = !customers,
        Action::End => return shop.close(),
        _ => {}
    }
}
```

- Zwei Listen, eine auf einmal: `article` zeigt die Artikel, `customer` die Kunden. Jede tut, was ihre Menüs sagen,
  und gibt zurück, was sie nicht selbst tun kann.
- `Action::Other` ist „Customers“ in der Liste der Artikel und „Articles“ in der Liste der Kunden: Es schaltet um.

```rust
let old = match id {
    Some(id) => shop.get(id)?,
    None => None,
};
```

Der Datensatz in der dunklen Zeile, einmal gelesen für „Change“, „Sell“ und „Remove“.

```rust
(Action::Change, Some(id), Some(mut a)) => {
    if article_form(ui, "Change the article", &mut a) {
        shop.update(id, &a)?;
    }
}
```

- Das Formular ändert `a`, eine Kopie des Datensatzes. Erst nach OK schreibt `update` sie: „Cancel“ lässt den
  Datensatz, wie er war, was auch immer getippt wurde.
- `(Action::New, _, _)` beginnt mit einem leeren `Article` und legt ihn mit `add` an.

```rust
fn article_form(ui: &mut impl Screen, title: &str, a: &mut Article) -> bool {
    ui.form(title, &mut [
        ui::checked("Name", &mut a.name, |n| !n.is_empty(), "Every article needs a name."),
        ui::checked("In stock", &mut a.pieces, |n| *n <= 9999, "The shelf has room for 9999."),
        ui::field("Price", &mut a.price),
    ])
}
```

Ein Formular für die Felder eines Datensatzes: dasselbe für neue und geänderte Artikel, und für beide Gesichter.

## Speicher: was es passend macht

Zwei Tabellen, zwei Listen, Formulare und ein Aussehen sind ein großes Programm. Drei Dinge lassen es passen:

- `small = true` in `project.toml`: etwa ein Drittel kleiner. Ein Fehler hält das Programm dann ohne Meldung an.
- `debug = false` in `Cargo.toml`: Ohne Debug-Informationen findet das kleine Erstellen mehr zum Schrumpfen. Der
  Debugger zeigt keine Zeilen dieses Programms.
- `c64::main!(start, stack_reserve = 768)`: Das SDK hält 768 Bytes für den Stack frei statt 1 KB. Das Erstellen misst,
  dass der Stack höchstens etwa 500 Bytes tief wird, und lehnt eine zu kleine Reserve ab. Die Speicherkarte zeigt den
  Stack mit 768 Bytes.

```rust
c64::main!(start, stack_reserve = 768);
```

## Die Funktionen des SDK in diesem Beispiel

| Name | Was sie hier tut |
|---|---|
| `Database::open_on(&[8, 9], name, memory)` | eine Datenbank auf zwei Laufwerken |
| `ui::Screen`, `impl Screen` | was beide Gesichter können |
| `ui.memory()` | 1 KB für die Datenbank: auf dem Schreibtisch der Textbildschirm |
| `ui.browse(title, shop, list, menus, show)` | eine Liste von Datensätzen |
| `ui.form(title, fields)` | ein Formular, auf dem Schreibtisch oder im Terminal |
| `ui.confirm`, `ui.message`, `ui.window` | wie auf dem Schreibtisch und im Terminal |
| `Key::Char('s')` | ein Buchstabe als Taste eines Eintrags |
| `shop.get`, `shop.add`, `shop.update`, `shop.remove` | ein Datensatz |
| `c64::main!(start, stack_reserve = 768)` | weniger Platz für den Stack |

Im Editor zeigt die Maus über einem Namen seine Beschreibung, F12 springt hin.

## Probier das

- **Das Terminal**: `const TERMINAL: bool = true;`. Dann einen mit `sell` und RETURN verkaufen.
- **Drei Laufwerke**: `open_on(&[8, 9, 10], ...)` und ein zweites `[[package.metadata.c64.disks]]` mit `drive = 10`.
  Die Disketten müssen neu sein: Eine Datenbank, die für zwei Laufwerke angelegt wurde, sagt `Error::Drives`.
- **Einen Kunden finden**: ein Eintrag „Find ...“ mit einem Formular für einen Namen, und
  `shop.find(Customer::name, name)`.

# Ein Lager in einer Datenbank

Das Lager eines kleinen Ladens, aufbewahrt in einer Datenbank auf der Diskette in Laufwerk 8 und als Liste auf dem
Schreibtisch gezeigt. Die Cursortasten wählen einen Artikel; das Menü „Stock“ verkauft einen davon oder entfernt ihn.
Beim ersten Mal legt das Programm 16 Artikel in die Datenbank; danach findet es sie auf der Diskette.

![Was es zeigt](picture.png)

**Was du hier lernst:** wie ein Datensatz als `struct` beschrieben wird, wie eine Datenbank auf der Diskette liegt und
was sie im Speicher behält, wie `browse` eine Liste von Datensätzen zeigt und den gewählten zurückgibt und wie Fehler
der Diskette beim Programm ankommen.

Der Start dauert: Die Datenbank anzulegen und die Artikel hineinzulegen braucht mit einer 1541 etwa eine Minute, und
jede Zeile der Liste fast eine Sekunde. Eine vorhandene Datenbank zu öffnen dauert 3 Sekunden. Jedes Erstellen schreibt
eine neue Diskette in den Ordner `build` des Projekts, und F5 und Strg+F5 erstellen zuerst: Jeder Start beginnt also
mit einer neuen Datenbank. Um das Programm mit der Datenbank, die es hat, noch einmal zu starten, tippe `RUN` in VICE.

## Eine Tabelle ist ein struct

```rust
data::table! {
    /// An article on the shelf.
    struct Article in "articles" {
        #[index] name: Text<20>,
        pieces: u16,
        price: Money,
    }
}
```

- `data::table!` macht ein `struct Article` mit diesen Feldern und alles, was die Datenbank braucht, um es auf der
  Diskette aufzubewahren: Jeder `Article` ist ein **Datensatz** der Tabelle „articles“.
- Die Typen der Felder sind solche, die eine Datenbank aufbewahren kann: `Text<N>`, ganze Zahlen, `Money`, `Date`,
  `bool` und andere.
- `#[index]`: Die Datenbank hält die Namen geordnet, in einem **Index**. Das macht eine nach Namen sortierte Liste und
  die Suche nach einem Namen schnell. `#[unique]` würde außerdem jeden Namen nur einmal erlauben.

## Die Datenbank auf der Diskette

Die ganze Datenbank ist eine Datei auf der Diskette, vom Typ REL (relativ): eine Datei, deren Blöcke sich in beliebiger
Reihenfolge lesen lassen. Jeder Block davon ist eine **Seite** mit 254 Bytes:

![Das Verzeichnis der Diskette mit dem Programm und der Datenbank, die Seiten der Datei, wie ein Index einen Datensatz findet, der Speicher mit 12 Seiten und wie lange etwas dauert](pictures/de/disk.svg)

- **Der Katalog** kennt die Tabellen: wo sie anfangen und wie viele Datensätze sie haben. Es gibt ihn zweimal,
  abwechselnd geschrieben, damit einer immer ganz ist.
- **Das Journal** bekommt jede Änderung zuerst. `save()` schreibt es, meist einen einzigen Block: Ab dann kann nicht
  einmal ein Stromausfall die Änderung wegnehmen. Die Seiten selbst folgen später.
- **Ein Index** ist wie der am Ende eines Buchs: sortiert, mit der Seite, auf der jeder Name steht. Und weil der lang
  ist, hat er einen eigenen Index auf einer einzigen Seite. So liest eine Suche drei Blöcke von Hunderten.
- **`data::Memory::<12>`** ist Platz für 12 Seiten im C64. Was gelesen wurde, bleibt dort, solange Platz ist: Meist
  kommen nur die letzten ein, zwei Blöcke von der Diskette.

Das Programm liegt auf derselben Diskette, als Datei „stock“. Der Name der Datenbank, „stock data“, hat ein
Leerzeichen: Der Name eines Programms kann keins haben, also kommen sich die beiden nie in die Quere. Eine Datenbank
namens „stock“ fände das Programm und gäbe `Error::NoDatabase`.

## Eine Liste in einem Fenster

`desk.browse(title, &mut shop, list, MENUS, show)` zeigt eine Liste von Datensätzen im Fenster und wartet, bis jemand
aus den Menüs wählt. Es gibt zurück, was gewählt wurde, und die `Id` des Datensatzes in der dunklen Zeile:

![Die Liste auf dem Schreibtisch mit ihren 14 Zeilen und der dunklen, was row.text und row.value schreiben, und die Schleife des Programms](pictures/de/browse.svg)

- Die Cursortasten nach oben und unten bewegen die dunkle Zeile; ein Klick wählt eine Zeile. Weiter draußen rückt die
  Liste, und ein Datensatz mehr wird gelesen.
- Die Menüs öffnen sich mit RETURN oder `←` (Cursor nach unten ist für die Liste), oder die Taste eines Eintrags wählt
  ihn gleich.
- Das Bild bewahrt die Zeilen auf: Im Speicher sind nur ihre `Id`s und zwei Stellen in der Liste. Eine Liste mit
  tausend Artikeln kostet also nicht mehr Speicher als eine mit 14.
- `browse` endet, wenn etwas gewählt ist. Das Programm tut es und ruft `browse` wieder auf, mit einer neuen Liste, die
  die Änderung zeigt.

## Das Programm, Stück für Stück

```rust
const FIRST: [(&str, u16, i32); 16] = [
    ("Commodore 64", 12, 59900),
    ("Disk drive 1541-II", 4, 34900),
```

Die ersten Artikel: Name, Stück, Preis in Cent. Sie kommen einmal in die Datenbank, wenn sie neu ist.

```rust
const MENUS: &[Menu<Action>] = &[Menu::new("Stock", &[
    Entry::new("Sell one", Key::F(1), Action::Sell),
    Entry::new("Remove", Key::F(5), Action::Remove),
    Entry::new("End", Key::F(7), Action::End),
])];
```

Ein Menü mit drei Einträgen, wie in [Ein Schreibtisch mit Menüs](../desk/README.de.md).

```rust
fn start() {
    let mut desk = Desk::open("Shop");
    if work(&mut desk).is_err() {
        desk.message("The database", "doesn't work. Is there a disk in drive 8?");
    }
}
```

- `work` tut alles mit der Datenbank. Jeder Schritt, der schiefgehen kann, gibt ein `Result`, und `?` reicht ein `Err`
  sofort weiter: `start` muss nur am Ende hinschauen.
- `is_err()`: Was schiefging, wird hier nicht gezeigt. `data::Error` kann es sagen: `NoDatabase`, `Disk` mit dem, was
  das Laufwerk sagt, `WrongDisk` und mehr.

```rust
let mut memory = data::Memory::<12>::new();
let mut shop = Database::open("stock data", &mut memory)?;
```

- 12 Seiten, 3 KB. Die Datenbank leiht sie sich, bis sie geschlossen wird.
- `Database::open` öffnet die Datenbank auf der Diskette in Laufwerk 8 oder legt eine neue an: Das dauert 27 Sekunden.

```rust
if shop.count::<Article>()? == 0 {
    desk.window("Putting the first articles in ...");
    for (name, pieces, cents) in FIRST {
        shop.add(&Article { name: name.into(), pieces, price: Money::new(cents) })?;
    }
    shop.save()?;
}
```

- `count` liest nichts: Der Katalog weiß, wie viele Datensätze eine Tabelle hat.
- Ein Fenster mit nur einem Titel sagt den Leuten, was passiert, während sie warten.
- `name.into()`: Aus einem `&str` wird ein `Text<20>`; ein längerer Name würde abgeschnitten.
- `save()`: Ab hier sind die Artikel sicher auf der Diskette.

```rust
let list = shop.all(Article::name);
let (action, id) = desk.browse("Articles", &mut shop, list, MENUS, |article, row| {
    row.text(0, &article.name);
    row.value(170, &article.pieces);
    row.value(220, &article.price);
})?;
```

- `shop.all(Article::name)`: alle Artikel, sortiert nach dem Feld mit dem Index. Noch ist nichts gelesen.
- Die Closure bekommt jeden Datensatz und seine `row` und schreibt, was man sieht: `text` ab dem Anfang der Zeile,
  `value` ein Feld, wie es sich zeigt (19.90 für `Money`), 170 und 220 Punkte weiter.

```rust
(Action::Sell, Some(id)) => {
    if let Some(mut article) = shop.get(id)? {
        if article.pieces == 0 {
            desk.message("Sold out", "There is none left of it.");
        } else {
            article.pieces -= 1;
            shop.update(id, &article)?;
        }
    }
}
```

- `Some(id)`: der Datensatz der dunklen Zeile. Bei einer leeren Liste ist es `None`, und der letzte Zweig, `_ => {}`,
  tut nichts.
- `shop.get(id)` liest den Datensatz; `None`, wenn er nicht mehr da ist.
- `shop.update(id, &article)` schreibt ihn geändert zurück. Die `Id` bleibt dieselbe.

```rust
(Action::Remove, Some(id)) => {
    if desk.confirm("Remove", "Away with this article?", "Remove") {
        shop.remove(id)?;
    }
}
(Action::End, _) => return shop.close(),
```

- `remove` nimmt den Datensatz und seine Einträge im Index weg. Die Datei wird nicht kleiner: Der Platz wartet auf
  neue Datensätze.
- `close()` bringt alle Änderungen aus dem Journal an ihren Platz und gibt das `Result` davon an `start`.

## Die Funktionen des SDK in diesem Beispiel

| Name | Was sie hier tut |
|---|---|
| `data::table!` | macht `Article` zu einem Datensatz der Tabelle „articles“ |
| `data::Memory::<N>::new()` | Platz für N Seiten zu 256 Bytes |
| `Database::open(name, &mut memory)` | öffnet die Datenbank in Laufwerk 8 oder legt sie an |
| `shop.count::<T>()` | wie viele Datensätze die Tabelle hat |
| `shop.add(&record)` | ein neuer Datensatz |
| `shop.save()` | macht die Änderungen auf der Diskette sicher |
| `shop.all(T::field)` | alle Datensätze, sortiert nach einem Feld mit Index |
| `desk.browse(title, &mut shop, list, menus, show)` | die Liste im Fenster; gibt die Aktion und die `Id` der dunklen Zeile |
| `row.text(x, text)`, `row.value(x, &field)` | was eine Zeile zeigt |
| `shop.get(id)`, `shop.update(id, &record)`, `shop.remove(id)` | einen Datensatz lesen, ändern, entfernen |
| `shop.close()` | alles an seinen Platz, und die Datei geschlossen |

Im Editor zeigt die Maus über einem Namen seine Beschreibung, F12 springt hin.

## Speicher

Ein Schreibtisch und eine Datenbank zusammen sind groß: Dieses Programm passt nur mit `small = true` in `project.toml`,
das es etwa ein Drittel kleiner macht. Der Preis: Ein Fehler hält das Programm an, ohne Meldung.

| Adresse | Was |
|---|---|
| `$0801`–etwa `$A700` | das Programm und seine Variablen |
| ab `$D000` abwärts | der Stack, mit den 3 KB von `memory`: Eine lokale Variable von `work` liegt dort |
| `$D000`–`$DFFF` | die Farben des Schreibtischs und das, was ein offenes Menü verdeckt |
| `$E000`–`$FF3F` | die Punkte des Schreibtischs |

## Probier das

- **Einen einkaufen**: ein Eintrag „Buy one“ mit `Key::F(3)`, der `pieces` um 1 erhöht.
- **Ein neuer Artikel**: ein Formular wie in [Ein Formular](../form/README.de.md) und `shop.add` mit dem, was getippt
  wurde.
- **Eine andere Reihenfolge**: `pieces` auch ein `#[index]` geben und mit `shop.all(Article::pieces)` auflisten. Gib
  der Tabelle dabei einen neuen Namen, `in "goods"`: Die auf der Diskette wurde mit anderen Feldern angelegt, und die
  Datenbank würde `Error::OtherFields` sagen.
- **Schneller**: `data::Memory::<16>` statt 12. Was kostet das an Speicher?

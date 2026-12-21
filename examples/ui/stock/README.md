# Stock in a database

The stock of a small shop, kept in a database on the disk in drive 8 and shown as a list on the desk. The cursor keys
choose an article; the menu "Stock" sells one of it or removes it. The first time, the program puts 16 articles into
the database; after that it finds them on the disk.

![What it shows](picture.png)

**What you learn here:** how a record is described as a `struct`, how a database lies on the disk and what it keeps in
memory, how `browse` shows a list of records and gives back the one that was chosen, and how errors of the disk reach
the program.

Starting takes a while: making the database and putting the articles in takes about a minute on a 1541, and each row
of the list nearly a second. Opening a database that is there takes 3 seconds. Each Build writes a new disk into the
project's `build` folder, and F5 and Ctrl+F5 build first: so each start begins with a new database. To start the program again
with the database it has, type `RUN` in VICE.

## A table is a struct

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

- `data::table!` makes a `struct Article` with these fields, and everything the database needs to keep it on the
  disk: each `Article` is a **record** of the table "articles".
- The fields' types are those that a database can keep: `Text<N>`, whole numbers, `Money`, `Date`, `bool` and others.
- `#[index]`: the database keeps the names in order, in an **index**. That makes a list sorted by name, and a search
  for a name, fast. `#[unique]` would also allow each name only once.

## The database on the disk

The whole database is one file on the disk, of the type REL (relative): a file whose blocks can be read in any order.
Each block of it is a **page** of 254 bytes:

![The disk's directory with the program and the database, the file's pages, how an index finds a record, the memory of 12 pages, and how long things take](pictures/disk.svg)

- **The catalogue** knows the tables: where they begin and how many records they have. It is there twice and written
  in turns, so one is always whole.
- **The journal** gets each change first. `save()` writes it, mostly a single block: from then on not even a power
  cut can take the change away. The pages themselves follow later.
- **An index** is like the one at the end of a book: sorted, with the page where each name is. And because that is
  long, it has an index of its own on a single page. So a search reads three blocks of hundreds.
- **`data::Memory::<12>`** is room for 12 pages in the C64. What was read stays there as long as there is room: mostly
  only the last one or two blocks come from the disk.

The program is on the same disk as the file "stock". The database's name "stock data" has a space: a program's name
can't have one, so the two never meet. A database named "stock" would find the program and give `Error::NoDatabase`.

## A list in a window

`desk.browse(title, &mut shop, list, MENUS, show)` shows a list of records in the window and waits until somebody
chooses from the menus. It gives back what was chosen, and the `Id` of the record in the dark row:

![The list on the desk with its 14 rows and the dark one, what row.text and row.value write, and the program's loop](pictures/browse.svg)

- The cursor keys up and down move the dark row; a click chooses a row. Further on, the list moves, and one more
  record is read.
- The menus open with RETURN or `←` (cursor down is for the list), or an entry's key chooses at once.
- The picture keeps the rows: in memory are only their `Id`s, and two places in the list. So a list of a thousand
  articles costs no more memory than one of 14.
- `browse` ends when something is chosen. The program does it and calls `browse` again, with a new list that shows the
  change.

## The program, piece by piece

```rust
const FIRST: [(&str, u16, i32); 16] = [
    ("Commodore 64", 12, 59900),
    ("Disk drive 1541-II", 4, 34900),
```

The first articles: name, pieces, price in cents. They go into the database once, when it is new.

```rust
const MENUS: &[Menu<Action>] = &[Menu::new("Stock", &[
    Entry::new("Sell one", Key::F(1), Action::Sell),
    Entry::new("Remove", Key::F(5), Action::Remove),
    Entry::new("End", Key::F(7), Action::End),
])];
```

One menu with three entries, as in [A desk with menus](../desk/README.md).

```rust
fn start() {
    let mut desk = Desk::open("Shop");
    if work(&mut desk).is_err() {
        desk.message("The database", "doesn't work. Is there a disk in drive 8?");
    }
}
```

- `work` does everything with the database. Each step that can fail gives a `Result`, and `?` hands an `Err` on at
  once: `start` only has to look at the end.
- `is_err()`: what went wrong isn't shown here. `data::Error` can say it: `NoDatabase`, `Disk` with what the drive
  says, `WrongDisk`, and more.

```rust
let mut memory = data::Memory::<12>::new();
let mut shop = Database::open("stock data", &mut memory)?;
```

- 12 pages, 3 KB. The database borrows them until it is closed.
- `Database::open` opens the database on the disk in drive 8, or makes a new one: that takes 27 seconds.

```rust
if shop.count::<Article>()? == 0 {
    desk.window("Putting the first articles in ...");
    for (name, pieces, cents) in FIRST {
        shop.add(&Article { name: name.into(), pieces, price: Money::new(cents) })?;
    }
    shop.save()?;
}
```

- `count` reads nothing: the catalogue knows how many records a table has.
- A window with only a title tells people what is going on while they wait.
- `name.into()`: a `&str` becomes a `Text<20>`; a longer name would be cut off.
- `save()`: from here on the articles are safe on the disk.

```rust
let list = shop.all(Article::name);
let (action, id) = desk.browse("Articles", &mut shop, list, MENUS, |article, row| {
    row.text(0, &article.name);
    row.value(170, &article.pieces);
    row.value(220, &article.price);
})?;
```

- `shop.all(Article::name)`: all articles, sorted by the field with the index. Nothing is read yet.
- The closure gets each record and its `row`, and writes what people see: `text` from the row's beginning, `value` a
  field as it shows itself (19.90 for `Money`), 170 and 220 dots further.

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

- `Some(id)`: the dark row's record. With an empty list it is `None`, and the last arm, `_ => {}`, does nothing.
- `shop.get(id)` reads the record; `None` if it isn't there any more.
- `shop.update(id, &article)` writes it back changed. The `Id` stays the same.

```rust
(Action::Remove, Some(id)) => {
    if desk.confirm("Remove", "Away with this article?", "Remove") {
        shop.remove(id)?;
    }
}
(Action::End, _) => return shop.close(),
```

- `remove` takes the record and its entries in the index away. The file doesn't get smaller: the room waits for new
  records.
- `close()` brings all changes from the journal to their places, and gives the `Result` of that to `start`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `data::table!` | makes `Article` a record of the table "articles" |
| `data::Memory::<N>::new()` | room for N pages of 256 bytes |
| `Database::open(name, &mut memory)` | opens the database in drive 8, or makes it |
| `shop.count::<T>()` | how many records the table has |
| `shop.add(&record)` | a new record |
| `shop.save()` | makes the changes safe on the disk |
| `shop.all(T::field)` | all records, sorted by a field with an index |
| `desk.browse(title, &mut shop, list, menus, show)` | the list in the window; gives the action and the dark row's `Id` |
| `row.text(x, text)`, `row.value(x, &field)` | what a row shows |
| `shop.get(id)`, `shop.update(id, &record)`, `shop.remove(id)` | read, change, remove one record |
| `shop.close()` | everything to its place, and the file closed |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

A desk and a database together are big: this program fits only with `small = true` in `project.toml`, which makes
it about a third smaller. The price: an error stops the program without a message.

| Address | What |
|---|---|
| `$0801`–about `$A700` | the program and its variables |
| down from `$D000` | the stack, with the 3 KB of `memory`: a local variable of `work` lies there |
| `$D000`–`$DFFF` | the desk's colours, and what an open menu covers |
| `$E000`–`$FF3F` | the desk's dots |

## Try this

- **Buy one**: an entry "Buy one" with `Key::F(3)` that adds 1 to `pieces`.
- **A new article**: a form as in [A form](../form/README.md), and `shop.add` with what was typed.
- **Another order**: give `pieces` an `#[index]` too, and list with `shop.all(Article::pieces)`. Give the table a new
  name as well, `in "goods"`: the one on the disk was made with other fields, and the database would say
  `Error::OtherFields`.
- **Faster**: `data::Memory::<16>` instead of 12. What does it cost in memory?

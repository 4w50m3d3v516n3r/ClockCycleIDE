# A shop on two drives

A small shop with its articles and its customers, in one database on the disks of two drives: the records in drive 8,
the indexes in drive 9. Lists show them, forms add and change them, and the same program runs on the desk or in the
terminal. It puts together what the other examples of this group show one at a time.

![What it shows](picture.png)

**What you learn here:** how one database keeps two tables, how it is spread over two drives, how a project gets a
second drive, how one program is written for both looks, and what makes a big program fit.

The first start takes about two minutes on a 1541: the database is made on both disks, and the first articles and
customers go in. Each Build writes new disks into the project's `build` folder, and F5 and Ctrl+F5 build first: so
each start begins with a new database. To start the program again with the database it has, type `RUN` in VICE.

## Two tables in one database

```rust
data::table! {
    /// Somebody who buys here.
    struct Customer in "customers" {
        #[index] name: Text<20>,
        city: Text<14>,
    }
}
```

A second `data::table!` beside `Article` (see [Stock in a database](../stock/README.md)): each table is a struct, and
one database keeps up to 8 of them. Each has its own records and indexes; `count`, `all` and `add` know by the type
which table is meant.

## On two drives

`Database::open_on(&[8, 9], name, memory)` spreads one database over the disks of several drives. The records go to
the drives in turns and the indexes to the last one: with two drives, the records are in drive 8 and the indexes in
drive 9.

![The two drives with their disks, what is on each, the call that opens the database, a row's way through both drives, and how the IDE gives a project its drive 9](pictures/drives.svg)

- **Twice the room**: a 1541 disk has 664 blocks. Two disks hold twice as many records.
- **Hardly faster**: the C64 talks to one drive at a time, because they all hang on one cable.
- **The disks belong together**: page 0 of the file in drive 9 says to which database it belongs. A disk that is
  missing, or in the wrong drive, gives `Error::WrongDisk`.
- **The program doesn't care**: it asks for a list or a record, and the database knows on which disk it is.

## A second drive in the IDE

The project's `Cargo.toml` asks for a disk in drive 9:

```toml
[[package.metadata.c64.disks]]
drive = 9
```

Build writes `shop.d64` for drive 8, with the program, and an empty `shop-9.d64`. Start Debugging (F5) and Start
Without Debugging (Ctrl+F5) start VICE with a 1541 as drive 9 and that disk in it. While a project has such disks,
each start begins a new VICE: one that is already running doesn't get a drive added. Drives 9, 10 and 11 can have one; a disk can have its own `disk-name` and `disk-id`.

The database is called "shop data". The program is on drive 8's disk under the project's name, "shop", and a database
named "shop" would find the program and give `Error::NoDatabase`. A name with a space can't be a program's.

## One program, two looks

The program is written once, for `ui::Screen`: what the desk and the terminal both can do. A constant chooses which
one it opens:

![The list of articles on the desk and in the terminal, start() choosing the look, and a table of what is different](pictures/looks.svg)

- `fn shop(ui: &mut impl Screen)`: everything after `start` takes the look as `ui`, and calls `ui.browse`,
  `ui.form`, `ui.confirm` and `ui.message`.
- `impl Screen` costs nothing: the compiler makes the code for the look that is used, and only that one goes into the
  program.
- `ui.memory()` gives 1 KB for the database's pages. On the desk that is the text screen, which nobody sees: free. In
  the terminal it is 1 KB of the program's memory.
- The entries have letters as keys: S sells one. On the desk a letter chooses at once. In the terminal letters belong
  to the command line: people type `sell` and RETURN. The key bar shows only the entries with a function key.

## The program, piece by piece

```rust
const TERMINAL: bool = false;

fn start() {
    if TERMINAL { shop(&mut Terminal::open("Shop")) } else { shop(&mut Desk::open("Shop")) }
}
```

`true` makes it a terminal program. The other branch is left out of the program.

```rust
fn shop(ui: &mut impl Screen) {
    let memory = ui.memory().expect("the first time");
    if work(ui, memory).is_err() {
        ui.message("The database", "doesn't work. Are there disks in drives 8 and 9?");
    }
}
```

`memory()` gives its kilobyte once; `expect` stops the program with this text if it were asked twice.

```rust
let mut shop = Database::open_on(&[8, 9], "shop data", memory)?;
```

The records in drive 8, the indexes in drive 9.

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

- Two lists, one at a time: `article` shows the articles, `customer` the customers. Each does what its menus say,
  and gives back what it can't do itself.
- `Action::Other` is "Customers" in the list of articles, and "Articles" in the list of customers: it switches.

```rust
let old = match id {
    Some(id) => shop.get(id)?,
    None => None,
};
```

The record in the dark row, read once for "Change", "Sell" and "Remove".

```rust
(Action::Change, Some(id), Some(mut a)) => {
    if article_form(ui, "Change the article", &mut a) {
        shop.update(id, &a)?;
    }
}
```

- The form changes `a`, a copy of the record. Only after OK does `update` write it: "Cancel" leaves the record as it
  was, whatever was typed.
- `(Action::New, _, _)` starts with an empty `Article` and `add`s it.

```rust
fn article_form(ui: &mut impl Screen, title: &str, a: &mut Article) -> bool {
    ui.form(title, &mut [
        ui::checked("Name", &mut a.name, |n| !n.is_empty(), "Every article needs a name."),
        ui::checked("In stock", &mut a.pieces, |n| *n <= 9999, "The shelf has room for 9999."),
        ui::field("Price", &mut a.price),
    ])
}
```

A form for the fields of a record: the same for new and changed articles, and for both looks.

## Memory: what makes it fit

Two tables, two lists, forms and a look are a big program. Three things make it fit:

- `small = true` in `project.toml`: about a third smaller. An error then stops the program without a message.
- `debug = false` in `Cargo.toml`: without debug information the small build finds more to shrink. The debugger
  shows no lines of this program.
- `c64::main!(start, stack_reserve = 768)`: the SDK keeps 768 bytes for the stack instead of 1 KB. The build measures
  that the stack gets at most about 500 bytes deep, and refuses a reserve that is too small. The memory map shows the
  stack with 768 bytes.

```rust
c64::main!(start, stack_reserve = 768);
```

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `Database::open_on(&[8, 9], name, memory)` | one database on two drives |
| `ui::Screen`, `impl Screen` | what both looks can do |
| `ui.memory()` | 1 KB for the database: the text screen on the desk |
| `ui.browse(title, shop, list, menus, show)` | a list of records |
| `ui.form(title, fields)` | a form, on the desk or in the terminal |
| `ui.confirm`, `ui.message`, `ui.window` | as on the desk and in the terminal |
| `Key::Char('s')` | a letter as an entry's key |
| `shop.get`, `shop.add`, `shop.update`, `shop.remove` | one record |
| `c64::main!(start, stack_reserve = 768)` | less room for the stack |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Try this

- **The terminal**: `const TERMINAL: bool = true;`. Then sell one with `sell` and RETURN.
- **Three drives**: `open_on(&[8, 9, 10], ...)` and a second `[[package.metadata.c64.disks]]` with `drive = 10`. The
  disks must be new: a database made for two drives says `Error::Drives`.
- **Find a customer**: an entry "Find ..." with a form for a name, and `shop.find(Customer::name, name)`.

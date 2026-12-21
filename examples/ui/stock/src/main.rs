//! The stock of a small shop as a list on the desk: the cursor keys choose an article, the menu says what happens to
//! it. The first time, the program puts some articles into a database on the disk in drive 8.
//!
//! A database and the desk together are big: this one fits with `small = true` in `project.toml`, with 8 KB left.
//! README.md shows how the list and the database work together.

#![no_std]
#![no_main]

use c64::prelude::*;
use c64::ui::{Desk, Entry, Menu};

c64::main!(start);

// A table of the database: each record an article. `#[index]`: the database keeps the names in order, for the list.
data::table! {
    /// An article on the shelf.
    struct Article in "articles" {
        #[index] name: Text<20>,
        pieces: u16,
        price: Money,
    }
}

/// Name, pieces, price in cents.
const FIRST: [(&str, u16, i32); 16] = [
    ("Commodore 64", 12, 59900),
    ("Disk drive 1541-II", 4, 34900),
    ("Datasette 1530", 9, 7900),
    ("Joystick", 25, 2990),
    ("Mouse 1351", 6, 6900),
    ("Monitor 1084S", 3, 49900),
    ("Printer MPS 803", 2, 39900),
    ("Disks, 10 pieces", 40, 1990),
    ("Modem 1660", 5, 9900),
    ("Final Cartridge", 7, 8900),
    ("Reset button", 30, 490),
    ("Paddles", 8, 1990),
    ("Light pen", 4, 4900),
    ("Power supply", 15, 3900),
    ("User manual", 20, 1490),
    ("Programmer's guide", 6, 2990),
];

/// What somebody can do with the article in the dark row.
#[derive(Clone, Copy)]
enum Action {
    Sell,
    Remove,
    End,
}

const MENUS: &[Menu<Action>] = &[Menu::new("Stock", &[
    Entry::new("Sell one", Key::F(1), Action::Sell),
    Entry::new("Remove", Key::F(5), Action::Remove),
    Entry::new("End", Key::F(7), Action::End),
])];

fn start() {
    let mut desk = Desk::open("Shop");
    if work(&mut desk).is_err() {
        desk.message("The database", "doesn't work. Is there a disk in drive 8?");
    }
}

/// Everything that can go wrong with the disk gives an `Err`, and `?` passes it on to `start`.
fn work(desk: &mut Desk) -> Result<(), data::Error> {
    // 12 blocks of 256 bytes, for the parts of the database that are read from the disk.
    let mut memory = data::Memory::<12>::new();
    // A file of this name on the disk. With a space it can't be the name of a program, which is on the same disk.
    let mut shop = Database::open("stock data", &mut memory)?;
    // A new disk: the first articles go in.
    if shop.count::<Article>()? == 0 {
        desk.window("Putting the first articles in ...");
        for (name, pieces, cents) in FIRST {
            shop.add(&Article { name: name.into(), pieces, price: Money::new(cents) })?;
        }
        shop.save()?;
    }
    loop {
        // All articles, in the order of their names.
        let list = shop.all(Article::name);
        // The list in a window. It ends when somebody chooses from the menu: what, and which record was dark.
        let (action, id) = desk.browse("Articles", &mut shop, list, MENUS, |article, row| {
            // A row: the name, and two values from 170 and 220 dots to the right of the row's beginning.
            row.text(0, &article.name);
            row.value(170, &article.pieces);
            row.value(220, &article.price);
        })?;
        match (action, id) {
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
            (Action::Remove, Some(id)) => {
                if desk.confirm("Remove", "Away with this article?", "Remove") {
                    shop.remove(id)?;
                }
            }
            // Closes the database: what is changed is on the disk now.
            (Action::End, _) => return shop.close(),
            // `None`: the list is empty, nothing to sell or remove.
            _ => {}
        }
    }
}

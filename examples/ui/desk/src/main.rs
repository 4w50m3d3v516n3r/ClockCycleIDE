//! A desk with menus and a window, as GEOS had one: the menu bar at the top, a window with the articles of a small
//! shop, and a question before something gets lost.
//!
//! The SDK's `ui::Desk` draws all of it on the bitmap, 320 × 200 dots, with its own letters. The program says only
//! what is in the menus and what happens when somebody chooses something. README.md shows how.

#![no_std]
#![no_main]

use c64::prelude::*;
use c64::ui::{Desk, Entry, Menu};

c64::main!(start);

/// What somebody can choose from the menus.
///
/// `Clone, Copy`: the desk gives back a copy of the chosen entry's action.
#[derive(Clone, Copy)]
enum Action {
    Fill,
    Delete,
    About,
    End,
}

/// The menu bar: two menus, each with its entries. An entry has its text, its key, and its action.
///
/// RETURN or cursor down opens the first menu, the cursor keys go through them, RETURN chooses, RUN/STOP closes. Or an
/// entry's key chooses it at once, also while the menus are closed.
const MENUS: &[Menu<Action>] = &[
    Menu::new("Stock", &[Entry::new("Delete the last ...", Key::F(1), Action::Delete), Entry::new("Fill it up again", Key::F(3), Action::Fill)]),
    Menu::new("Program", &[Entry::new("About ...", Key::F(5), Action::About), Entry::new("End", Key::F(7), Action::End)]),
];

/// The shop's articles, one in each row of the window.
const ARTICLES: [&str; 6] = ["Floppy disks, box of ten", "Joystick, two buttons", "Datasette 1530", "Printer ribbon MPS 801", "Disk drive 1541-II", "Colour monitor 1702"];

fn start() {
    // How many of the articles are still there.
    let mut count = ARTICLES.len();
    // The desk with its title in the menu bar, and a window on it.
    let mut desk = Desk::open("Inventory");
    desk.window("Articles");
    loop {
        // An empty text for the rows behind the last article.
        for (i, article) in ARTICLES.into_iter().enumerate() {
            desk.text(i as u8 + 1, 8, if i < count { article } else { "" });
        }
        // Waits until somebody chooses an entry, and gives its action.
        match desk.choose(MENUS) {
            Action::Delete if count == 0 => desk.message("Delete", "There is nothing left."),
            Action::Delete => {
                // A question with two buttons: "Delete" and "Cancel", which is chosen at first. true for "Delete".
                if desk.confirm("Delete", "Really delete the last article? Your customers may miss it.", "Delete") {
                    count -= 1;
                }
            }
            Action::Fill => count = ARTICLES.len(),
            Action::About => desk.message("About", "A desk for the C64, written in Rust."),
            Action::End => return,
        }
    }
}

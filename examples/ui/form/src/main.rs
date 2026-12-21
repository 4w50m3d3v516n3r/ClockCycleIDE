//! A form for a new article: each field knows what can be typed into it. A name, a choice, a price, a number, a
//! date and a yes or no, each checked before the form is done.
//!
//! The SDK's `ui` makes a field from each variable: its type says how it is shown and what may be typed. README.md
//! shows how.

#![no_std]
#![no_main]

use c64::prelude::*;
use c64::ui::{self, Desk};

c64::main!(start);

/// What the field "Kind" offers.
const KINDS: [&str; 4] = ["Computer", "Disk drive", "Monitor", "Accessories"];

fn start() {
    // The article's values before the form: what it shows at first, and changes.
    // `Text<24>`: up to 24 letters, without the heap. `Money`: cents, shown as 349.00.
    let mut name = Text::<24>::new("Disk drive 1541-II");
    let mut kind = 1;
    let mut price = Money::new(34900);
    let mut pieces = 4u16;
    let mut since = Date::new(1988, 3, 1).unwrap_or_default();
    let mut offer = true;

    let mut desk = Desk::open("Inventory");
    // The form: a field for each variable, up to 8. RETURN and the cursor keys go from field to field; "OK" or F1 ends it.
    // true for "OK", false for "Cancel" or RUN/STOP. It writes into the variables as people type: after "Cancel", some
    // can be new already.
    let ok = desk.form("Change an article", &mut [
        // `checked`: a field with a rule, and what it says when the rule isn't kept.
        ui::checked("Name", &mut name, |n| !n.is_empty(), "Every article needs a name."),
        // `choice`: one of the texts; the variable is its number.
        ui::choice("Kind", &mut kind, &KINDS),
        ui::field("Price", &mut price),
        ui::checked("In stock", &mut pieces, |n| *n <= 999, "The shelf has room for 999."),
        ui::field("Since", &mut since),
        // A `bool` is a box to tick, with the space bar or a click.
        ui::field("Special offer", &mut offer),
    ]);
    desk.window("Articles");
    desk.text(1, 8, if ok { "Changed:" } else { "Still the old one:" });
    desk.text(3, 8, &name);
    keyboard::wait_key();
}

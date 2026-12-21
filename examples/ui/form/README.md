# A form

A form on the desk that changes an article of a shop: its name, its kind, its price, how many are in stock, since
when the shop has it, and whether it is on special offer. Each field knows what can be typed into it, and two of them
have a rule of their own.

![What it shows](picture.png)

**What you learn here:** how a form gets a field for each of your variables, why the variable's type decides what can
be typed, how a field gets a rule with its message, and what the program gets back.

## A field for each variable

`desk.form(title, fields)` draws the whole form in the window: a row for each field with its label on the left and
its box on the right, a line for messages, and the buttons "OK" and "Cancel". A field is made from one of your
variables, and the variable's **type** decides how the field looks and what can be typed into it:

![The form with its six fields, and for each the call that makes it and what its type allows](pictures/fields.svg)

| The variable | The field |
|---|---|
| `Text<N>` | text with up to N letters, at most 80 |
| `u8` to `u32`, `i8` to `i32` | a whole number that fits into the type: digits, and `-` for `i8` to `i32` |
| `Money` | a number like 349.00, kept as cents |
| `Date` | a day like 1988-03-01, or nothing |
| `bool` | a box to tick, with the space bar or a click |

Keys that the field can't use are ignored: no letters in a number, no sixth digit in a `u16`. There are three ways to
make a field:

- `ui::field(label, &mut variable)`: as the type allows.
- `ui::checked(label, &mut variable, rule, message)`: and only what your rule allows.
- `ui::choice(label, &mut number, &names)`: one of several names; the variable is the name's number, counted from 0.

## Moving about

RETURN and the cursor keys up and down go from field to field. Letters replace the old text; cursor left first
changes only a part of it. In a choice, the space bar and the cursor keys left and right go through the names. F1 is
the same as "OK". With a joystick in port 2 or a 1351 mouse in port 1, people click at fields and buttons.

## When somebody leaves a field

Before a value gets into the variable, the form asks two questions:

![Three steps: can it be read, is it allowed, into the variable; and what happens when the answer is no](pictures/check.svg)

1. **Can it be read?** The type knows: 1200 is a `u16`, "12x" isn't. If not, the SDK says what it expects, here
   "A number from 0 to 65535, please."
2. **Is it allowed?** Your rule says it. If not, people read your message.

Either way the message stands below the fields, and the cursor stays where it is. "OK" asks every rule once more,
also of fields nobody touched: an empty name from the beginning is caught, too.

## The program, piece by piece

```rust
const KINDS: [&str; 4] = ["Computer", "Disk drive", "Monitor", "Accessories"];
```

The names for the field "Kind".

```rust
let mut name = Text::<24>::new("Disk drive 1541-II");
let mut kind = 1;
let mut price = Money::new(34900);
let mut pieces = 4u16;
let mut since = Date::new(1988, 3, 1).unwrap_or_default();
let mut offer = true;
```

- The article as it is now: the form shows these values first, and changes them.
- `Text<24>`: up to 24 letters, without the heap.
- `kind = 1`: the second name, "Disk drive".
- `Money::new(34900)`: cents. The form shows 349.00.
- `4u16`: the `u16` is what makes the field "In stock" a number of up to 5 digits.
- `Date::new` gives `None` for a day that doesn't exist; `unwrap_or_default()` takes "no day" then.

```rust
let ok = desk.form("Change an article", &mut [
    ui::checked("Name", &mut name, |n| !n.is_empty(), "Every article needs a name."),
    ui::choice("Kind", &mut kind, &KINDS),
    ui::field("Price", &mut price),
    ui::checked("In stock", &mut pieces, |n| *n <= 999, "The shelf has room for 999."),
    ui::field("Since", &mut since),
    ui::field("Special offer", &mut offer),
]);
```

- Six fields; up to 8 fit. The form waits until people are done, and only the form runs meanwhile.
- `|n| !n.is_empty()`: a rule. It gets the new value and says whether it is allowed. A rule is a `fn`, or a closure
  that uses nothing from around it.
- `ok`: `true` for "OK" or F1, `false` for "Cancel" or RUN/STOP.

```rust
desk.window("Articles");
desk.text(1, 8, if ok { "Changed:" } else { "Still the old one:" });
desk.text(3, 8, &name);
keyboard::wait_key();
```

- The form took the whole window: `window` makes it empty again.
- `&name`: a `Text` can be given where a `&str` is wanted.
- After "Cancel" the name can be new anyway: the form writes into the variables while people type. A program that
  keeps records lets people change a copy, and keeps the copy only after `true`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `desk.form(title, fields)` | the form in the window; `true` for "OK" |
| `ui::field(label, &mut v)` | a field as `v`'s type allows |
| `ui::checked(label, &mut v, rule, message)` | a field with a rule of its own |
| `ui::choice(label, &mut n, &names)` | one of several names; `n` is its number |
| `Text::<N>::new(text)` | text of up to N letters, without the heap |
| `Money::new(cents)` | an amount of money, in cents |
| `Date::new(year, month, day)` | a day, or `None` |
| `keyboard::wait_key()` | waits for a key |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Try this

- **A field for a number**: add `let mut shelf = 1u8;` and `ui::field("Shelf", &mut shelf)`. How many digits can be
  typed? What happens with 300?
- **A rule of your own**: the price must be at least 1.00, `|p| *p >= Money::new(100)`.
- **Seven kinds**: add three names to `KINDS`, and its length to the type. Which name is too long for the box of 14
  columns?
- **Keep a copy**: copy the variables before the form, and put them back if `ok` is `false`.
- **The other look**: [A form in the terminal](../terminal-form/README.md) is the same form on the text screen.

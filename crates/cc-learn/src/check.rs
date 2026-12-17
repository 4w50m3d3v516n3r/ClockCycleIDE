//! An exercise's `check.toml`: what the C64's memory must hold at a frame, and what to tell the learner
//! when it doesn't.
//!
//! ```toml
//! frames = 150            # when to look, in frames since the program began (50 a second)
//!
//! [[expect]]
//! what = "the border"     # for the messages
//! at = "$d020"            # a byte; or sprite = 0 with field = "x"; or text = "Hello" with row = 2, in
//!                         # capitals or not, wherever the screen is;
//!                         # or dot = [10, -5]: a dot of the picture, from the screen's top left corner
//! mask = 15
//! show = "color"          # how values are written: number, hex, color, on
//! equals = 2              # or not = 2, between = [1, 5], changed_since = 100, same_since = 100
//!
//! [expect.de]             # the same in German: needed where the lesson has a German translation
//! what = "der Rahmen"
//! ```

use serde::Deserialize;

use crate::{Language, Result};

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    /// The frame at which the expectations look, unless they say another.
    pub frames: u32,
    /// Typed when the program has started (VICE's `-keybuf`; `\n` is RETURN).
    #[serde(default)]
    pub keys: String,
    pub expect: Vec<Expect>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expect {
    /// What is looked at, as the messages name it: "the border", "sprite 0's X".
    pub what: String,
    /// A byte, as "$d020" or a number; $D000 to $DFFF are the chips and the colour RAM.
    #[serde(default, deserialize_with = "address")]
    pub at: Option<u16>,
    /// With `at`: the byte there and the next one, low byte first.
    #[serde(default)]
    pub word: bool,
    #[serde(default)]
    pub mask: Option<u8>,
    /// A sprite, and which of its values.
    pub sprite: Option<u8>,
    pub field: Option<Field>,
    /// Text on the screen: in `row` from `column`, or anywhere.
    pub text: Option<String>,
    pub row: Option<u8>,
    #[serde(default)]
    pub column: u8,
    /// The colour of a dot in the picture that VICE shows: X and Y from the screen's top left corner,
    /// below 0 and beyond 320 x 200 in the border.
    pub dot: Option<[i32; 2]>,
    pub equals: Option<i64>,
    pub not: Option<i64>,
    pub between: Option<[i64; 2]>,
    /// The value must differ from the one at this frame.
    pub changed_since: Option<u32>,
    /// The value must be the one it was at this frame.
    pub same_since: Option<u32>,
    /// Another frame than the check's.
    pub frame: Option<u32>,
    /// How values are written in messages.
    pub show: Option<Show>,
    /// The message when it is wrong, instead of the usual one; `{value}` is what was found.
    pub say: Option<String>,
    /// `what` and `say` in German.
    pub de: Option<Words>,
}

/// The texts of an expectation in another language.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    pub what: String,
    pub say: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Field {
    X,
    Y,
    /// 1 when it is switched on.
    On,
    Color,
    /// The number of its shape: the shape is at 64 times it, in the VIC's bank.
    Shape,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Show {
    Number,
    Hex,
    Color,
    On,
}

fn address<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Option<u16>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum A {
        N(u16),
        S(String),
    }
    match A::deserialize(d)? {
        A::N(n) => Ok(Some(n)),
        A::S(s) => crate::lesson::number(&s)
            .and_then(|n| u16::try_from(n).ok())
            .map(Some)
            .ok_or_else(|| serde::de::Error::custom(cc_lang::t!("\"{s}\" is no address: write \"$d020\" or 53280"))),
    }
}

/// The colours' names in German.
pub const FARBEN: [&str; 16] = [
    "schwarz",
    "weiß",
    "rot",
    "türkis",
    "lila",
    "grün",
    "blau",
    "gelb",
    "orange",
    "braun",
    "hellrot",
    "dunkelgrau",
    "grau",
    "hellgrün",
    "hellblau",
    "hellgrau",
];

/// The colours' names, by number.
pub const COLORS: [&str; 16] = [
    "black",
    "white",
    "red",
    "cyan",
    "purple",
    "green",
    "blue",
    "yellow",
    "orange",
    "brown",
    "light red",
    "dark grey",
    "grey",
    "light green",
    "light blue",
    "light grey",
];

/// What the check reads from: the C64 in VICE, or one made up in a test.
pub trait Memory {
    /// From `first` on, `len` bytes: $D000 to $DFFF as the processor sees the chips, the rest from the RAM.
    fn bytes(&mut self, first: u16, len: u16) -> Result<Vec<u8>>;
    fn run_to(&mut self, frame: u32) -> Result<()>;
    /// The picture as VICE shows it: at the beginning of a frame, the whole one before.
    fn picture(&mut self) -> Result<cc_vice::monitor::Screen>;
}

impl Memory for crate::machine::Machine {
    fn bytes(&mut self, first: u16, len: u16) -> Result<Vec<u8>> {
        let last = first.saturating_add(len.saturating_sub(1));
        if (0xD000..0xE000).contains(&first) { self.io(first, last) } else { self.ram(first, last) }
    }
    fn run_to(&mut self, frame: u32) -> Result<()> {
        crate::machine::Machine::run_to(self, frame)
    }
    fn picture(&mut self) -> Result<cc_vice::monitor::Screen> {
        self.screen()
    }
}

/// One expectation, met or not, in words for the learner.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Outcome {
    pub ok: bool,
    pub message: String,
}

/// What was found: a number, or the text of the screen's rows.
#[derive(Clone, Debug, PartialEq)]
enum Found {
    Value(i64),
    Rows(Vec<String>),
}

impl Check {
    pub fn parse(text: &str) -> std::result::Result<Check, String> {
        let c: Check = toml::from_str(text).map_err(|e| e.to_string())?;
        c.validate()?;
        Ok(c)
    }

    fn validate(&self) -> std::result::Result<(), String> {
        if self.expect.is_empty() {
            return Err(cc_lang::t!("a check expects something: [[expect]]"));
        }
        for e in &self.expect {
            let sources = [e.at.is_some(), e.sprite.is_some(), e.text.is_some(), e.dot.is_some()].iter().filter(|b| **b).count();
            if sources != 1 {
                return Err(cc_lang::t!("{}: one of at, sprite, text or dot says what is read", e.what));
            }
            if e.sprite.is_some() != e.field.is_some() {
                return Err(cc_lang::t!("{}: a sprite needs its field, and a field its sprite", e.what));
            }
            if e.sprite.is_some_and(|s| s > 7) {
                return Err(cc_lang::t!("{}: the sprites are 0 to 7", e.what));
            }
            let tests =
                [e.equals.is_some(), e.not.is_some(), e.between.is_some(), e.changed_since.is_some(), e.same_since.is_some()].iter().filter(|b| **b).count();
            if e.text.is_some() {
                if tests != 0 {
                    return Err(cc_lang::t!("{}: text is found or not, without equals", e.what));
                }
            } else if tests != 1 {
                return Err(cc_lang::t!("{}: one of equals, not, between, changed_since or same_since", e.what));
            }
            if let Some(f) = e.changed_since.or(e.same_since)
                && f >= e.frame.unwrap_or(self.frames)
            {
                return Err(cc_lang::t!("{}: changed_since and same_since need an earlier frame", e.what));
            }
        }
        Ok(())
    }

    /// Every frame that something is read at, in order.
    pub fn frames(&self) -> Vec<u32> {
        let mut v: Vec<u32> = self.expect.iter().flat_map(|e| [Some(e.frame.unwrap_or(self.frames)), e.since()]).flatten().collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Runs the C64 to each frame, reads, and says what is right and what isn't.
    pub fn run(&self, m: &mut dyn Memory, language: Language) -> Result<Vec<Outcome>> {
        let mut seen: Vec<(u32, usize, Found)> = Vec::new();
        for frame in self.frames() {
            m.run_to(frame)?;
            for (i, e) in self.expect.iter().enumerate() {
                if e.frame.unwrap_or(self.frames) == frame || e.since() == Some(frame) {
                    seen.push((frame, i, read(e, m)?));
                }
            }
        }
        let at = |frame: u32, i: usize| seen.iter().find(|(f, n, _)| *f == frame && *n == i).map(|(.., v)| v);
        Ok(self
            .expect
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let now = at(e.frame.unwrap_or(self.frames), i).expect("read at its frame");
                let before = e.since().and_then(|f| at(f, i));
                judge(e, now, before, language)
            })
            .collect())
    }
}

impl Expect {
    /// The earlier frame it compares with.
    fn since(&self) -> Option<u32> {
        self.changed_since.or(self.same_since)
    }
}

/// The screen's place: the VIC's bank from CIA 2, the screen in it from $D018.
fn screen_at(m: &mut dyn Memory) -> Result<(u16, bool)> {
    let bank = 3 - (m.bytes(0xDD00, 1)?[0] & 3) as u16;
    let d018 = m.bytes(0xD018, 1)?[0];
    // The ROM's small letters are at $1800 in banks 0 and 2.
    let small = d018 & 0x0E == 0x06 && bank.is_multiple_of(2);
    Ok((bank * 0x4000 + (d018 >> 4) as u16 * 0x400, small))
}

fn read(e: &Expect, m: &mut dyn Memory) -> Result<Found> {
    if let Some(a) = e.at {
        let b = m.bytes(a, if e.word { 2 } else { 1 })?;
        let v = if e.word { u16::from_le_bytes([b[0], b[1]]) as i64 } else { b[0] as i64 };
        // The colour RAM has only 4 bits; what VICE gives above them is noise.
        let v = if (0xD800..0xDC00).contains(&a) && !e.word { v & 15 } else { v };
        return Ok(Found::Value(e.mask.map_or(v, |k| v & k as i64)));
    }
    if let (Some(s), Some(f)) = (e.sprite, e.field) {
        let n = s as u16;
        let v = match f {
            Field::X => {
                let b = m.bytes(0xD000 + 2 * n, 1)?[0] as i64;
                b + ((m.bytes(0xD010, 1)?[0] >> s) & 1) as i64 * 256
            }
            Field::Y => m.bytes(0xD001 + 2 * n, 1)?[0] as i64,
            Field::On => ((m.bytes(0xD015, 1)?[0] >> s) & 1) as i64,
            Field::Color => (m.bytes(0xD027 + n, 1)?[0] & 15) as i64,
            Field::Shape => {
                let (screen, _) = screen_at(m)?;
                m.bytes(screen + 0x3F8 + n, 1)?[0] as i64
            }
        };
        return Ok(Found::Value(v));
    }
    if let Some([x, y]) = e.dot {
        let p = m.picture()?;
        let (left, top) = (p.inner.0 as i32 + x, p.inner.1 as i32 + y);
        if left < 0 || top < 0 || left >= p.width as i32 || top >= p.height as i32 {
            return Err(crate::Error::Vice(cc_lang::t!("{}: the dot {x}, {y} is outside of what VICE shows", e.what)));
        }
        return Ok(Found::Value(p.dots[(top * p.width as i32 + left) as usize] as i64 & 15));
    }
    let (screen, small) = screen_at(m)?;
    let codes = m.bytes(screen, 1000)?;
    Ok(Found::Rows(codes.chunks(40).map(|row| row.iter().map(|c| letter(*c, small)).collect()).collect()))
}

/// A screen code as the letter it shows, reversed or not. Graphics become `?`.
pub fn letter(code: u8, small: bool) -> char {
    match code & 0x7F {
        0 => '@',
        c @ 1..=26 => (if small { b'a' } else { b'A' } + c - 1) as char,
        27 => '[',
        28 => '£',
        29 => ']',
        30 => '↑',
        31 => '←',
        c @ 32..=63 => c as char,
        // Graphics in the ROM's capitals; but where the characters are a copy in RAM, the check can't tell which.
        c @ 65..=90 => (b'A' + c - 65) as char,
        _ => '?',
    }
}

fn written(e: &Expect, v: i64, l: Language) -> String {
    let show = e.show.unwrap_or(match e.field {
        Some(Field::Color) => Show::Color,
        Some(Field::On) => Show::On,
        _ if e.dot.is_some() => Show::Color,
        _ => Show::Number,
    });
    match show {
        Show::Number => v.to_string(),
        Show::Hex if e.word => format!("${v:04X}"),
        Show::Hex => format!("${v:02X}"),
        Show::Color => format!("{} ({v})", l.pick(COLORS, FARBEN)[v as usize & 15]),
        Show::On if v == 0 => l.pick("off", "aus").into(),
        Show::On => l.pick("on", "an").into(),
    }
}

/// With a capital letter, as a sentence begins.
fn sentence(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn judge(e: &Expect, now: &Found, before: Option<&Found>, l: Language) -> Outcome {
    // Without the translation (a lesson that has none) the English texts.
    let (what, say) = match (l, &e.de) {
        (Language::De, Some(w)) => (&w.what, &w.say),
        _ => (&e.what, &e.say),
    };
    let l = if l == Language::De && e.de.is_none() { Language::En } else { l };
    let what = sentence(what);
    let own = |value: &str| say.as_ref().map(|s| s.replace("{value}", value));
    let w = |v: i64| written(e, v, l);
    match now {
        Found::Rows(rows) => {
            let text = e.text.as_deref().unwrap_or("");
            let col = e.column as usize;
            // Whether the C64 shows capitals or small letters depends on its characters: a check doesn't ask.
            let wanted = text.to_lowercase();
            let found = match e.row {
                Some(r) => rows.get(r as usize).is_some_and(|row| row.chars().skip(col).collect::<String>().to_lowercase().starts_with(&wanted)),
                None => rows.iter().any(|row| row.to_lowercase().contains(&wanted)),
            };
            if found {
                return Outcome { ok: true, message: l.pick(format!("{what} shows \"{text}\"."), format!("{what} zeigt „{text}“.")) };
            }
            let shown = |r: usize| rows.get(r).map(|row| row.trim_end().to_string()).unwrap_or_default();
            let message = match e.row {
                Some(r) => {
                    let row = shown(r as usize);
                    own(&row).unwrap_or_else(|| match (row.trim().is_empty(), l) {
                        (true, Language::En) => format!("{what} should show \"{text}\" in row {r}, but that row is empty."),
                        (true, Language::De) => format!("{what} sollte in Zeile {r} „{text}“ zeigen, aber die Zeile ist leer."),
                        (false, Language::En) => format!("{what} should show \"{text}\" in row {r}, but it shows \"{}\".", row.trim()),
                        (false, Language::De) => format!("{what} sollte in Zeile {r} „{text}“ zeigen, zeigt aber „{}“.", row.trim()),
                    })
                }
                None => own("").unwrap_or_else(|| {
                    l.pick(
                        format!("{what} should show \"{text}\" somewhere, but it doesn't."),
                        format!("{what} sollte irgendwo „{text}“ zeigen, tut es aber nicht."),
                    )
                }),
            };
            Outcome { ok: false, message }
        }
        Found::Value(v) => {
            let value = w(*v);
            let (ok, wrong) = if let Some(want) = e.equals {
                (*v == want, l.pick(format!("{what} should be {}, but it is {value}.", w(want)), format!("{what} sollte {} sein, ist aber {value}.", w(want))))
            } else if let Some(not) = e.not {
                (
                    *v != not,
                    l.pick(
                        format!("{what} should not be {} any more, but it still is.", w(not)),
                        format!("{what} sollte nicht mehr {} sein, ist es aber noch.", w(not)),
                    ),
                )
            } else if let Some([a, b]) = e.between {
                (
                    *v >= a && *v <= b,
                    l.pick(
                        format!("{what} should be between {} and {}, but it is {value}.", w(a), w(b)),
                        format!("{what} sollte zwischen {} und {} liegen, ist aber {value}.", w(a), w(b)),
                    ),
                )
            } else {
                let then = match before {
                    Some(Found::Value(b)) => *b,
                    _ => *v,
                };
                match e.same_since {
                    Some(f) => (
                        *v == then,
                        l.pick(
                            format!("{what} should stay as it was at frame {f}, {}, but it is {value}.", w(then)),
                            format!("{what} sollte so bleiben wie in Frame {f}, {}, ist aber {value}.", w(then)),
                        ),
                    ),
                    None => {
                        let f = e.changed_since.unwrap_or(0);
                        (
                            *v != then,
                            l.pick(
                                format!("{what} should change after frame {f}, but it stays {value}."),
                                format!("{what} sollte sich nach Frame {f} ändern, bleibt aber {value}."),
                            ),
                        )
                    }
                }
            };
            if ok {
                Outcome { ok, message: l.pick(format!("{what} is {value}."), format!("{what} ist {value}.")) }
            } else {
                Outcome { ok, message: own(&value).unwrap_or(wrong) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A C64 whose memory changes with the frame: $C000 counts them.
    struct Fake {
        ram: Vec<u8>,
        frame: u32,
    }

    impl Memory for Fake {
        fn bytes(&mut self, first: u16, len: u16) -> Result<Vec<u8>> {
            Ok(self.ram[first as usize..first as usize + len as usize].to_vec())
        }
        fn picture(&mut self) -> Result<cc_vice::monitor::Screen> {
            // 384 x 272 with the screen at 32, 35: blue, and a red dot at its corner.
            let mut dots = vec![6; 384 * 272];
            dots[35 * 384 + 32] = 2;
            Ok(cc_vice::monitor::Screen { width: 384, height: 272, inner: (32, 35, 320, 200), dots })
        }
        fn run_to(&mut self, frame: u32) -> Result<()> {
            assert!(frame >= self.frame, "frames only go forward");
            self.frame = frame;
            self.ram[0xC000] = frame as u8;
            Ok(())
        }
    }

    fn c64() -> Fake {
        let mut ram = vec![0; 0x10000];
        ram[0x0400..0x07E8].fill(32); // spaces
        ram[0xDD00] = 3; // bank 0
        ram[0xD018] = 0x16; // the screen at $0400, small letters
        ram[0xD020] = 0xF6; // the border: the upper bits are noise
        for (i, c) in [8u8, 5, 12, 12, 15].iter().enumerate() {
            ram[0x0400 + 40 + 2 + i] = *c; // "hello" in row 1 from column 2
        }
        ram[0xD000] = 24;
        ram[0xD010] = 1; // sprite 0's X has its ninth bit: 280
        ram[0xD015] = 1;
        ram[0xD027] = 2;
        ram[0x07F8] = 13;
        Fake { ram, frame: 0 }
    }

    fn run(toml: &str) -> Vec<Outcome> {
        Check::parse(toml).unwrap().run(&mut c64(), Language::En).unwrap()
    }

    #[test]
    fn bytes_and_colours() {
        let o = run("frames = 50\n[[expect]]\nwhat = \"the border\"\nat = \"$d020\"\nmask = 15\nshow = \"color\"\nequals = 2\n");
        assert_eq!(o, [Outcome { ok: false, message: "The border should be red (2), but it is blue (6).".into() }]);
        let o = run("frames = 50\n[[expect]]\nwhat = \"the border\"\nat = 53280\nmask = 15\nbetween = [5, 7]\n");
        assert_eq!(o[0], Outcome { ok: true, message: "The border is 6.".into() });
    }

    #[test]
    fn sprites() {
        let o = run("frames = 50
[[expect]]
what = \"sprite 0's X\"
sprite = 0
field = \"x\"
equals = 100
[[expect]]
what = \"sprite 0\"
sprite = 0
field = \"on\"
equals = 1
[[expect]]
what = \"sprite 0's colour\"
sprite = 0
field = \"color\"
equals = 2
[[expect]]
what = \"sprite 0's shape\"
sprite = 0
field = \"shape\"
equals = 13
");
        assert_eq!(o[0].message, "Sprite 0's X should be 100, but it is 280.");
        assert_eq!(o[1].message, "Sprite 0 is on.");
        assert_eq!(o[2].message, "Sprite 0's colour is red (2).");
        assert!(o[3].ok);
    }

    #[test]
    fn text_on_the_screen() {
        let o = run("frames = 1\n[[expect]]\nwhat = \"the screen\"\ntext = \"hello\"\nrow = 1\ncolumn = 2\n");
        assert_eq!(o[0], Outcome { ok: true, message: "The screen shows \"hello\".".into() });
        let o = run("frames = 1\n[[expect]]\nwhat = \"the screen\"\ntext = \"HELLO\"\nrow = 1\n");
        assert_eq!(o[0].message, "The screen should show \"HELLO\" in row 1, but it shows \"hello\".");
        let o = run("frames = 1\n[[expect]]\nwhat = \"the screen\"\ntext = \"bye\"\nsay = \"Say bye.\"\n");
        assert_eq!(o[0].message, "Say bye.");
    }

    #[test]
    fn dots_of_the_picture() {
        let o = run("frames = 1\n[[expect]]\nwhat = \"the corner\"\ndot = [0, 0]\nequals = 2\n[[expect]]\nwhat = \"the border\"\ndot = [-20, 0]\nequals = 2\n");
        assert_eq!(o[0].message, "The corner is red (2).");
        assert_eq!(o[1].message, "The border should be red (2), but it is blue (6).");
        assert!(Check::parse("frames = 1\n[[expect]]\nwhat = \"x\"\ndot = [0, 0]\n").unwrap_err().contains("one of equals"));
        let far = Check::parse("frames = 1\n[[expect]]\nwhat = \"x\"\ndot = [0, 900]\nequals = 1\n").unwrap();
        assert!(far.run(&mut c64(), Language::En).is_err());
    }

    #[test]
    fn changes_between_frames() {
        let toml = "frames = 100\n[[expect]]\nwhat = \"the counter\"\nat = \"$c000\"\nchanged_since = 60\n[[expect]]\nwhat = \"the border\"\nat = \"$d020\"\nframe = 80\nnot = 0\n";
        let c = Check::parse(toml).unwrap();
        assert_eq!(c.frames(), [60, 80, 100]);
        assert!(c.run(&mut c64(), Language::En).unwrap().iter().all(|o| o.ok));
        let mut still = c64();
        let o = Check::parse("frames = 100\n[[expect]]\nwhat = \"the border\"\nat = \"$d020\"\nchanged_since = 60\n")
            .unwrap()
            .run(&mut still, Language::En)
            .unwrap();
        assert_eq!(o[0].message, "The border should change after frame 60, but it stays 246.");
        let o =
            Check::parse("frames = 100\n[[expect]]\nwhat = \"the counter\"\nat = \"$c000\"\nsame_since = 60\n").unwrap().run(&mut c64(), Language::En).unwrap();
        assert_eq!(o[0].message, "The counter should stay as it was at frame 60, 60, but it is 100.");
    }

    #[test]
    fn in_german() {
        let toml = "frames = 50\n[[expect]]\nwhat = \"the border\"\nat = \"$d020\"\nmask = 15\nshow = \"color\"\nequals = 2\n[expect.de]\nwhat = \"der Rahmen\"\n[[expect]]\nwhat = \"sprite 0\"\nsprite = 0\nfield = \"on\"\nequals = 1\n";
        let o = Check::parse(toml).unwrap().run(&mut c64(), Language::De).unwrap();
        assert_eq!(o[0].message, "Der Rahmen sollte rot (2) sein, ist aber blau (6).");
        // Without its German texts the expectation speaks English, as a whole sentence.
        assert_eq!(o[1].message, "Sprite 0 is on.");
        let o = run(
            "frames = 1\n[[expect]]\nwhat = \"the screen\"\ntext = \"bye\"\nsay = \"Say bye.\"\n[expect.de]\nwhat = \"der Bildschirm\"\nsay = \"Sag tschüss.\"\n",
        );
        assert_eq!(o[0].message, "Say bye.");
        let c = Check::parse("frames = 1\n[[expect]]\nwhat = \"the screen\"\ntext = \"bye\"\nsay = \"Say bye.\"\n[expect.de]\nwhat = \"der Bildschirm\"\nsay = \"Sag tschüss.\"\n").unwrap();
        assert_eq!(c.run(&mut c64(), Language::De).unwrap()[0].message, "Sag tschüss.");
    }

    #[test]
    fn mistakes_in_a_check() {
        assert!(Check::parse("frames = 1\nexpect = []").unwrap_err().contains("expects something"));
        assert!(Check::parse("frames = 1\n[[expect]]\nwhat = \"x\"\nat = \"$d020\"\n").unwrap_err().contains("one of equals"));
        assert!(Check::parse("frames = 1\n[[expect]]\nwhat = \"x\"\nat = \"d020\"\nequals = 1\n").unwrap_err().contains("no address"));
        assert!(Check::parse("frames = 1\n[[expect]]\nwhat = \"x\"\nsprite = 8\nfield = \"x\"\nequals = 1\n").unwrap_err().contains("0 to 7"));
        assert!(Check::parse("frames = 9\n[[expect]]\nwhat = \"x\"\nat = 1\nchanged_since = 9\n").unwrap_err().contains("earlier"));
        assert!(Check::parse("frames = 9\n[[expect]]\nwhat = \"x\"\nat = 1\nsame_since = 9\n").unwrap_err().contains("earlier"));
    }

    #[test]
    fn letters() {
        assert_eq!(letter(8, true), 'h');
        assert_eq!(letter(8, false), 'H');
        assert_eq!(letter(72, true), 'H');
        assert_eq!(letter(72 + 128, true), 'H');
        assert_eq!(letter(32, false), ' ');
        assert_eq!(letter(49, false), '1');
        assert_eq!(letter(100, false), '?');
    }
}

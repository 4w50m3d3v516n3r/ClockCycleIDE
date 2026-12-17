//! The IDE's messages in English and German.
//!
//! `t!("…", values)` is `format!` in the IDE's language; `s!("…")` is a [`Text`], a constant in both. Each crate that uses
//! them has a `de.toml` beside its `Cargo.toml`, `"English" = "German"`: a message without its German doesn't compile.
//! The window says which language with [`set_german`]; everything else, the MCP server and the tests, speaks English.
//!
//! Code that the IDE writes into a project stays English, as the SDK is: only what a person reads in the IDE is translated.

use std::sync::atomic::{AtomicBool, Ordering};

pub use cc_lang_macros::{s, t};

static GERMAN: AtomicBool = AtomicBool::new(false);

/// Whether messages are German now.
pub fn german() -> bool {
    GERMAN.load(Ordering::Relaxed)
}

/// German or English from now on, for the whole process.
pub fn set_german(on: bool) {
    GERMAN.store(on, Ordering::Relaxed);
}

/// A text in both languages. Shown, and sent to the window, in the language of the moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Text {
    pub english: &'static str,
    pub german: &'static str,
}

impl Text {
    pub const fn new(english: &'static str, german: &'static str) -> Text {
        Text { english, german }
    }

    pub fn get(self) -> &'static str {
        if german() { self.german } else { self.english }
    }
}

impl std::fmt::Display for Text {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.get())
    }
}

impl serde::Serialize for Text {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.get())
    }
}

impl From<Text> for String {
    fn from(t: Text) -> String {
        t.get().to_string()
    }
}

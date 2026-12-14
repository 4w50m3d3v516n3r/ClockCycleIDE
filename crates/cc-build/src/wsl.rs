//! Which Linux systems there are in WSL.

use std::process::Command;

use crate::hide_window;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wsl {
    /// Not installed, or switched off.
    Missing,
    /// The names, the standard one first. Those that Docker keeps for itself are left out.
    Systems(Vec<String>),
}

pub fn find() -> Wsl {
    let mut c = Command::new("wsl.exe");
    c.args(["--list", "--verbose"]).env("WSL_UTF8", "1");
    hide_window(&mut c);
    match c.output() {
        // It fails when there is no Linux in it, too.
        Ok(o) => parse(&text(&o.stdout)).map_or(if o.status.success() { Wsl::Systems(vec![]) } else { Wsl::Missing }, Wsl::Systems),
        Err(_) => Wsl::Missing,
    }
}

/// Older versions know nothing of `WSL_UTF8` and answer in UTF-16.
fn text(b: &[u8]) -> String {
    if b.contains(&0) {
        let w: Vec<u16> = b.as_chunks().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
        return String::from_utf16_lossy(&w);
    }
    String::from_utf8_lossy(b).into_owned()
}

/// Lines such as `* Ubuntu-24.04    Running    2`. The words are translated, the numbers of
/// the version at the end aren't. Only version 2 can run the compiler.
fn parse(t: &str) -> Option<Vec<String>> {
    let mut v: Vec<(bool, String)> = Vec::new();
    for line in t.lines() {
        let line = line.trim_start_matches('\u{feff}').trim_end();
        let standard = line.starts_with('*');
        let words: Vec<&str> = line.trim_start_matches('*').split_whitespace().collect();
        if let [name, _, .., "2"] = words[..]
            && !name.starts_with("docker-desktop")
        {
            v.push((!standard, name.to_string()));
        }
    }
    v.sort_by_key(|(second, _)| *second);
    (!v.is_empty()).then(|| v.into_iter().map(|(_, n)| n).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = "  NAME              STATE           VERSION\r\n  Debian            Wird ausgeführt 2\r\n* Ubuntu-24.04      Running         2\r\n  docker-desktop    Stopped         2\r\n  Old               Stopped         1\r\n";

    #[test]
    fn systems() {
        assert_eq!(parse(LIST).unwrap(), ["Ubuntu-24.04", "Debian"]);
        assert_eq!(parse("Windows Subsystem for Linux has no installed distributions.\r\n"), None);
    }

    #[test]
    fn both_encodings() {
        let wide: Vec<u8> = LIST.encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(text(&wide), LIST);
        assert_eq!(text(LIST.as_bytes()), LIST);
    }
}

//! The sources of a program's graphics and music. They are text, so that the window treats them like
//! code: undoing, saving and bringing back after a crash are the same.

pub mod edit;
pub mod generate;
pub mod live;
pub mod picture;
pub mod presets;
pub mod sheet;
pub mod song;
pub mod song_edit;
pub mod stage;
pub mod world;
pub mod world_edit;

/// What is wrong in a file, and where. Lines and columns count from 1.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{text}")]
pub struct Problem {
    pub line: usize,
    pub column: usize,
    pub text: String,
}

/// Leaves either the old or the new contents, never half of it.
fn write_safely(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&temp, data).and_then(|()| std::fs::rename(&temp, path)).inspect_err(|_| _ = std::fs::remove_file(&temp))
}

/// Names become constants in Rust: `PLAYER_RUN`.
pub fn is_name(t: &str) -> bool {
    t.starts_with(|c: char| c.is_ascii_uppercase()) && t.len() <= 40 && t.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// Makes a name of what a person types or a file is called.
pub fn to_name(t: &str) -> String {
    let mut n = String::new();
    for c in t.chars() {
        match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' => n.push(c.to_ascii_uppercase()),
            _ if n.is_empty() || n.ends_with('_') => {}
            _ => n.push('_'),
        }
    }
    let n = n.trim_end_matches('_');
    let n = if n.starts_with(|c: char| c.is_ascii_uppercase()) { n.to_string() } else { format!("SPRITE_{n}") };
    n.trim_end_matches('_').chars().take(40).collect()
}

/// The name, or the next free one like it: `SHIP`, `SHIP_2`.
pub fn free_name<'a>(wish: &str, taken: impl Iterator<Item = &'a str> + Clone) -> String {
    if !taken.clone().any(|n| n == wish) {
        return wish.to_string();
    }
    let stem = wish.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
    let stem: String = stem.chars().take(35).collect();
    (2..).map(|i| format!("{stem}_{i}")).find(|n| !taken.clone().any(|t| t == n)).expect("there are always more numbers")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert!(is_name("PLAYER_RUN") && is_name("A1"));
        assert!(!is_name("") && !is_name("1A") && !is_name("Run") && !is_name("A B") && !is_name("Ä"));
        assert_eq!(to_name("player run!"), "PLAYER_RUN");
        assert_eq!(to_name(" 2nd—ship "), "SPRITE_2ND_SHIP");
        assert_eq!(to_name("äöü"), "SPRITE");
        for t in ["", "___", "9", "x".repeat(99).as_str(), "a b  c"] {
            assert!(is_name(&to_name(t)), "{t}");
        }
        assert_eq!(free_name("SHIP", ["A"].into_iter()), "SHIP");
        assert_eq!(free_name("SHIP", ["SHIP", "SHIP_2"].into_iter()), "SHIP_3");
        assert_eq!(free_name("SHIP_2", ["SHIP_2"].into_iter()), "SHIP_3");
    }
}

//! `C:\x` is `/mnt/c/x` in WSL; `/home/x` in WSL is `\\wsl.localhost\<name>\home\x`.

const SERVERS: [&str; 2] = [r"\\wsl.localhost\", r"\\wsl$\"];

/// None: Linux has no path for it (a network folder, another Linux, no full path).
pub fn to_linux(windows: &str, distro: &str) -> Option<String> {
    let p = windows.replace('/', r"\");
    let p = p.strip_prefix(r"\\?\").unwrap_or(&p);
    for s in SERVERS {
        if p.len() > s.len() && p.is_char_boundary(s.len()) && p[..s.len()].eq_ignore_ascii_case(s) {
            let (name, rest) = p[s.len()..].split_once('\\').unwrap_or((&p[s.len()..], ""));
            return name.eq_ignore_ascii_case(distro).then(|| format!("/{}", rest.replace('\\', "/")));
        }
    }
    let mut c = p.chars();
    let (letter, colon) = (c.next()?, c.next()?);
    let rest = c.as_str();
    if !letter.is_ascii_alphabetic() || colon != ':' || !(rest.is_empty() || rest.starts_with('\\')) {
        return None;
    }
    let rest = rest.trim_end_matches('\\').replace('\\', "/");
    Some(format!("/mnt/{}{rest}", letter.to_ascii_lowercase()))
}

pub fn to_windows(linux: &str, distro: &str) -> String {
    if let Some(rest) = linux.strip_prefix("/mnt/") {
        let (drive, path) = rest.split_once('/').unwrap_or((rest, ""));
        if drive.len() == 1 && drive.as_bytes()[0].is_ascii_lowercase() {
            return format!(r"{}:\{}", drive.to_ascii_uppercase(), path.replace('/', r"\"));
        }
    }
    format!("{}{distro}{}", SERVERS[0], linux.replace('/', r"\"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const U: &str = "Ubuntu-24.04";

    #[test]
    fn there_and_back() {
        for (w, l) in [(r"C:\Users\me\my game", "/mnt/c/Users/me/my game"), (r"E:\", "/mnt/e"), (r"\\wsl.localhost\Ubuntu-24.04\home\me\x.rs", "/home/me/x.rs")]
        {
            assert_eq!(to_linux(w, U).as_deref(), Some(l));
            assert_eq!(to_windows(l, U), w);
        }
    }

    #[test]
    fn other_ways_to_write_them() {
        assert_eq!(to_linux("c:/a/b", U).as_deref(), Some("/mnt/c/a/b"));
        assert_eq!(to_linux(r"\\?\C:\a", U).as_deref(), Some("/mnt/c/a"));
        assert_eq!(to_linux(r"\\wsl$\ubuntu-24.04\a", U).as_deref(), Some("/a"));
        assert_eq!(to_linux(r"\\WSL.LOCALHOST\Ubuntu-24.04", U).as_deref(), Some("/"));
    }

    #[test]
    fn no_way_there() {
        for w in [r"\\server\share\x", r"\\wsl.localhost\Debian\x", r"a\b", "C:a", "", "ü"] {
            assert_eq!(to_linux(w, U), None, "{w}");
        }
        assert_eq!(to_windows("/mnt/wslg/x", U), r"\\wsl.localhost\Ubuntu-24.04\mnt\wslg\x");
    }
}

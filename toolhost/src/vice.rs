//! VICE for Windows, downloaded once from its makers' page on SourceForge, checked by its SHA-256 and unpacked into
//! our cache. It is VICE's own download, with the C64's ROMs as VICE has them: the IDE brings none of its own. The
//! release that the IDE's tests run with; Setup can still choose another VICE.

use std::path::PathBuf;

use crate::R;
#[cfg(windows)]
use crate::analyzer::sha256;
#[cfg(windows)]
use crate::os::system;

#[cfg(windows)]
const URL: &str = "https://downloads.sourceforge.net/project/vice-emu/releases/binaries/windows";
#[cfg(any(windows, test))]
const FILE: (&str, &str) = ("GTK3VICE-3.10-win64.zip", "beb3791d90e98f7e012c0028f26fbaa6545c8fce676f852a67f8ad893dee9d08");

/// VICE's folder in our cache: its name in the archive.
#[cfg(any(windows, test))]
fn folder() -> R<PathBuf> {
    Ok(crate::cache::folder()?.join("vice").join(FILE.0.trim_end_matches(".zip")))
}

/// Its folder; downloads it first if it isn't there.
#[cfg(windows)]
pub fn ensure() -> R<PathBuf> {
    let dir = folder()?;
    if dir.join("bin").join("x64sc.exe").is_file() {
        return Ok(dir);
    }
    let vice = dir.parent().expect("in a folder").to_path_buf();
    let make = |d: &std::path::Path| std::fs::create_dir_all(d).map_err(|e| cc_lang::t!("cannot make the folder {}: {e}", d.display()));
    make(&vice)?;
    eprintln!("{}", cc_lang::t!("Downloading VICE 3.10 from vice-emu.sourceforge.io"));
    // Under another name first: an interrupted download must not look complete.
    let part = vice.join(format!("{}.part", FILE.0));
    let url = format!("{URL}/{}", FILE.0);
    let got = system("curl").args(["-fL", "--retry", "3", "--progress-bar", "-o"]).arg(&part).arg(&url).status();
    if !got.is_ok_and(|s| s.success()) {
        let _ = std::fs::remove_file(&part);
        return Err(cc_lang::t!("cannot download {url}. Is the PC connected to the internet? Install again to go on"));
    }
    let sum = sha256(&part)?;
    if sum != FILE.1 {
        let _ = std::fs::remove_file(&part);
        return Err(cc_lang::t!("{}: the SHA-256 is {sum} instead of {}. The file was deleted and not used. Install again", FILE.0, FILE.1));
    }
    // Unpacked beside it, and only then under its name: a half one must not look complete either.
    let new = vice.join("new");
    let _ = std::fs::remove_dir_all(&new);
    make(&new)?;
    let unpacked = system("tar").arg("-xf").arg(&part).arg("-C").arg(&new).status();
    let inside = new.join(dir.file_name().expect("a name"));
    if !unpacked.is_ok_and(|s| s.success()) || !inside.join("bin").join("x64sc.exe").is_file() {
        let _ = std::fs::remove_dir_all(&new);
        return Err(cc_lang::t!("cannot unpack {}", part.display()));
    }
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::rename(&inside, &dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let _ = std::fs::remove_dir_all(&new);
    let _ = std::fs::remove_file(&part);
    Ok(dir)
}

/// VICE's makers give Linux the source: the distribution's packages have it.
#[cfg(not(windows))]
pub fn ensure() -> R<PathBuf> {
    Err(cc_lang::t!("VICE for Linux comes from your distribution's packages: install it there, then choose its folder"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn its_own_folder() {
        let dir = super::folder().unwrap();
        assert!(dir.ends_with("vice/GTK3VICE-3.10-win64"), "{}", dir.display());
    }
}

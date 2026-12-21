//! rust-analyzer for the editor. rust-mos 1.87 brought its own; rust-mos-sync has none, so the tool host downloads
//! a release of it once, checks its SHA-256 (as GitHub publishes it with the release) and keeps it in our cache.

use std::path::PathBuf;

use cargo_c64::toolchain::Toolchain;
use sha2::{Digest, Sha256};

use crate::os::{exe, system};
use crate::{R, cache};

const VERSION: &str = "2026-12-14";
const URL: &str = "https://github.com/rust-lang/rust-analyzer/releases/download";
#[cfg(windows)]
const FILE: (&str, &str) = ("rust-analyzer-x86_64-pc-windows-msvc.zip", "257bd90f70144fd737bd05bce8a465e4935b1dbf9765bfbc451147de65f6e7e5");
#[cfg(not(windows))]
const FILE: (&str, &str) = ("rust-analyzer-x86_64-unknown-linux-gnu.gz", "44c2436c03cc11c5d937bcb6724f7af28ee82912bc8dfd40d93d552b4f683584");

fn downloaded() -> R<PathBuf> {
    Ok(cache::folder()?.join("rust-analyzer").join(VERSION).join(exe("rust-analyzer")))
}

/// The compiler's own, else ours, if it is there.
pub fn program(t: &Toolchain) -> Option<PathBuf> {
    let own = t.rust.join("bin").join(exe("rust-analyzer"));
    if own.is_file() {
        return Some(own);
    }
    downloaded().ok().filter(|p| p.is_file())
}

pub fn ensure(t: &Toolchain) -> R<()> {
    if program(t).is_some() {
        return Ok(());
    }
    let to = downloaded()?;
    let dir = to.parent().expect("in a folder");
    let folder = |d: &std::path::Path| std::fs::create_dir_all(d).map_err(|e| cc_lang::t!("cannot make the folder {}: {e}", d.display()));
    folder(dir)?;
    eprintln!("{}", cc_lang::t!("Downloading rust-analyzer {VERSION} for the editor"));
    // Under another name first: an interrupted download must not look complete.
    let part = dir.join(format!("{}.part", FILE.0));
    let url = format!("{URL}/{VERSION}/{}", FILE.0);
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
    let new = dir.join("new");
    let _ = std::fs::remove_dir_all(&new);
    folder(&new)?;
    let program = new.join(exe("rust-analyzer"));
    unpack(&part, &program)?;
    std::fs::rename(&program, &to).map_err(|e| format!("{}: {e}", to.display()))?;
    let _ = std::fs::remove_dir_all(&new);
    let _ = std::fs::remove_file(&part);
    Ok(())
}

/// The release for Windows is a `.zip` with the program in it; Windows' own `tar` reads it.
#[cfg(windows)]
fn unpack(archive: &std::path::Path, program: &std::path::Path) -> R<()> {
    let into = program.parent().expect("in a folder");
    let done = system("tar").arg("-xf").arg(archive).arg("-C").arg(into).status();
    match done {
        Ok(s) if s.success() && program.is_file() => Ok(()),
        _ => Err(cc_lang::t!("cannot unpack {}", archive.display())),
    }
}

/// The release for Linux is the program, packed with gzip.
#[cfg(not(windows))]
fn unpack(archive: &std::path::Path, program: &std::path::Path) -> R<()> {
    let out = std::fs::File::create(program).map_err(|e| cc_lang::t!("cannot write {}: {e}", program.display()))?;
    let done = std::process::Command::new("gzip").arg("-dc").arg(archive).stdout(out).status();
    if !done.is_ok_and(|s| s.success()) {
        return Err(cc_lang::t!("cannot unpack {}", archive.display()));
    }
    crate::os::executable(program)
}

pub fn sha256(file: &std::path::Path) -> R<String> {
    let mut f = std::fs::File::open(file).map_err(|e| cc_lang::t!("cannot read {}: {e}", file.display()))?;
    let mut h = Sha256::new();
    std::io::copy(&mut f, &mut h).map_err(|e| cc_lang::t!("cannot read {}: {e}", file.display()))?;
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    #[test]
    fn sha256() {
        let file = std::env::temp_dir().join(format!("cc-sha-{}", std::process::id()));
        std::fs::write(&file, b"abc").unwrap();
        assert_eq!(super::sha256(&file).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        std::fs::remove_file(&file).unwrap();
    }
}

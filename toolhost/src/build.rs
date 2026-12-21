//! Builds a project with the SDK's own tool. Cargo runs twice: first for messages with their
//! places in the source, then through `cargo-c64`, which finds everything built already and
//! adds what only it knows: the report, the disk, and better words for some errors.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use cargo_c64::elf::Elf;
use cargo_c64::project::{Program, Project, What};
use cargo_c64::toolchain::Toolchain;
use cc_proto::{Built, Event, Level, Memory, Part, Symbol};

use crate::{R, cargo_config, messages, send, write};

/// Behind it are the chips (as in `cargo_c64::report`).
const TOP: u32 = 0xD000;
/// The zero page that the SDK and the compiler share out (as in `cargo_c64::report`).
const ZERO_PAGE: u32 = 0x90 - 0x22;
const SYMBOLS: usize = 200;

/// The same place and contents that `cargo-c64` uses: cargo would otherwise build anew.
fn config_for(project: &Project, sdk: &Path) -> R<PathBuf> {
    let config = project.out().join("cargo-config.toml");
    let wanted = std::fs::read_to_string(cargo_config(sdk)).map_err(|e| format!("{}: {e}", cargo_config(sdk).display()))?;
    if std::fs::read_to_string(&config).ok().as_deref() != Some(wanted.as_str()) {
        std::fs::create_dir_all(project.out()).map_err(|e| cc_lang::t!("cannot make the folder {}: {e}", project.out().display()))?;
        write(&config, &wanted)?;
    }
    Ok(config)
}

/// The SDK's reference, built as the SDK builds it itself (its xtask, ADR 0042): with the PC's rustdoc,
/// because rust-mos has none, for the PC, from outside `c64-rs` so that its settings for the 6502 stay out.
/// With the toolchain that the SDK pins, and `--locked`: nothing in the SDK changes, everything built goes
/// into our cache. Only llvm-mos comes from the C64's toolchain, for the build scripts' assembler. Gives the
/// page of the crate `c64`.
pub fn doc(t: &Toolchain, sdk: &Path) -> R<PathBuf> {
    let rustup = rustup()?;
    let channel = std::fs::read_to_string(sdk.join("../rust-toolchain.toml")).ok().and_then(|t| channel_of(&t));
    let target = crate::cache::folder()?.join("reference");
    std::fs::create_dir_all(&target).map_err(|e| cc_lang::t!("cannot make the folder {}: {e}", target.display()))?;
    let outer = std::env::var_os("PATH").unwrap_or_default();
    let dirs = std::iter::once(rustup.clone()).chain(std::env::split_paths(&outer)).chain(std::iter::once(t.sdk.join("bin")));
    let path = std::env::join_paths(dirs).map_err(|e| e.to_string())?;
    let cargo = rustup.join(crate::os::exe("cargo"));
    let mut c = Command::new(if cargo.exists() { cargo } else { "cargo".into() });
    if let Some(ch) = &channel {
        c.arg(format!("+{ch}"));
    }
    c.current_dir(&target).env("PATH", path).env("CARGO_TARGET_DIR", &target).env_remove("RUSTUP_TOOLCHAIN");
    c.args(["doc", "--no-deps", "--locked", "--target", crate::os::PC, "--workspace", "--exclude", "c64-tests", "--exclude", "c64-test"]);
    c.arg("--manifest-path").arg(sdk.join("Cargo.toml"));
    // Its words go to standard error, which the IDE shows; standard output is for our messages.
    let done = c.stdout(Stdio::null()).status();
    let pc = channel.as_deref().unwrap_or("stable");
    match done {
        Err(e) => return Err(cc_lang::t!("the SDK's reference needs Rust for the PC as well (rustup, with the toolchain {pc}): {e}")),
        Ok(s) if !s.success() => {
            return Err(cc_lang::t!(
                "cargo doc failed: the Output window says why. It needs Rust for the PC (rustup) with the toolchain {pc}: rustup toolchain install {pc}"
            ));
        }
        Ok(_) => {}
    }
    let page = target.join(crate::os::PC).join("doc/c64/index.html");
    if page.is_file() { Ok(page) } else { Err(cc_lang::t!("cargo doc wrote no page for the crate c64: {} is missing", page.display())) }
}

/// rustup's programs: `$CARGO_HOME/bin`, else `.cargo/bin` in the home folder.
fn rustup() -> R<PathBuf> {
    if let Some(home) = std::env::var_os("CARGO_HOME") {
        return Ok(Path::new(&home).join("bin"));
    }
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let home = std::env::var_os(name).ok_or_else(|| cc_lang::t!("the environment variable {name} isn't set"))?;
    Ok(Path::new(&home).join(".cargo").join("bin"))
}

/// `channel = "nightly-2026-11-29"` of a `rust-toolchain.toml`.
fn channel_of(text: &str) -> Option<String> {
    let line = text.lines().find(|l| l.trim_start().starts_with("channel"))?;
    let value = line.split_once('=')?.1.trim();
    Some(value.trim_matches('"').to_string()).filter(|v| !v.is_empty() && !v.contains(['"', ' ']))
}

/// Build > Clean: the project's own compiled code, the SDK's copies of its program, and the project's `build` folder.
/// The SDK stays compiled: the next build takes seconds, not minutes. With the build's settings, or cargo looks in
/// another folder.
pub fn clean(t: &Toolchain, dir: &Path, sdk: &Path) -> R<()> {
    let project = Project::open(t, dir, None)?;
    let config = config_for(&project, sdk)?;
    let mut c = t.cargo();
    c.current_dir(&project.dir).args(["clean", "--release", "-p", &project.name, "--config"]).arg(&config);
    if !env!("CC_COMPILER_RELEASE").is_empty() {
        c.arg("--config").arg(format!("target.mos-unknown-none.linker={:?}", t.linker().display().to_string()));
    }
    // Its words go to standard error, which the IDE shows; standard output is for our messages.
    let done = c.stdout(Stdio::null()).status().map_err(|e| cc_lang::t!("cannot start the C64's cargo: {e}"))?;
    if !done.success() {
        return Err(cc_lang::t!("cargo clean failed: the Output window says why"));
    }
    // What cargo-c64 copied there: the program, its disk and its report. Its settings file stays, or cargo builds the SDK anew.
    for e in std::fs::read_dir(project.out()).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with(&project.name) && e.file_type().is_ok_and(|t| t.is_file()) {
            let _ = std::fs::remove_file(e.path());
        }
    }
    let out = project.dir.join("build");
    match std::fs::remove_dir_all(&out) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(cc_lang::t!("cannot delete {}: {e}", out.display())),
        _ => Ok(()),
    }
}

/// `small`: as `cargo c64 build --small`, with this program before the compiler and the linker.
pub fn build(t: Toolchain, dir: &Path, sdk: &Path, d64: bool, small: bool) -> R<Built> {
    let began = Instant::now();
    let project = Project::open(&t, dir, None)?;
    let config = config_for(&project, sdk)?;
    let mut c = t.cargo();
    c.current_dir(&project.dir).args(["build", "--release", "-p", &project.name, "--bins", "--message-format", "json", "--config"]).arg(&config);
    if !env!("CC_COMPILER_RELEASE").is_empty() {
        // As `cargo-c64` since its ADR 0076: the file would win over the variable that `t.cargo()` sets. The same
        // words, or cargo builds everything again in the second run.
        c.arg("--config").arg(format!("target.mos-unknown-none.linker={:?}", t.linker().display().to_string()));
    }
    if small {
        // What cargo-c64 does for --small, in the same words, or its second run builds everything again: errors become
        // a call of `abort`, and repeated code subroutines. Rust 1.100 has a panic strategy for it, and inlines less.
        #[cfg(sdk_smallest)]
        cargo_c64::shrink::smallest(&mut c);
        #[cfg(not(sdk_smallest))]
        c.env("CARGO_UNSTABLE_BUILD_STD_FEATURES", "optimize_for_size,panic_immediate_abort");
        let me = std::env::current_exe().map_err(|e| cc_lang::t!("where is the tool host? {e}"))?;
        cargo_c64::shrink::use_for(&mut c, &me);
    }
    let mut child = c.stdout(Stdio::piped()).spawn().map_err(|e| cc_lang::t!("cannot start the C64's cargo: {e}"))?;
    let (mut errors, mut elsewhere) = (0, 0);
    let mut linker = false;
    for line in BufReader::new(child.stdout.take().expect("piped")).lines() {
        let line = line.map_err(|e| format!("cargo: {e}"))?;
        let Ok(v) = serde_json::from_str(&line) else {
            send(&Event::Log { text: line });
            continue;
        };
        if let Some(d) = messages::diagnostic(&v, &project.dir) {
            if d.level == Level::Error && d.message.starts_with("linking with") {
                // Comes again below, in plain words.
                linker = true;
                continue;
            }
            let ours = d.place.as_ref().is_none_or(|p| Path::new(&p.file).starts_with(&project.dir));
            match (d.level, ours) {
                (Level::Error, true) => errors += 1,
                (Level::Error, false) => elsewhere += 1,
                // Warnings about the SDK are for the people who make it.
                (_, false) => continue,
                (_, true) => {}
            }
            send(&Event::Diagnostic(d));
        }
    }
    let ok = child.wait().map_err(|e| format!("cargo: {e}"))?.success();
    if !ok && !linker {
        return Err(match errors {
            0 if elsewhere > 0 => {
                cc_lang::t!("the program wasn't built: the error is in the SDK, not in your program. Perhaps the SDK is being worked on at the moment")
            }
            0 => cc_lang::t!("the program wasn't built; the output says why"),
            1 => cc_lang::t!("the program wasn't built: there is an error in it"),
            n => cc_lang::t!("the program wasn't built: there are {n} errors in it"),
        });
    }
    let programs = Project::build.programs(&project, &t, small)?;
    // With several programs: the one with the project's name.
    let p = programs.iter().find(|p| p.name == project.name).or(programs.first()).ok_or_else(|| cc_lang::t!("nothing was built"))?;
    let memory = memory(p)?;
    if let Some(problem) = &memory.problem {
        return Err(problem.clone());
    }

    let out = project.dir.join("build");
    std::fs::create_dir_all(&out).map_err(|e| cc_lang::t!("cannot make the folder {}: {e}", out.display()))?;
    let copy = |from: &Path| -> R<String> {
        let to = out.join(from.file_name().ok_or_else(|| cc_lang::t!("a program without a name"))?);
        std::fs::copy(from, &to).map_err(|e| cc_lang::t!("cannot write {}: {e}", to.display()))?;
        Ok(to.display().to_string())
    };
    // Drive 8's disk, with the program first, and those for more drives, which the SDK makes since c3f8650.
    let (disk, drives) = match d64 {
        true => {
            let disks = project.disks(p)?;
            let (_, path, _) = disks.iter().find(|(drive, _, _)| *drive == 8).ok_or_else(|| cc_lang::t!("the project has no disk for drive 8"))?;
            let mut more = Vec::new();
            for (drive, path, _) in disks.iter().filter(|(drive, _, _)| *drive != 8) {
                more.push(cc_proto::DriveDisk { drive: *drive, d64: copy(path)? });
            }
            (Some(copy(path)?), more)
        }
        false => (None, Vec::new()),
    };
    Ok(Built {
        name: p.name.clone(),
        prg: copy(&p.prg)?,
        d64: disk,
        drives,
        elf: p.elf.display().to_string(),
        memory,
        milliseconds: began.elapsed().as_millis() as u64,
    })
}

/// `Project::build` of the SDKs up to ac7f060, and of those since 6afea99, which can also leave
/// out the texts of errors. The compiler finds out which one is there. With the same settings as
/// the build before it, so cargo has nothing more to do: the SDK's small build starts this
/// program before the compiler, too.
trait Build<Arguments> {
    fn programs(&self, p: &Project, t: &Toolchain, small: bool) -> R<Vec<Program>>;
}

impl<F: Fn(&Project, &Toolchain, &What) -> R<Vec<Program>>> Build<()> for F {
    fn programs(&self, p: &Project, t: &Toolchain, _small: bool) -> R<Vec<Program>> {
        self(p, t, &What::Programs)
    }
}

impl<F: Fn(&Project, &Toolchain, &What, bool) -> R<Vec<Program>>> Build<bool> for F {
    fn programs(&self, p: &Project, t: &Toolchain, small: bool) -> R<Vec<Program>> {
        self(p, t, &What::Programs, small)
    }
}

fn memory(p: &Program) -> R<Memory> {
    let file = std::fs::read(&p.elf).map_err(|e| cc_lang::t!("cannot read {}: {e}", p.elf.display()))?;
    let elf = Elf::parse(&file)?;
    let r = &p.report;
    let top = stack_top(&elf, &file);
    Ok(Memory {
        start: r.program.0,
        file_end: r.program.1,
        end: r.end,
        // 1 KB below the stack's top, or what `c64::main!(start, stack_reserve = ..)` keeps.
        limit: top - r.kept(),
        stack_top: top,
        high: r.high,
        zero_page: r.zero_page,
        zero_page_size: ZERO_PAGE,
        parts: r.parts.iter().map(|(name, size)| Part { name: name.clone(), size: *size }).collect(),
        symbols: symbols(&elf),
        problem: r.problem(),
    })
}

/// Where the stack begins: `c64::main!(start, stack_top = ..)` writes it into `c64_stack_top` (as `cargo_c64::stack::top`
/// reads it, which older SDKs don't have), else $D000.
fn stack_top(elf: &Elf, file: &[u8]) -> u32 {
    let chosen = elf.symbols.iter().find(|s| s.name == "c64_stack_top").and_then(|s| {
        let section = &elf.sections[s.section?];
        let at = (section.offset + s.addr.checked_sub(section.addr)?) as usize;
        file.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as u32)
    });
    chosen.filter(|top| (0x0800..=TOP).contains(top)).unwrap_or(TOP)
}

fn symbols(elf: &Elf) -> Vec<Symbol> {
    let mut v: Vec<Symbol> = elf
        .symbols
        .iter()
        .filter(|s| s.size > 0 && s.section.is_some_and(|i| elf.sections[i].alloc))
        // Without the number at the end that makes names different from each other.
        .map(|s| Symbol { name: format!("{:#}", rustc_demangle::demangle(&s.name)), address: s.addr, size: s.size })
        .collect();
    v.sort_by(|a, b| b.size.cmp(&a.size).then(a.address.cmp(&b.address)).then(a.name.cmp(&b.name)));
    v.dedup_by_key(|s| (s.address, s.size));
    v.truncate(SYMBOLS);
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_sdks_pinned_toolchain() {
        let file = "[toolchain]\n# Pinned nightly\nchannel = \"nightly-2026-11-29\"\ncomponents = [\"rust-src\"]\n";
        assert_eq!(super::channel_of(file).as_deref(), Some("nightly-2026-11-29"));
        assert_eq!(super::channel_of("[toolchain]\n"), None);
    }

    use super::*;
    use cargo_c64::elf::{Section, Symbol as ElfSymbol};

    #[test]
    fn symbols_are_sorted_and_readable() {
        let sym = |name: &str, addr, size, section| ElfSymbol { name: name.into(), addr, size, section };
        let elf = Elf {
            sections: vec![Section { name: ".text".into(), addr: 0x801, size: 99, alloc: true, in_file: true, exec: true, offset: 0 }],
            symbols: vec![
                sym("small", 0x801, 1, Some(0)),
                sym("_ZN4core3fmt5write17h563d3d2ff36d9fc0E", 0x900, 50, Some(0)),
                sym("rom", 0xFFD2, 3, None),
                sym("label", 0x950, 0, Some(0)),
            ],
        };
        let v = symbols(&elf);
        assert_eq!(v.iter().map(|s| (s.name.as_str(), s.size)).collect::<Vec<_>>(), [("core::fmt::write", 50), ("small", 1)]);
    }

    #[test]
    fn where_the_stack_begins() {
        let mut file = vec![0; 16];
        file[4..6].copy_from_slice(&0xC000u16.to_le_bytes());
        let section = Section { name: ".rodata".into(), addr: 0x900, size: 16, alloc: true, in_file: true, exec: false, offset: 0 };
        let mut elf = Elf { sections: vec![section], symbols: vec![ElfSymbol { name: "c64_stack_top".into(), addr: 0x904, size: 2, section: Some(0) }] };
        assert_eq!(stack_top(&elf, &file), 0xC000);
        elf.symbols.clear();
        assert_eq!(stack_top(&elf, &file), 0xD000);
    }
}

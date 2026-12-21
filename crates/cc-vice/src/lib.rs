//! VICE, the C64 emulator: where it is, which version, and starting programs in it.

pub mod monitor;
#[cfg(windows)]
mod window;

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use monitor::Monitor;
use serde::Serialize;

/// The debugger needs what came with this version (the CPU's history).
pub const NEEDED: (u32, u32) = (3, 10);

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Vice(String),
    #[error("{}", cc_lang::t!("the connection to VICE is lost: {0}", .0))]
    Lost(std::io::Error),
    #[error("{}", cc_lang::t!("VICE doesn't answer"))]
    Silent,
    #[error("{}", cc_lang::t!("VICE refused the command ${command:02X} (error ${error:02X})", command = .command, error = .error))]
    Refused { command: u8, error: u8 },
}

pub type Result<T> = std::result::Result<T, Error>;

const PROGRAM: &str = if cfg!(windows) { "x64sc.exe" } else { "x64sc" };

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Found {
    pub path: PathBuf,
    pub version: (u32, u32),
}

impl Found {
    pub fn is_new_enough(&self) -> bool {
        self.version >= NEEDED
    }
}

/// The VICE in `chosen` (the program, or a folder with it), or else the newest one in the
/// PATH.
pub fn find(chosen: Option<&Path>) -> Option<Found> {
    if let Some(c) = chosen {
        return candidates(c).into_iter().find_map(|p| look(&p));
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    newest(std::env::split_paths(&path).map(|d| d.join(PROGRAM)).filter_map(|p| look(&p)))
}

/// The C64's characters: 4096 bytes, capitals and graphics, then small letters and capitals. They are
/// Commodore's, so the IDE doesn't bring them: VICE has them beside its program.
pub fn characters(vice: &Found) -> Option<Vec<u8>> {
    let names = ["chargen-901225-01.bin", "chargen"];
    data_folders(vice).iter().flat_map(|d| names.map(|n| d.join(n))).find_map(|f| std::fs::read(f).ok().filter(|b| b.len() == 4096))
}

/// Where VICE keeps its files for the C64: ROMs, palettes.
fn data_folders(vice: &Found) -> Vec<PathBuf> {
    let Some(dir) = vice.path.parent() else { return vec![] };
    let mut folders = vec![dir.join("C64"), dir.join("../C64"), dir.join("../share/vice/C64"), dir.join("../lib/vice/C64")];
    if !cfg!(windows) {
        folders.extend(["/usr/share/vice/C64", "/usr/lib/vice/C64", "/usr/local/share/vice/C64"].map(PathBuf::from));
    }
    folders
}

/// A palette of VICE: its file's name without `.vpl`, the name it gives itself, its colours.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct VicePalette {
    pub file: String,
    pub name: String,
    pub colors: [[u8; 3]; 16],
}

/// VICE's palettes for the C64, in the order of their files' names; those of the first folder that has some.
pub fn palettes(vice: &Found) -> Vec<VicePalette> {
    for dir in data_folders(vice) {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut found: Vec<VicePalette> = entries
            .flatten()
            .filter_map(|e| {
                let path = e.path();
                let file = path.file_name()?.to_str()?.strip_suffix(".vpl")?.to_string();
                let (name, colors) = cc_vic::read_vpl(&std::fs::read_to_string(&path).ok()?)?;
                Some(VicePalette { name: name.unwrap_or_else(|| file.clone()), file, colors })
            })
            .collect();
        if !found.is_empty() {
            found.sort_by_key(|p| p.file.to_lowercase());
            return found;
        }
    }
    vec![]
}

/// The same, or the reason why there is none that we can use.
pub fn find_usable(chosen: Option<&Path>) -> Result<Found> {
    let f = find(chosen).ok_or_else(|| Error::Vice(cc_lang::t!("VICE wasn't found. The setup page of ClockCycleIDE helps with that")))?;
    if f.is_new_enough() {
        return Ok(f);
    }
    let (a, b) = f.version;
    Err(Error::Vice(cc_lang::t!("{} is VICE {a}.{b}, but {}.{} or newer is needed", f.path.display(), NEEDED.0, NEEDED.1)))
}

/// The file with VICE's settings for programs that we start. It begins as a copy of the
/// person's own, which stay as they are.
pub fn settings_in(dir: &Path) -> Result<PathBuf> {
    let ours = dir.join("vice.ini");
    if !ours.exists() {
        let theirs = if cfg!(windows) {
            std::env::var_os("APPDATA").map(|d| Path::new(&d).join("vice/vice.ini"))
        } else {
            std::env::var_os("HOME").map(|d| Path::new(&d).join(".config/vice/vicerc"))
        };
        let b = theirs.and_then(|t| std::fs::read(t).ok()).unwrap_or_default();
        std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&ours, b)).map_err(|e| Error::Vice(format!("{}: {e}", ours.display())))?;
    }
    Ok(ours)
}

fn candidates(p: &Path) -> Vec<PathBuf> {
    if p.is_dir() { vec![p.join(PROGRAM), p.join("bin").join(PROGRAM)] } else { vec![p.to_path_buf()] }
}

/// The first of those with the highest version.
fn newest(found: impl Iterator<Item = Found>) -> Option<Found> {
    found.fold(None, |best: Option<Found>, f| if best.as_ref().is_some_and(|b| b.version >= f.version) { best } else { Some(f) })
}

fn look(p: &Path) -> Option<Found> {
    if !p.is_file() {
        return None;
    }
    // VICE 3.8 sometimes answers nothing at all: 3 times in 20.
    let version = (0..3).find_map(|_| {
        let mut c = Command::new(p);
        // Without this variable, which Git Bash and MSYS2 set, VICE 3.10 for Windows answers nothing.
        c.arg("--version").env("MSYSTEM", "MINGW64").stdin(Stdio::null());
        no_console(&mut c);
        let out = c.output().ok()?;
        version(&String::from_utf8_lossy(&out.stdout)).or_else(|| version(&String::from_utf8_lossy(&out.stderr)))
    })?;
    Some(Found { path: p.to_path_buf(), version })
}

/// From `x64sc (VICE 3.10)`.
fn version(t: &str) -> Option<(u32, u32)> {
    let v = t.split("VICE ").nth(1)?;
    let mut n = v.split(|c: char| !c.is_ascii_digit()).map(str::parse);
    Some((n.next()?.ok()?, n.next().and_then(std::result::Result::ok).unwrap_or(0)))
}

fn no_console(c: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = c;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    Pal,
    Ntsc,
}

/// A VICE that we started, with its window.
pub struct Vice {
    child: Child,
    port: u16,
    model: Model,
    program: PathBuf,
    /// The options it was started with.
    more: Vec<String>,
}

impl Vice {
    /// Starts VICE with a `.prg` or `.d64` file, or with nothing. `settings`: the file for VICE's own settings;
    /// ours, so that the person's VICE stays as it is. `more`: options for VICE as they are.
    pub fn start(program: &Path, file: Option<&Path>, model: Model, settings: &Path, more: &[&str]) -> Result<Vice> {
        let port = free_port()?;
        let mut c = Command::new(program);
        c.arg("-config").arg(settings);
        c.arg(match model {
            Model::Pal => "-pal",
            Model::Ntsc => "-ntsc",
        });
        c.args(["-binarymonitor", "-binarymonitoraddress", &format!("ip4://127.0.0.1:{port}")]);
        // Our settings begin as a copy of the person's, with their ROMs and drives. VICE's own way to start
        // a program is a disk in the emulated 1541; with another KERNAL or drive ROM, such as JiffyDOS, it can
        // stay in "LOADING". Put straight into memory, a program starts with every ROM, and at once.
        c.args(["-autostartprgmode", "1"]);
        c.args(more);
        if let Some(f) = file {
            c.arg("-autostart").arg(f);
        }
        c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        no_console(&mut c);
        let child = c.spawn().map_err(|e| Error::Vice(cc_lang::t!("cannot start {}: {e}", program.display())))?;
        let mut v = Vice { child, port, model, program: program.to_path_buf(), more: more.iter().map(|s| s.to_string()).collect() };
        // Does it give up at once, for example because of a missing file?
        let until = Instant::now() + Duration::from_secs(20);
        loop {
            if let Ok(Some(s)) = v.child.try_wait() {
                return Err(Error::Vice(cc_lang::t!("VICE stopped at once ({s})")));
            }
            if v.monitor().and_then(|mut m| m.resume()).is_ok() {
                return Ok(v);
            }
            if Instant::now() > until {
                // Perhaps a firewall: the program runs, we only can't talk to it.
                return Ok(v);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// A connection to the monitor. VICE allows one at a time.
    pub fn monitor(&self) -> Result<Monitor> {
        Monitor::connect(self.port, Duration::from_secs(5))
    }

    /// The same, and `on` hears what happens.
    pub fn monitor_with(&self, on: impl FnMut(monitor::Event) + Send + 'static) -> Result<Monitor> {
        Monitor::connect_with(self.port, Duration::from_secs(5), on)
    }

    /// Of its binary monitor, on this computer.
    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Can this one take the next program, or does it need a new window?
    /// Running, and started as `program` with this model and these options: another program can run in it.
    pub fn fits(&mut self, program: &Path, model: Model, more: &[&str]) -> bool {
        self.is_running()
            && self.model == model
            && self.program == program
            && self.more.iter().eq(more.iter().map(|s| s.to_string()).collect::<Vec<_>>().iter())
    }

    /// The options for VICE's SIDs: a second one at `address`, or none, whatever its settings say.
    pub fn sid_options(second: Option<u16>) -> Vec<String> {
        match second {
            Some(a) => vec!["-sidextra".into(), "1".into(), "-sid2address".into(), format!("0x{a:04X}")],
            None => vec!["-sidextra".into(), "0".into()],
        }
    }

    /// The options for a RAM expansion in the cartridge port: an REU (`reu`) or a GeoRAM (`georam`) of `kb` KB, or none,
    /// whatever VICE's settings say.
    pub fn expansion_options(kind: Option<&str>, kb: u32) -> Vec<String> {
        match kind {
            Some(k) => vec![format!("-{k}"), format!("-{k}size"), kb.to_string(), format!("+{}", if k == "reu" { "georam" } else { "reu" })],
            None => vec!["+reu".into(), "+georam".into()],
        }
    }

    /// The options that put disks into drives 9 to 11, each a 1541 with its true emulation, as the SDK's `cargo c64 run`
    /// does: what the SDK's programs do with a drive, they do with the 1541's own processor. Drive 8 gets its disk
    /// through autostart.
    pub fn drive_options(disks: &[(u8, &Path)]) -> Vec<String> {
        let mut v = Vec::new();
        for (drive, path) in disks {
            v.extend([format!("-drive{drive}type"), "1541".into(), format!("-drive{drive}truedrive"), format!("-{drive}")]);
            v.push(path.display().to_string());
        }
        v
    }

    /// Starts another program in the window that is open already.
    pub fn restart(&self, file: &Path) -> Result<()> {
        let mut m = self.monitor()?;
        m.clear_stops()?;
        m.autostart(file)
    }

    /// Brings the window to the front.
    pub fn show(&self) {
        #[cfg(windows)]
        window::show(self.child.id());
    }

    pub fn stop(&mut self) {
        if let Ok(mut m) = self.monitor()
            && m.quit().is_ok()
        {
            let until = Instant::now() + Duration::from_secs(3);
            while Instant::now() < until {
                if !self.is_running() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn free_port() -> Result<u16> {
    TcpListener::bind(("127.0.0.1", 0))
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .map_err(|e| Error::Vice(cc_lang::t!("there is no free port for VICE: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palettes_beside_the_program() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("bin")).unwrap();
        std::fs::create_dir_all(dir.path().join("C64")).unwrap();
        let colours: String = (0..16).map(|i| format!("{i:02X} {i:02X} {i:02X}\n")).collect();
        std::fs::write(dir.path().join("C64/b.vpl"), format!("# NAME:Bee\n{colours}")).unwrap();
        std::fs::write(dir.path().join("C64/A.vpl"), &colours).unwrap();
        std::fs::write(dir.path().join("C64/broken.vpl"), "00 00 00\n").unwrap();
        std::fs::write(dir.path().join("C64/kernal"), "not a palette").unwrap();
        let vice = Found { path: dir.path().join("bin").join(PROGRAM), version: (3, 10) };
        let found = palettes(&vice);
        assert_eq!(found.iter().map(|p| (p.file.as_str(), p.name.as_str())).collect::<Vec<_>>(), [("A", "A"), ("b", "Bee")]);
        assert_eq!(found[1].colors[15], [15, 15, 15]);
    }

    /// With `CC_VICE`: every palette file of that VICE can be read.
    #[test]
    #[ignore = "needs VICE"]
    fn the_palettes_of_a_real_vice() {
        let dir = std::env::var_os("CC_VICE").expect("CC_VICE: the folder of VICE");
        let vice = find(Some(Path::new(&dir))).expect("VICE in CC_VICE");
        let files = std::fs::read_dir(Path::new(&dir).join("C64")).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "vpl")).count();
        let found = palettes(&vice);
        assert_eq!(found.len(), files, "each .vpl is a palette");
        assert!(found.iter().any(|p| p.file == "colodore" && p.colors == cc_vic::COLODORE));
        assert!(found.iter().any(|p| p.file == "pepto-pal" && p.colors == cc_vic::PEPTO));
    }

    #[test]
    fn versions() {
        assert_eq!(version("\r\nx64sc (VICE 3.10)\r\n"), Some((3, 10)));
        assert_eq!(version("x64sc (VICE 3.6.1)"), Some((3, 6)));
        assert_eq!(version("x64sc (VICE 4)"), Some((4, 0)));
        assert_eq!(version("something else 3.10"), None);
    }

    #[test]
    fn the_newest_wins_and_the_first_of_equals() {
        let f = |p: &str, v| Found { path: p.into(), version: v };
        let best = newest([f("a", (3, 8)), f("b", (3, 10)), f("c", (3, 10)), f("d", (3, 9))].into_iter()).unwrap();
        assert_eq!(best.path, Path::new("b"));
        assert!(best.is_new_enough() && !f("x", (3, 9)).is_new_enough());
        assert_eq!(newest(std::iter::empty()), None);
    }

    #[test]
    fn characters_are_beside_vice() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("bin")).unwrap();
        std::fs::create_dir_all(d.path().join("C64")).unwrap();
        let vice = Found { path: d.path().join("bin").join(PROGRAM), version: NEEDED };
        assert_eq!(characters(&vice), None);
        std::fs::write(d.path().join("C64/chargen-901225-01.bin"), [7; 4096]).unwrap();
        assert_eq!(characters(&vice).map(|c| c[4095]), Some(7));
    }
}

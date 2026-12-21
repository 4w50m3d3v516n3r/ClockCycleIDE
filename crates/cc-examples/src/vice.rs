//! An example as a user gets it: a new project, the example's files, the SDK's compiler, and stock VICE
//! from switching on to a fixed moment. What VICE shows then is compared with `picture.png`, dot for dot.
//! The test (`tests/vice.rs`) and the MCP server use this.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use cc_build::{Host, Job};
use cc_project::settings::{Output, Settings};

use crate::Example;

/// The CPU's clock in a PAL C64.
const PAL_HZ: f64 = 985_248.0;

/// What the build of an example made.
pub struct Built {
    pub prg: PathBuf,
    /// Drive 8's disk.
    pub disk: Option<PathBuf>,
    /// The disks for drives 9 to 11.
    pub drives: Vec<(u8, PathBuf)>,
}

/// Builds the example in a new project in `parent`; the program, and its disks if it has some.
pub fn build(host: &Host, e: &Example, parent: &Path, job: &Job) -> Result<Built, String> {
    let project = host.create(parent, &e.name, "hello", job).map_err(|x| format!("new project: {x}"))?;
    e.write_into(&project).map_err(|x| x.to_string())?;
    let output: &[Output] = if e.disk { &[Output::Prg, Output::D64] } else { &[Output::Prg] };
    Settings::create(&project, output, e.small, e.expansion).map_err(|x| x.to_string())?;
    cc_assets::generate::update(&project).map_err(|x| format!("assets: {x:?}"))?;
    // What the compiler found, and the last lines of the log: a failure without a diagnostic says why there.
    let (log, lines) = (std::sync::Mutex::new(String::new()), std::sync::Mutex::new(std::collections::VecDeque::new()));
    let b = host
        .build(&project, e.disk, job, &|ev| match ev {
            cc_proto::Event::Diagnostic(d) => *log.lock().unwrap() += &format!("{d:?}\n"),
            cc_proto::Event::Log { text } => {
                let mut l = lines.lock().unwrap();
                if l.len() == 20 {
                    l.pop_front();
                }
                l.push_back(text.trim_start_matches('\r').to_string());
            }
            _ => {}
        })
        .map_err(|x| format!("build: {x}\n{}{}", log.lock().unwrap(), lines.lock().unwrap().iter().map(|l| format!("  {l}\n")).collect::<String>()))?;
    let disk = if e.disk { Some(host.to_local(b.d64.as_ref().ok_or("no disk")?)) } else { None };
    let drives = b.drives.iter().map(|d| (d.drive, host.to_local(&d.d64))).collect();
    Ok(Built { prg: host.to_local(&b.prg), disk, drives })
}

/// Starts VICE with the program, from switching on, for the example's seconds; the picture it shows then,
/// as a PNG. `dir`: for VICE's files.
pub fn run(vice: &Path, built: &Built, e: &Example, dir: &Path) -> Result<Vec<u8>, String> {
    let shot = dir.join(format!("{}.png", e.name));
    let cycles = (e.test.seconds * PAL_HZ) as u64;
    let mut c = Command::new(vice);
    // VICE reports all its settings when it ends: nothing for the test's output.
    c.stdout(Stdio::null()).stderr(Stdio::null()).stdin(Stdio::null());
    // Silent, into a file: with the device "dummy" VICE doesn't compute the SID, and a program
    // that reads voice 3 (the music example) gets 0.
    c.args(["-default", "-seed", "1", "-warp", "-minimized", "-sounddev", "wav", "-soundarg"])
        .arg(dir.join(format!("{}.wav", e.name)))
        .arg("-config")
        .arg(dir.join("vicerc"))
        .args(["-limitcycles", &cycles.to_string()])
        .arg("-exitscreenshot")
        .arg(&shot);
    // A song for two SIDs: VICE gets the second one, where the song has it.
    if let Some(a) = e.second_sid() {
        c.args(["-sidextra", "1", "-sid2address"]).arg(format!("0x{a:04X}"));
    }
    // An REU or a GeoRAM, as project.toml gives it to the IDE's VICE.
    if let Some(kind) = e.expansion.name() {
        c.args(cc_vice::Vice::expansion_options(Some(kind), cc_project::settings::Vice::default().expansion_size));
    }
    if !e.test.keys.is_empty() {
        c.arg("-keybuf").arg(&e.test.keys);
    }
    // The program goes straight into memory: through the drive, 30 KB take a minute and a half. Its
    // disk is in the drive, for what the program loads and saves, and those of other drives in theirs.
    if let Some(d) = &built.disk {
        c.arg("-8").arg(d);
    }
    let drives: Vec<(u8, &Path)> = built.drives.iter().map(|(n, p)| (*n, p.as_path())).collect();
    c.args(cc_vice::Vice::drive_options(&drives));
    c.args(["-autostartprgmode", "1", "-autostart"]).arg(&built.prg);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let _ = std::fs::remove_file(&shot);
    let mut child = c.spawn().map_err(|x| format!("VICE: {x}"))?;
    let until = Instant::now() + Duration::from_secs(180);
    loop {
        if child.try_wait().map_err(|x| x.to_string())?.is_some() {
            break;
        }
        if Instant::now() > until {
            let _ = child.kill();
            let _ = child.wait();
            return Err("VICE didn't end in 3 minutes".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    std::fs::read(&shot).map_err(|x| format!("VICE left no picture: {x}"))
}

/// Width, height and the RGB bytes of a PNG.
pub fn pixels(png_bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let mut d = png::Decoder::new(std::io::Cursor::new(png_bytes));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; r.output_buffer_size().ok_or("a picture too big")?];
    let info = r.next_frame(&mut buf).map_err(|e| e.to_string())?;
    buf.truncate(info.buffer_size());
    let rgb = match info.color_type {
        png::ColorType::Rgb => buf,
        png::ColorType::Rgba => buf.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect(),
        c => return Err(format!("a picture in {c:?}")),
    };
    Ok((info.width, info.height, rgb))
}

/// Is what VICE showed the example's `picture.png`? The reason if not.
pub fn compare(e: &Example, shown: &[u8]) -> Result<(), String> {
    let (w, h, got) = pixels(shown)?;
    let colors: std::collections::HashSet<&[u8]> = got.as_chunks::<3>().0.iter().map(|c| c.as_slice()).collect();
    if colors.len() < 2 {
        return Err("the picture has only one colour".into());
    }
    let want = e.picture().ok_or("no picture.png")?;
    let (ww, wh, want) = pixels(want)?;
    if (w, h) != (ww, wh) {
        return Err(format!("{w} x {h} dots, picture.png has {ww} x {wh}"));
    }
    let differ: Vec<usize> = (0..got.len() / 3).filter(|i| got[i * 3..i * 3 + 3] != want[i * 3..i * 3 + 3]).collect();
    match differ.first() {
        Some(first) => Err(format!("{} dots differ from picture.png, the first at {}, {}", differ.len(), *first as u32 % w, *first as u32 / w)),
        None => Ok(()),
    }
}

//! A C64 in VICE for the checker: no window on the screen, no sound, and every run the same to the
//! cycle. VICE starts from its own settings (`-default`), stops at the reset, runs to the program's first
//! instruction, and from there from frame to frame: a question asked at frame 100 always meets the same
//! memory. Frames count from the program's start, which comes about 3 seconds after switching on.

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use cc_vice::monitor::{Event, Monitor, bank, on};

use crate::{Error, Result};

/// The line on which a frame begins: the VIC's first, at the top of the border.
const FIRST: &str = "RL == $00";
/// Any other, to get out of the first one without stopping on each of its instructions.
const SECOND: &str = "RL == $01";
/// A line that never comes: PAL has 312.
const NEVER: &str = "RL == $1FF";
/// The longest the C64 may take for one frame, also on a busy PC.
const FRAME_TIME: Duration = Duration::from_secs(10);

pub struct Machine {
    child: Child,
    monitor: Monitor,
    stops: Receiver<()>,
    /// The checkpoint on all addresses that stops at a raster line.
    line: u32,
    /// Frames since the program started.
    frame: u32,
}

/// Where a program for BASIC starts: the number after SYS in its first line.
pub fn entry(prg: &[u8]) -> Option<u16> {
    if prg.get(..2)? != [0x01, 0x08] {
        return None;
    }
    let sys = prg.iter().position(|b| *b == 0x9E)?;
    let digits: String = prg[sys + 1..].iter().skip_while(|b| **b == b' ').take_while(|b| b.is_ascii_digit()).map(|b| *b as char).collect();
    digits.parse().ok()
}

fn free_port() -> Result<u16> {
    TcpListener::bind(("127.0.0.1", 0))
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .map_err(|e| Error::Vice(cc_lang::t!("there is no free port for VICE: {e}")))
}

impl Machine {
    /// Switches a C64 on with `program` in memory and `disk` in drive 8, and runs it to the program's
    /// first instruction. `dir`: for VICE's settings and its sound, which nobody hears.
    pub fn start(vice: &Path, program: &Path, disk: Option<&Path>, keys: &str, dir: &Path) -> Result<Machine> {
        let bytes = std::fs::read(program).map_err(|e| Error::Vice(format!("{}: {e}", program.display())))?;
        let first = entry(&bytes).ok_or_else(|| Error::Vice(cc_lang::t!("{} doesn't begin with a line SYS for BASIC", program.display())))?;
        let port = free_port()?;
        let mut c = Command::new(vice);
        c.args(["-default", "-pal", "-seed", "1", "-warp", "-minimized", "-sounddev", "wav", "-soundarg"])
            .arg(dir.join("sound.wav"))
            .arg("-config")
            .arg(dir.join("vicerc"))
            .args(["-binarymonitor", "-binarymonitoraddress", &format!("ip4://127.0.0.1:{port}")])
            // It waits for us at the reset: from there on, everything happens at the same cycle each time.
            .args(["-initbreak", "reset"]);
        if !keys.is_empty() {
            c.arg("-keybuf").arg(keys);
        }
        if let Some(d) = disk {
            c.arg("-8").arg(d);
        }
        // Straight into memory: through the drive it would take a minute and a half.
        c.args(["-autostartprgmode", "1", "-autostart"]).arg(program);
        c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        hide(&mut c);
        let mut child = c.spawn().map_err(|e| Error::Vice(cc_lang::t!("cannot start {}: {e}", vice.display())))?;
        let (tell, stops) = channel();
        let until = Instant::now() + Duration::from_secs(30);
        let monitor = loop {
            if let Ok(Some(s)) = child.try_wait() {
                return Err(Error::Vice(cc_lang::t!("VICE stopped at once ({s})")));
            }
            let tell = tell.clone();
            let on = move |e: Event| {
                if matches!(e, Event::Stopped { .. }) {
                    let _ = tell.send(());
                }
            };
            if let Ok(m) = Monitor::connect_with(port, Duration::from_secs(10), on) {
                break m;
            }
            if Instant::now() > until {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::Vice(cc_lang::t!("VICE's monitor didn't answer in 30 seconds")));
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let mut m = Machine { child, monitor, stops, line: 0, frame: 0 };
        if let Err(e) = m.go_to_program(first) {
            m.stop();
            return Err(e);
        }
        Ok(m)
    }

    /// From the reset to the program's first instruction; the checkpoint for the lines waits until then.
    fn go_to_program(&mut self, first: u16) -> Result<()> {
        let n = self.monitor.add_stops(&[(0, 0xFFFF, on::EXECUTE, Some(NEVER.into())), (first, first, on::EXECUTE, None)])?;
        self.line = n[0];
        // The questions so far left stops behind; from here on each one is ours.
        while self.stops.try_recv().is_ok() {}
        self.monitor.resume()?;
        match self.stops.recv_timeout(Duration::from_secs(60)) {
            Ok(()) => {}
            Err(RecvTimeoutError::Timeout) => return Err(Error::Vice(cc_lang::t!("the program didn't start at ${first:04X} within 60 seconds"))),
            Err(RecvTimeoutError::Disconnected) => return Err(Error::Vice(cc_lang::t!("VICE has ended"))),
        }
        self.monitor.remove_stops(&n[1..])?;
        while self.stops.try_recv().is_ok() {}
        Ok(())
    }

    /// Frames since the program started: 50 in a second.
    pub fn frame(&self) -> u32 {
        self.frame
    }

    /// Clock cycles since switching on.
    pub fn clock(&mut self) -> Result<u64> {
        Ok(self.monitor.clock()?)
    }

    /// Runs to the beginning of the `n`th frame after the program's start: its first line, at the top of the
    /// border. Frame 0 is the start itself.
    pub fn run_to(&mut self, n: u32) -> Result<()> {
        while self.frame < n {
            // To the first line, then past it.
            self.monitor.resume_with_condition(self.line, FIRST)?;
            self.wait()?;
            self.monitor.resume_with_condition(self.line, SECOND)?;
            self.wait()?;
            self.frame += 1;
        }
        Ok(())
    }

    fn wait(&mut self) -> Result<()> {
        match self.stops.recv_timeout(FRAME_TIME) {
            Ok(()) => Ok(()),
            Err(RecvTimeoutError::Timeout) => Err(Error::Vice(cc_lang::t!("the C64 didn't reach the next frame"))),
            Err(RecvTimeoutError::Disconnected) => Err(Error::Vice(cc_lang::t!("VICE has ended"))),
        }
    }

    /// The RAM, also under the ROMs.
    pub fn ram(&mut self, first: u16, last: u16) -> Result<Vec<u8>> {
        Ok(self.monitor.read(bank::RAM, first, last)?)
    }

    /// What the processor sees: the chips at $D000 to $DFFF, read without changing them.
    pub fn io(&mut self, first: u16, last: u16) -> Result<Vec<u8>> {
        let mut v = self.monitor.read(bank::IO, first, last)?;
        // The SID's paddles and voice 3 answer only a real read, which changes nothing there.
        for a in first..=last {
            if (0xD400..0xD800).contains(&a) && (0x19..=0x1C).contains(&(a & 0x1F)) {
                v[(a - first) as usize] = self.monitor.read_as_processor(bank::IO, a, a)?[0];
            }
        }
        Ok(v)
    }

    /// The colour RAM at $D800: only its lower 4 bits are there.
    pub fn colors(&mut self, first: u16, last: u16) -> Result<Vec<u8>> {
        Ok(self.io(first, last)?.into_iter().map(|b| b & 15).collect())
    }

    /// What VICE shows, with the border.
    pub fn screen(&mut self) -> Result<cc_vice::monitor::Screen> {
        Ok(self.monitor.screen()?)
    }

    /// Types on the C64's keyboard now.
    pub fn type_keys(&mut self, petscii: &[u8]) -> Result<()> {
        Ok(self.monitor.type_keys(petscii)?)
    }

    pub fn stop(mut self) {
        self.end();
    }

    fn end(&mut self) {
        let _ = self.monitor.quit();
        let until = Instant::now() + Duration::from_secs(3);
        while Instant::now() < until {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            self.end();
        }
    }
}

/// No console window for VICE: on the PC somebody works.
fn hide(c: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = c;
}

/// VICE's program in the folder that the person chose, or in the PATH: 3.10 or newer.
pub fn vice_program(chosen: Option<&Path>) -> Result<PathBuf> {
    Ok(cc_vice::find_usable(chosen)?.path)
}

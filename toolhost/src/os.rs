//! What Windows and Linux do differently: ending everything the tool host started, becoming another program, and
//! the little program before the assembler.

use std::path::Path;
use std::process::Command;

use crate::R;

/// The SDK's C64 driver; on Windows a `.bat` file, which the SDK's build scripts call by this name.
pub const LINKER: &str = if cfg!(windows) { "mos-c64-clang.bat" } else { "mos-c64-clang" };

/// The IDE closes our standard input to cancel, and the system does it when the IDE ends. Everything we
/// started ends with us.
pub fn cancel_with_stdin() {
    ends_with_us();
    std::thread::spawn(|| {
        let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
        stop_all();
    });
}

#[cfg(unix)]
unsafe extern "C" {
    fn setpgid(pid: i32, group: i32) -> i32;
    fn kill(pid: i32, signal: i32) -> i32;
}

/// Everything we start is in our process group.
#[cfg(unix)]
fn ends_with_us() {
    // SAFETY: a plain system call. If we lead a session already, we lead a group, too.
    unsafe { setpgid(0, 0) };
}

#[cfg(unix)]
fn stop_all() {
    // SAFETY: as above; 0 is our own group, 9 SIGKILL.
    unsafe { kill(0, 9) };
}

/// Everything we start is in a job object that Windows ends when its last handle closes: ours, when we end,
/// also when the IDE ends us. The handle isn't inherited, so only we hold it.
#[cfg(windows)]
pub fn ends_with_us() {
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectExtendedLimitInformation, SetInformationJobObject,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    // SAFETY: plain calls with a structure of the right size; a job that can't be made leaves things as they were.
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return;
        }
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
        SetInformationJobObject(job, JobObjectExtendedLimitInformation, (&raw const limits).cast(), size);
        AssignProcessToJobObject(job, GetCurrentProcess());
    }
}

/// Our end closes the job's handle, and Windows ends the rest.
#[cfg(windows)]
fn stop_all() {
    std::process::exit(1);
}

/// Becomes the program: on Linux in our place, on Windows as our child, whose answer becomes ours. Only returns if
/// it can't be started.
pub fn become_program(mut c: Command) -> std::io::Error {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.exec()
    }
    #[cfg(windows)]
    {
        ends_with_us();
        match c.status() {
            Ok(s) => std::process::exit(s.code().unwrap_or(1)),
            Err(e) => e,
        }
    }
}

/// The assembler leaves line numbers out unless it is told to write them; the SDK doesn't tell it. So a little
/// program with the same name stands before it and adds `-g`. The machine code stays the same. Gives its text.
#[cfg(unix)]
pub fn assembler(compiler: &Path) -> R<String> {
    const TEXT: &str = "#!/bin/sh
for a in \"$@\"; do
    case \"$a\" in *.s | *.S) exec COMPILER -g \"$@\" ;; esac
done
exec COMPILER \"$@\"
";
    Ok(TEXT.replace("COMPILER", &format!("'{}'", compiler.display())))
}

/// On Windows a `.bat` file that gives everything to us ([`assemble`]): batch files are no place to look at
/// arguments. One line: `cmd` reads a batch file line by line while it runs it.
#[cfg(windows)]
pub fn assembler(compiler: &Path) -> R<String> {
    let me = std::env::current_exe().map_err(|e| cc_lang::t!("where is the tool host? {e}"))?;
    Ok(format!("@\"{}\" assemble \"{}\" %*\r\n", me.display(), compiler.display()))
}

/// `cc-toolhost assemble <compiler> <arguments>`, from the `.bat` file: the compiler, with `-g` for a `.s` file.
pub fn assemble(args: &[String]) -> i32 {
    let [compiler, rest @ ..] = args else { return 2 };
    let source = rest.iter().any(|a| a.ends_with(".s") || a.ends_with(".S"));
    let mut c = Command::new(compiler);
    if source {
        c.arg("-g");
    }
    match c.args(rest).status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("error: cannot start {compiler}: {e}");
            1
        }
    }
}

/// Makes the assembler's file executable.
pub fn executable(file: &Path) -> R<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("{}: {e}", file.display()))
    }
    #[cfg(windows)]
    {
        let _ = file;
        Ok(())
    }
}

/// `cargo` or `cargo.exe`.
pub fn exe(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

/// A program of Windows itself (curl and tar are part of it since Windows 10): Git's `tar`, if it comes first in
/// `PATH`, reads `C:\...` as a computer `C`. As the SDK's `cargo-c64` does it.
pub fn system(name: &str) -> Command {
    match std::env::var_os("SystemRoot") {
        Some(root) if cfg!(windows) => Command::new(Path::new(&root).join("System32").join(exe(name))),
        _ => Command::new(name),
    }
}

/// The PC's own target, for the SDK's reference.
pub const PC: &str = if cfg!(windows) { "x86_64-pc-windows-msvc" } else { "x86_64-unknown-linux-gnu" };

/// What links the build scripts for the PC, found as rustc finds it: on Windows Microsoft's linker with the Windows
/// SDK's libraries (Visual Studio's C++ build tools). Every program of the SDK has a build script (`c64-expansion`'s).
#[cfg(windows)]
pub fn build_tools() -> bool {
    let Some(link) = find_msvc_tools::find_tool(PC, "link.exe") else { return false };
    let libs = link.env().into_iter().filter(|(k, _)| k.eq_ignore_ascii_case("LIB"));
    libs.flat_map(|(_, v)| std::env::split_paths(v).collect::<Vec<_>>()).any(|d| d.join("kernel32.lib").is_file())
}

/// On Linux the C compiler `cc`, which links them.
#[cfg(not(windows))]
pub fn build_tools() -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("cc").is_file()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_assembler_says_where_the_compiler_is() {
        let text = assembler(Path::new("/x y/mos-c64-clang")).unwrap();
        assert!(text.contains("/x y/mos-c64-clang"), "{text}");
        assert_eq!(text.lines().count(), if cfg!(windows) { 1 } else { 5 });
    }
}

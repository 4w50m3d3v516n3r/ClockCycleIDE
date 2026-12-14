//! The debugger's commands for the window. The work is done in `cc-debug`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cc_debug::{Bank, Bound, Breakpoint, CodeLine, Core, Kind, Notice, Program, Register, Session, Shown, Step};
use cc_project::write_safely;
use cc_proto::Built;
use cc_vice::Vice;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager};

use crate::State;
use crate::commands::{Emulator, R, S, host, project, text};

fn settings(dir: &Path) -> PathBuf {
    dir.join(".clockcycle/debug.json")
}

/// Breakpoints and watches. They belong to the window; this only keeps them.
#[tauri::command(async)]
pub fn debug_settings_load(s: S) -> R<serde_json::Value> {
    let b = std::fs::read(settings(&project(&s)?)).unwrap_or_default();
    Ok(serde_json::from_slice(&b).unwrap_or_default())
}

#[tauri::command(async)]
pub fn debug_settings_save(s: S, value: serde_json::Value) -> R<()> {
    write_safely(&settings(&project(&s)?), value.to_string().as_bytes()).map_err(text)
}

/// Something with the debugged program.
fn with<T: Send + 'static>(s: &State, f: impl FnOnce(&mut Core) -> cc_debug::Result<T> + Send + 'static) -> R<T> {
    // Not locked while it works: another command may come in between.
    let session = s.debugger.lock().unwrap().clone().ok_or("no program is being debugged")?;
    session.call(f).map_err(text)
}

fn end(s: &State) {
    let session = s.debugger.lock().unwrap().take();
    if let Some(x) = session {
        let _ = x.call(Core::detach);
    }
}

/// `options`: only the person's own code, and into interrupts.
type Options = (bool, bool);

fn begin(app: &AppHandle, s: &State, built: &Built, on: Channel<Notice>, with_new: bool) -> R<Session> {
    let (host, dir) = (host(app, s)?, project(s)?);
    let elf = host.to_local(&built.elf);
    let data = std::fs::read(&elf).map_err(|e| format!("{}: {e}", elf.display()))?;
    let program = Arc::new(data);
    let folder = host.to_host(&dir).map_err(text)?;
    end(s);
    *s.running.lock().unwrap() = Some(built.memory.symbols.clone());
    let connect = |v: &Vice| -> R<Session> {
        let program = Program::load(&program, &folder).map_err(text)?;
        let (on, app) = (on.clone(), app.clone());
        let tell = move |n: Notice| {
            // Like Visual Studio: the IDE comes to the front. Not in tests: somebody works there.
            if matches!(n, Notice::Stopped(_)) && std::env::var_os("CLOCKCYCLE_TEST").is_none() {
                for w in app.webview_windows().values().filter(|w| !w.is_focused().unwrap_or(true)) {
                    let _ = w.set_focus();
                }
            }
            let _ = on.send(n);
        };
        Session::start(program, |events| cc_debug::Vice::connect(v, events), tell).map_err(text)
    };
    let mut vice = s.vice.lock().unwrap();
    if !with_new {
        let running = vice.as_mut().is_some_and(Vice::is_running);
        return match &*vice {
            Some(v) if running => connect(v),
            _ => Err("no VICE is open that the IDE has started".into()),
        };
    }
    let emulator = Emulator::new(s, &dir)?;
    if let Some(mut v) = vice.take() {
        if emulator.fits(&mut v)
            && let Ok(session) = connect(&v)
        {
            v.show();
            *vice = Some(v);
            return Ok(session);
        }
        v.stop();
    }
    let session = connect(vice.insert(emulator.start(None)?));
    if session.is_err()
        && let Some(mut v) = vice.take()
    {
        v.stop();
    }
    session
}

/// Starts what `build` made under the debugger. `stop`: at the first line.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn debug_start(app: AppHandle, s: S, built: Built, stop: bool, breakpoints: Vec<Breakpoint>, options: Options, on: Channel<Notice>) -> R<Vec<Bound>> {
    let session = begin(&app, &s, &built, on, true)?;
    let file = host(&app, &s)?.to_local(built.d64.as_ref().unwrap_or(&built.prg));
    let bound = session
        .call(move |c| {
            c.options(options.0, options.1);
            let bound = c.set_breakpoints(breakpoints)?;
            c.launch(&file, stop)?;
            Ok(bound)
        })
        .map_err(text)?;
    *s.debugger.lock().unwrap() = Some(Arc::new(session));
    Ok(bound)
}

/// Debugs the program that runs already.
#[tauri::command(async)]
pub fn debug_attach(app: AppHandle, s: S, built: Built, breakpoints: Vec<Breakpoint>, options: Options, on: Channel<Notice>) -> R<Vec<Bound>> {
    let session = begin(&app, &s, &built, on, false)?;
    let done = session.call(move |c| {
        c.options(options.0, options.1);
        let bound = c.set_breakpoints(breakpoints)?;
        c.attach()?;
        Ok(bound)
    });
    if done.is_err() {
        let _ = session.call(Core::detach);
    }
    let bound = done.map_err(text)?;
    *s.debugger.lock().unwrap() = Some(Arc::new(session));
    Ok(bound)
}

/// `close`: with VICE. Otherwise the program runs on.
#[tauri::command(async)]
pub fn debug_end(s: S, close: bool) {
    end(&s);
    if close && let Some(mut v) = s.vice.lock().unwrap().take() {
        v.stop();
    }
}

#[tauri::command(async)]
pub fn debug_breakpoints(s: S, breakpoints: Vec<Breakpoint>) -> R<Vec<Bound>> {
    with(&s, |c| c.set_breakpoints(breakpoints))
}

#[tauri::command(async)]
pub fn debug_options(s: S, options: Options) -> R<()> {
    with(&s, move |c| {
        c.options(options.0, options.1);
        Ok(())
    })
}

#[tauri::command(async)]
pub fn debug_resume(s: S) -> R<()> {
    with(&s, Core::resume)
}

#[tauri::command(async)]
pub fn debug_pause(s: S) -> R<()> {
    with(&s, Core::pause)
}

#[tauri::command(async)]
pub fn debug_step(s: S, step: Step, instruction: bool) -> R<()> {
    with(&s, move |c| c.step(step, instruction))
}

#[tauri::command(async)]
pub fn debug_run_to(s: S, place: Kind) -> R<()> {
    with(&s, move |c| c.run_to(&place))
}

/// The variables of a function, and the static ones.
#[tauri::command(async)]
pub fn debug_variables(s: S, frame: usize) -> R<(Vec<Shown>, Option<String>, Vec<Shown>)> {
    with(&s, move |c| {
        let statics = c.statics()?;
        Ok(match c.variables(frame) {
            Ok(v) => (v, None, statics),
            Err(e) => (vec![], Some(e.to_string()), statics),
        })
    })
}

#[tauri::command(async)]
pub fn debug_children(s: S, path: String, frame: usize) -> R<Vec<Shown>> {
    with(&s, move |c| c.children(&path, frame))
}

#[tauri::command(async)]
pub fn debug_evaluate(s: S, text: String, frame: usize) -> R<Shown> {
    with(&s, move |c| c.evaluate(&text, frame))
}

#[tauri::command(async)]
pub fn debug_assign(s: S, path: String, value: String, frame: usize) -> R<Shown> {
    with(&s, move |c| c.assign(&path, &value, frame))
}

/// `value`: an expression, as everywhere.
#[tauri::command(async)]
pub fn debug_register(s: S, register: Register, value: String) -> R<()> {
    with(&s, move |c| {
        let n = c.number(&value)?;
        c.set_register(register, n)
    })
}

#[tauri::command(async)]
pub fn debug_read(s: S, bank: Bank, first: u16, count: usize) -> R<Vec<u8>> {
    with(&s, move |c| c.read(bank, first, count))
}

#[tauri::command(async)]
pub fn debug_write(s: S, bank: Bank, first: u16, data: Vec<u8>) -> R<()> {
    with(&s, move |c| c.write(bank, first, &data))
}

#[tauri::command(async)]
pub fn debug_address(s: S, text: String, frame: usize) -> R<u16> {
    with(&s, move |c| c.address_of(&text, frame))
}

#[tauri::command(async)]
pub fn debug_code(s: S, around: u16, before: usize, count: usize) -> R<Vec<CodeLine>> {
    with(&s, move |c| c.disassembly(around, before, count))
}

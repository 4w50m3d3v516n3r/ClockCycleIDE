//! `cc-toolhost <command> [--option value]...`: one job for the IDE, then it ends.
//!
//! `check`, `install`, `new`, `build` and `clean` answer with [`cc_proto::Event`]s on standard output.
//! Lines on standard error are for the output panel. When standard input closes, the job is
//! cancelled. `ra` becomes rust-analyzer, which speaks for itself. `assemble` is the assembler's
//! (see [`os::assembler`]).

mod analyzer;
mod build;
mod buildtools;
mod cache;
mod messages;
mod os;
mod small;
mod vice;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use cargo_c64::toolchain::{self, Toolchain};
use cc_proto::{Check, Event, Outcome, Template};

type R<T> = Result<T, String>;

pub struct Options(HashMap<String, String>);

impl Options {
    fn parse(args: &[String]) -> R<Options> {
        let mut m = HashMap::new();
        let mut it = args.iter();
        while let Some(k) = it.next() {
            let k = k.strip_prefix("--").ok_or_else(|| format!("unexpected: {k}"))?;
            m.insert(k.to_string(), it.next().ok_or_else(|| format!("--{k} needs a value"))?.clone());
        }
        Ok(Options(m))
    }

    fn get(&self, k: &str) -> R<&str> {
        self.0.get(k).map(String::as_str).ok_or_else(|| cc_lang::t!("--{k} is missing"))
    }

    fn path(&self, k: &str) -> R<PathBuf> {
        self.get(k).map(PathBuf::from)
    }
}

pub fn send(e: &Event) {
    println!("{}", serde_json::to_string(e).expect("plain data"));
}

/// The compiler where the SDK's own tool installs it, if it is there. Never downloads. Since the SDK's ADR 0076
/// each release has its folder (`build.rs` finds its name), before it all was in `mos`.
fn installed() -> Option<Toolchain> {
    let base = toolchain::cache().ok()?.join("mos").join(env!("CC_COMPILER_RELEASE"));
    let t = Toolchain { rust: base.join("rust"), sdk: base.join("llvm-mos") };
    let complete = t.rust.join("bin").join(os::exe("cargo")).exists() && t.sdk.join("bin").join(os::LINKER).exists();
    (base.join(".installed").exists() && complete).then_some(t)
}

pub fn compiler() -> R<Toolchain> {
    installed().ok_or_else(|| cc_lang::t!("the compiler for the C64 isn't installed yet"))
}

/// The compiler for programs that the debugger can read: [`os::assembler`] before the SDK's.
fn with_lines(t: Toolchain) -> R<Toolchain> {
    let tools = cache::folder()?.join("tools");
    let bin = tools.join("bin");
    let file = bin.join(os::LINKER);
    let text = os::assembler(&t.sdk.join("bin").join(os::LINKER))?;
    if std::fs::read_to_string(&file).ok().as_deref() != Some(text.as_str()) {
        std::fs::create_dir_all(&bin).map_err(|e| cc_lang::t!("cannot make the folder {}: {e}", bin.display()))?;
        // Not in one piece, another build could be starting it: under another name first.
        let new = bin.join(format!("new-{}", std::process::id()));
        write(&new, &text)?;
        os::executable(&new)?;
        std::fs::rename(&new, &file).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    // The SDK's other tools come behind it.
    let outer = std::env::var_os("PATH").unwrap_or_default();
    let path = std::env::join_paths(std::iter::once(t.sdk.join("bin")).chain(std::env::split_paths(&outer))).map_err(|e| e.to_string())?;
    // SAFETY: called before anything else starts.
    unsafe { std::env::set_var("PATH", path) };
    Ok(Toolchain { rust: t.rust, sdk: tools })
}

fn cargo_config(sdk: &Path) -> PathBuf {
    sdk.join(".cargo/config.toml")
}

fn check(o: &Options) -> R<Outcome> {
    let sdk = o.path("sdk")?;
    let sdk_problem = if !sdk.join("c64/Cargo.toml").exists() {
        Some(cc_lang::t!("there is no SDK in {}: the folder c64-rs of the SDK is needed, with the crate c64 in it", sdk.display()))
    } else if !cargo_config(&sdk).exists() {
        Some(cc_lang::t!("{} is missing", cargo_config(&sdk).display()))
    } else {
        None
    };
    let pictures = sdk.join("../cargo-c64/templates");
    let templates = cargo_c64::new::TEMPLATES
        .iter()
        .map(|t| Template {
            name: t.name.into(),
            about: t.about.into(),
            picture: std::fs::read(pictures.join(t.name).join("picture.png")).map(|b| messages::base64(&b)).unwrap_or_default(),
        })
        .collect();
    Ok(Outcome::Check(Check {
        version: cc_proto::VERSION,
        // The editor needs rust-analyzer, which comes with the compiler.
        compiler: installed().is_some_and(|t| analyzer::program(&t).is_some()),
        build_tools: os::build_tools(),
        sdk_problem,
        templates,
        cargo_config: cargo_config(&sdk).display().to_string(),
    }))
}

/// What the SDK's project doesn't have and the IDE needs.
const PROFILES: &str = "
# For the editor and the debugger: where each line of the source is in the program. The
# program on the C64 doesn't get bigger, also not with small = true.
debug = 2
";
const DEV: &str = "
# The editor's checks use the same settings: without optimisation this compiler fails.
[profile.dev]
panic = \"abort\"
opt-level = \"s\"
lto = true
codegen-units = 1
";

fn new(o: &Options) -> R<Outcome> {
    let sdk = o.path("sdk")?;
    let dir = cargo_c64::new::create(&o.path("parent")?, o.get("name")?, o.get("template")?, &sdk)?;
    let file = dir.join("Cargo.toml");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    write(&file, &with_profiles(&text)?)?;
    let ignore = dir.join(".gitignore");
    let text = std::fs::read_to_string(&ignore).unwrap_or_default();
    write(&ignore, &format!("{text}/build\n/.clockcycle\n"))?;
    Ok(Outcome::Created { dir: dir.display().to_string() })
}

fn write(p: &Path, t: &str) -> R<()> {
    std::fs::write(p, t).map_err(|e| cc_lang::t!("cannot write {}: {e}", p.display()))
}

/// Puts our settings behind the ones of `[profile.release]`.
fn with_profiles(manifest: &str) -> R<String> {
    let at = manifest.find("[profile.release]").ok_or_else(|| cc_lang::t!("the SDK's template has no [profile.release] any more"))?;
    let end = at + manifest[at..].find("\n\n").ok_or_else(|| cc_lang::t!("the SDK's template ends with [profile.release]"))? + 1;
    Ok(format!("{}{}{DEV}{}", &manifest[..end], &PROFILES[1..], &manifest[end..]))
}

/// Becomes rust-analyzer.
fn ra(o: &Options) -> R<Outcome> {
    let dir = o.path("dir")?;
    cache::use_for(&dir, "editor")?;
    let t = compiler()?;
    let program = analyzer::program(&t).ok_or_else(|| cc_lang::t!("rust-analyzer isn't installed yet"))?;
    // As for cargo: the settings of another Rust on this PC must not get in.
    let clean = t.cargo();
    let mut c = std::process::Command::new(&program);
    for (k, v) in clean.get_envs() {
        match v {
            Some(v) => c.env(k, v),
            None => c.env_remove(k),
        };
    }
    c.current_dir(dir);
    Err(cc_lang::t!("cannot start {}: {}", program.display(), os::become_program(c)))
}

fn run(args: &[String]) -> R<Outcome> {
    let [command, rest @ ..] = args else { return Err("which command?".into()) };
    let o = Options::parse(rest)?;
    // The IDE says when it speaks German: our messages follow it.
    cc_lang::set_german(o.get("lang").is_ok_and(|l| l == "de"));
    if command != "ra" {
        os::cancel_with_stdin();
    }
    match command.as_str() {
        "check" => check(&o),
        "install" => toolchain::ensure().and_then(|t| analyzer::ensure(&t)).map(|()| Outcome::Installed),
        "install-vice" => vice::ensure().map(|dir| Outcome::Vice { dir: dir.display().to_string() }),
        "install-build-tools" => buildtools::install().map(|()| Outcome::Installed),
        "new" => new(&o),
        "build" => {
            let dir = o.path("dir")?;
            cache::use_for(&dir, "program")?;
            let t = with_lines(compiler()?)?;
            let cleaning = std::thread::spawn(cache::clean);
            let yes = |k: &str| o.get(k).is_ok_and(|v| v == "yes");
            let built = build::build(t, &dir, &o.path("sdk")?, yes("d64"), yes("small"));
            let _ = cleaning.join();
            built.map(|b| Outcome::Built(Box::new(b)))
        }
        "clean" => {
            let dir = o.path("dir")?;
            cache::use_for(&dir, "program")?;
            build::clean(&compiler()?, &dir, &o.path("sdk")?).map(|()| Outcome::Cleaned)
        }
        "doc" => {
            let page = build::doc(&compiler()?, &o.path("sdk")?)?;
            Ok(Outcome::Documented { page: page.to_string_lossy().into_owned() })
        }
        "ra" => ra(&o),
        _ => Err(format!("unknown command {command}")),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "assemble") {
        std::process::exit(os::assemble(&args[1..]));
    }
    if std::env::var_os(cargo_c64::shrink::VARIABLE).is_some() {
        // A small build: cargo has started this instead of rustc, or rustc instead of the linker,
        // as with `cargo c64 build --small`. The linker's arguments may be in a file: see `small.rs`.
        let rustc = args.first().is_some_and(|a| Path::new(a).file_stem().is_some_and(|n| n == "rustc"));
        let done = if rustc {
            cargo_c64::shrink::between(&args)
        } else {
            small::link(&args).and_then(|done| if done { Ok(()) } else { cargo_c64::shrink::between(&args) })
        };
        if let Err(e) = done {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
        return;
    }
    let (event, code) = match run(&args) {
        Ok(result) => (Event::Done { result }, 0),
        Err(message) => (Event::Failed { message }, 1),
    };
    send(&event);
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options() {
        let a = |v: &[&str]| Options::parse(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(a(&["--dir", "/x y"]).unwrap().get("dir").unwrap(), "/x y");
        assert!(a(&["--dir"]).is_err());
        assert!(a(&["dir"]).is_err());
        assert!(a(&[]).unwrap().get("dir").is_err());
    }

    /// With the SDK's template as it is today.
    #[test]
    fn profiles_go_into_the_sdks_manifest() {
        let tmp = std::env::temp_dir().join(format!("cc-toolhost-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let sdk = cargo_c64::new::sdk();
        let o = Options(HashMap::from(
            [("sdk", sdk.to_str().unwrap()), ("parent", tmp.to_str().unwrap()), ("name", "my-game"), ("template", "hello")]
                .map(|(k, v)| (k.to_string(), v.to_string())),
        ));
        let Outcome::Created { dir } = new(&o).unwrap() else { panic!() };
        let m = std::fs::read_to_string(Path::new(&dir).join("Cargo.toml")).unwrap();
        let release = &m[m.find("[profile.release]").unwrap()..m.find("[profile.dev]").unwrap()];
        assert!(release.contains("overflow-checks = true") && release.contains("debug = 2"), "{m}");
        assert!(m.contains("\n[workspace]\n"), "{m}");
        assert!(std::fs::read_to_string(Path::new(&dir).join(".gitignore")).unwrap().contains("/build\n"));
        std::fs::remove_dir_all(&tmp).unwrap();
    }
}

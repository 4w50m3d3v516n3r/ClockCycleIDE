use std::path::Path;
use std::process::Command;

fn main() {
    let out = std::env::var("OUT_DIR").unwrap();
    let object = Path::new(&out).join("double.o");
    let lib = Path::new(&out).join("libown.a");
    let run = |c: &mut Command| assert!(c.status().unwrap().success());
    // On Windows the SDK's driver is a `.bat` file, which `Command` finds only by its full name.
    let assembler = if cfg!(windows) { "mos-c64-clang.bat" } else { "mos-c64-clang" };
    run(Command::new(assembler).args(["-c", "asm/double.s", "-o"]).arg(&object));
    let _ = std::fs::remove_file(&lib);
    run(Command::new("llvm-ar").arg("rcs").arg(&lib).arg(&object));
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-lib=static=own");
    println!("cargo:rerun-if-changed=asm");
}

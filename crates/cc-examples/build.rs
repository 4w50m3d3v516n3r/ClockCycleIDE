//! Puts every file of `examples/` into the program, so the IDE needs no folder of its own for them.

use std::path::{Path, PathBuf};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let root = root.canonicalize().expect("the folder examples");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = Vec::new();
    walk(&root, &mut files);
    files.sort();
    let mut out = String::from("/// Each file of `examples/`: its path with `/`, and its bytes.\npub static FILES: &[(&str, &[u8])] = &[\n");
    for f in &files {
        println!("cargo:rerun-if-changed={}", f.display());
        let name = f.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        out += &format!("    ({name:?}, include_bytes!({:?})),\n", f.display().to_string());
    }
    out += "];\n";
    std::fs::write(PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("files.rs"), out).unwrap();
}

fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        let (path, kind) = (e.path(), e.file_type().unwrap());
        let name = e.file_name().to_string_lossy().into_owned();
        // What a build or the IDE leaves behind belongs to no example.
        if name.starts_with('.') || name == "target" || name == "build" || name == "Cargo.lock" || name == "assets.rs" {
            continue;
        }
        if kind.is_dir() {
            println!("cargo:rerun-if-changed={}", path.display());
            walk(&path, files);
        } else {
            files.push(path);
        }
    }
}

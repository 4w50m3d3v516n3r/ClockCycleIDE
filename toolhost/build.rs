//! What the SDK's `cargo-c64` that we build against does, where its API doesn't say; read from its source.
//!
//! Which release of the compiler it installs: since the SDK's ADR 0076 each one has a folder of its own
//! (`mos/<release>`), before it there was one (`mos`). The SDK doesn't make the name public, and the IDE must know
//! the folder to say whether the compiler is there without downloading it.

fn main() {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../c64power/cargo-c64/src");
    let read = |name: &str| {
        let file = source.join(name);
        println!("cargo:rerun-if-changed={}", file.display());
        std::fs::read_to_string(&file).unwrap_or_default()
    };
    println!("cargo:rustc-env=CC_COMPILER_RELEASE={}", release(&read("toolchain.rs")));
    // `--small` with Rust 1.100 (the SDK's `shrink::smallest`), or with 1.87's settings.
    println!("cargo::rustc-check-cfg=cfg(sdk_smallest)");
    if read("shrink.rs").contains("pub fn smallest(") {
        println!("cargo:rustc-cfg=sdk_smallest");
    }
}

/// `const RELEASE: &str = "v1.100.1-mos.2";`, or nothing.
fn release(text: &str) -> &str {
    text.lines()
        .find_map(|l| l.trim().strip_prefix("const RELEASE: &str = \"")?.strip_suffix("\";"))
        .filter(|r| r.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c)))
        .unwrap_or("")
}

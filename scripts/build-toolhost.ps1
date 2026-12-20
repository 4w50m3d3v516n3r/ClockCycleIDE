# Builds the IDE's tool host and puts it where the IDE looks for it while it is being developed
# (app\src-tauri\resources). Needs rustup, which takes the toolchain from toolhost\rust-toolchain.toml,
# and the SDK in ..\c64power, which is only read.
param([switch]$Test)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
Push-Location "$root\toolhost"
try {
    if ($Test) {
        cargo fmt --check; if ($LASTEXITCODE -ne 0) { exit 1 }
        cargo test; if ($LASTEXITCODE -ne 0) { exit 1 }
        cargo clippy --all-targets -- -D warnings; if ($LASTEXITCODE -ne 0) { exit 1 }
    } else {
        cargo build --release; if ($LASTEXITCODE -ne 0) { exit 1 }
        New-Item -ItemType Directory -Force "$root\app\src-tauri\resources" | Out-Null
        Copy-Item "target\release\cc-toolhost.exe" "$root\app\src-tauri\resources\" -Force
        # An installer's build leaves its sidecar beside the IDE in target\release, and the IDE prefers that one:
        # a test run after a release would speak with the old tool host.
        if (Test-Path "$root\target\release\cc-toolhost.exe") { Copy-Item "target\release\cc-toolhost.exe" "$root\target\release\" -Force }
    }
} finally { Pop-Location }
exit 0

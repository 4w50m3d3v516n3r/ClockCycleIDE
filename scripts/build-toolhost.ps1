# Builds the IDE's Linux side in WSL and puts it where the app looks for it.
# Needs a Rust for Linux in WSL (https://rustup.rs) and the SDK in ..\c64power.
param([string]$Distro = "Ubuntu-24.04", [switch]$Test)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
$linux = (wsl.exe -d $Distro -e wslpath -a ($root -replace '\\', '/')).Trim()
$do = if ($Test) { "cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings" } else { "cargo build --release && mkdir -p ../app/src-tauri/resources && cp `$CARGO_TARGET_DIR/release/cc-toolhost ../app/src-tauri/resources/" }
wsl.exe -d $Distro --cd "$linux/toolhost" -e bash -lc "export CARGO_TARGET_DIR=~/.cache/clockcycle/toolhost; $do"
exit $LASTEXITCODE

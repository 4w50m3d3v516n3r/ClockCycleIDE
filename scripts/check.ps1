# All checks, as CI does them. With -All also those that need the tool host, the SDK in ..\c64power, the
# compiler for the C64 and VICE 3.10 (set CC_VICE to its folder if it isn't in the PATH). The compiler is
# installed where the IDE installs it, or where VICEBOOT_CACHE says; CLOCKCYCLE_CACHE moves the tool host's
# cache (built programs, rust-analyzer).
param([switch]$All)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot

function Invoke-Step([string]$Name, [string]$Folder, [scriptblock]$Do) {
    Write-Host "== $Name"
    Push-Location (Join-Path $root $Folder)
    try {
        & $Do
        if ($LASTEXITCODE -ne 0) { Write-Host "FAILED: $Name"; exit 1 }
    } finally { Pop-Location }
}

if ($All) {
    Invoke-Step "Tool host: tests" "." { & "$PSScriptRoot\build-toolhost.ps1" -Test }
    Invoke-Step "Tool host: build" "." { & "$PSScriptRoot\build-toolhost.ps1" }
}
if (-not (Test-Path "$root\app\node_modules")) { Invoke-Step "Packages" "app" { npm ci } }
Invoke-Step "Window: types" "app" { npm run check }
Invoke-Step "Window: tests" "app" { npm test }
Invoke-Step "Window: known holes in packages" "app" { npm audit --audit-level=high }
Invoke-Step "Window: build" "app" { npm run build }
Invoke-Step "The gallery's drawings, as scripts/diagrams draws them" "." { node scripts/diagrams.mjs --check }
Invoke-Step "Rust: format" "." { cargo fmt --all --check }
Invoke-Step "Rust: lint" "." { cargo clippy --workspace --all-targets -- -D warnings }
Invoke-Step "Rust: tests" "." { cargo test --workspace }
if ($All) {
    Invoke-Step "Compiler and VICE" "." { cargo test -p cc-build --test end_to_end -- --ignored --test-threads 1 }
    Invoke-Step "Debugger, compiler and VICE" "." { cargo test -p cc-debug --test with_vice -- --ignored }
    Invoke-Step "Debug adapter, compiler and VICE" "." { cargo test -p cc-dap --test with_vice -- --ignored }
    Invoke-Step "The examples in VICE, each on its fixed picture" "." { cargo test -p cc-examples --test vice -- --ignored --nocapture }
    Invoke-Step "Every lesson: its programs build, its exercise fails, its solution passes" "." { cargo test -p cc-learn --test courses -- --ignored --nocapture }
    Invoke-Step "The checker's C64 in VICE" "." { cargo test -p cc-learn --test machine -- --ignored }
    Invoke-Step "The MCP server, compiler and VICE" "." { cargo test -p cc-mcp --test protocol -- --ignored }
    Invoke-Step "The memory map's places as the SDK's sources have them" "." { cargo test -p cc-plan -- --ignored }
    Invoke-Step "Cycle counts as the SDK's comments have them" "." {
        $env:CC_6502_SDK = Join-Path (Split-Path $root) "c64power\c64-rs"
        cargo test -p cc-6502 --test sdk_cycles -- --ignored
    }
    Invoke-Step "The IDE itself: build" "app" { npx tauri build --no-bundle }
    Invoke-Step "The MCP server: build" "." { cargo build --release -p cc-mcp }
    Invoke-Step "The IDE itself: everything a user does" "app" { npm run e2e }
}
Write-Host "Everything is fine."

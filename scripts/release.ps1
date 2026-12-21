# The installer, as it is given to people: the IDE, its tool host, the MCP server for Claude, the C64 SDK, the manual and
# the courses.
# With -Thumbprint it is signed with that certificate (the one on the USB token): the IDE, cc-toolhost, cc-mcp, the
# uninstaller and the installer itself. Signing happens on this PC, never in CI. signtool comes from the Windows SDK.
#
#   scripts\release.ps1                          unsigned, to try it out
#   scripts\release.ps1 -Thumbprint 0123abcd...  signed; the token asks for its PIN
#
# Before: scripts\build-toolhost.ps1 (the tool host) and scripts\check.ps1 -All. The SDK in ..\c64power goes in as its
# last commit, the one the tool host was built from, with the website of the SDK's release before it.
param([string]$Thumbprint, [string]$TimestampUrl = "http://timestamp.digicert.com", [string]$SignCommand)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot

if (-not (Test-Path "$root\app\src-tauri\resources\cc-toolhost.exe")) {
    Write-Host "The tool host is missing: run scripts\build-toolhost.ps1 first"
    exit 1
}

# The courses go in as they are: changes that Claude proposed must be accepted or rejected first.
if (Get-ChildItem "$root\courses\.proposals" -ErrorAction SilentlyContinue) {
    Write-Host "Proposals wait in courses\.proposals: accept or reject them in the IDE first"
    exit 1
}

# The SDK as the IDE uses it: c64-rs, the templates' pictures for File > New Project, and rust-toolchain.toml for the
# SDK's reference. From Git, so that nothing built or changed there comes along; the SDK is only read. The tool host was
# built from the same commit: its templates and its builds fit this c64-rs.
#
# Its website (the guide, the API, the effects and the tools, in English and German) comes from the SDK's release that
# this commit is based on: building it takes the SDK's whole xtask, and the release checked every page and picture.
# The release's installer carries it: the SDK is appended to the program as a tar archive, its checksum (8 bytes), its
# length (8 bytes) and C64SDK\0\1 (the SDK's c64-sdk-setup/src/main.rs). Its SHA-256 is checked against SHA256SUMS.
function Get-SdkSite([string]$Tag, [string]$To) {
    $dir = "$root\target\sdk-release\$Tag"
    New-Item -ItemType Directory -Force $dir | Out-Null
    $name = "c64-sdk-$Tag-windows-setup.exe"
    $url = "https://github.com/4w50m3d3v516n3r/VICEBOOT/releases/download/$Tag"
    $curl = "$env:SystemRoot\System32\curl.exe"
    & $curl -fsSL --retry 3 -o "$dir\SHA256SUMS" "$url/SHA256SUMS"
    if ($LASTEXITCODE -ne 0) { Write-Host "Cannot download $url/SHA256SUMS"; exit 1 }
    $line = Get-Content "$dir\SHA256SUMS" | Where-Object { ($_ -split '\s+\*?')[1] -eq $name } | Select-Object -First 1
    if (-not $line) { Write-Host "The SDK's release $Tag names no $name in its SHA256SUMS"; exit 1 }
    $want = ($line -split '\s+')[0]
    $exe = Join-Path $dir $name
    if (-not ((Test-Path $exe) -and ((Get-FileHash $exe -Algorithm SHA256).Hash -eq $want))) {
        & $curl -fL --retry 3 -o "$exe.part" "$url/$name"
        if ($LASTEXITCODE -ne 0) { Write-Host "Cannot download $url/$name"; exit 1 }
        Move-Item -Force "$exe.part" $exe
    }
    $got = (Get-FileHash $exe -Algorithm SHA256).Hash
    if ($got -ne $want) { Remove-Item $exe; Write-Host "${name}: its SHA-256 is $got, SHA256SUMS says $want"; exit 1 }
    $bytes = [IO.File]::ReadAllBytes($exe)
    $n = [long]$bytes.Length
    if ($n -lt 24 -or [Text.Encoding]::ASCII.GetString($bytes, $n - 8, 6) -ne "C64SDK" -or $bytes[$n - 2] -ne 0 -or $bytes[$n - 1] -ne 1) {
        Write-Host "$name carries no SDK"; exit 1
    }
    $length = [BitConverter]::ToInt64($bytes, $n - 16)
    $tar = "$dir\sdk.tar"
    $file = [IO.File]::Create($tar)
    try { $file.Write($bytes, [int]($n - 24 - $length), [int]$length) } finally { $file.Close() }
    $unpacked = "$dir\unpacked"
    if (Test-Path $unpacked) { Remove-Item -Recurse -Force $unpacked }
    New-Item -ItemType Directory $unpacked | Out-Null
    & "$env:SystemRoot\System32\tar.exe" -xf $tar -C $unpacked doc
    if ($LASTEXITCODE -ne 0) { Write-Host "Cannot unpack the SDK's website from $name"; exit 1 }
    Remove-Item $tar
    if (-not (Test-Path "$unpacked\doc\en\api\index.html")) { Write-Host "$name has no website for the SDK"; exit 1 }
    Move-Item "$unpacked\doc" $To
    Remove-Item -Recurse -Force $unpacked
}

Write-Host "== The SDK"
$sdkRepo = Join-Path (Split-Path $root) "c64power"
$staged = "$root\target\sdk"
if (Test-Path (Join-Path $sdkRepo ".git")) {
    $parts = @("c64-rs", "cargo-c64/templates", "rust-toolchain.toml")
    $changed = git -C $sdkRepo --no-optional-locks status --porcelain -- @parts
    if ($LASTEXITCODE -ne 0) { exit 1 }
    if ($changed) {
        Write-Host "The SDK has changes that aren't committed: the installer would take its last commit, the tool host was built with them"
        $changed | ForEach-Object { Write-Host "  $_" }
        exit 1
    }
    $sdkVersion = git -C $sdkRepo --no-optional-locks describe --tags --always HEAD
    if (Test-Path $staged) { Remove-Item -Recurse -Force $staged }
    New-Item -ItemType Directory -Force $staged | Out-Null
    git -C $sdkRepo --no-optional-locks archive --format=zip -o "$root\target\sdk.zip" HEAD @parts
    if ($LASTEXITCODE -ne 0) { exit 1 }
    # Windows' own tar, which reads zip: Git's, if it comes first in PATH, takes E: for a computer.
    & "$env:SystemRoot\System32\tar.exe" -xf "$root\target\sdk.zip" -C $staged
    if ($LASTEXITCODE -ne 0) { exit 1 }
    Remove-Item "$root\target\sdk.zip"
    # What Setup shows: the release the SDK came from, and how far after it.
    [IO.File]::WriteAllText("$staged\version.txt", "$sdkVersion`n")
    $sdkTag = git -C $sdkRepo --no-optional-locks describe --tags --abbrev=0 HEAD
    if ($LASTEXITCODE -ne 0) { Write-Host "No release of the SDK before its last commit: git describe finds no tag (CI: fetch-depth 0)"; exit 1 }
    Get-SdkSite $sdkTag "$staged\doc"
} elseif ((Test-Path "$staged\version.txt") -and (Test-Path "$staged\c64-rs\.cargo\config.toml") -and (Test-Path "$staged\doc\en\api\index.html")) {
    # The PC that signs has no SDK: scripts\prepare-signing-pc.ps1 brought CI's copy, from the run of the tool host.
    $sdkVersion = (Get-Content "$staged\version.txt" -Raw).Trim()
} else {
    Write-Host "No SDK: neither $sdkRepo nor CI's copy in $staged (scripts\prepare-signing-pc.ps1 brings it)"
    exit 1
}
Write-Host "SDK $sdkVersion"

# Tauri takes a program of its own (a "sidecar") by the name with the PC's kind: it installs it beside the IDE as cc-mcp.exe.
# The tool host goes the same way, as cc-toolhost.exe.
Write-Host "== The MCP server"
Push-Location $root
try { cargo build --release -p cc-mcp; if ($LASTEXITCODE -ne 0) { exit 1 } } finally { Pop-Location }
$triple = (rustc -vV | Select-String '^host: (.+)$').Matches[0].Groups[1].Value
New-Item -ItemType Directory -Force "$root\app\src-tauri\binaries" | Out-Null
Copy-Item "$root\target\release\cc-mcp.exe" "$root\app\src-tauri\binaries\cc-mcp-$triple.exe" -Force
Copy-Item "$root\app\src-tauri\resources\cc-toolhost.exe" "$root\app\src-tauri\binaries\cc-toolhost-$triple.exe" -Force

$configs = @("src-tauri/tauri.release.json")
$signing = $null
if ($Thumbprint) {
    $signing = @{ certificateThumbprint = $Thumbprint; digestAlgorithm = "sha256"; timestampUrl = $TimestampUrl; tsp = $true }
} elseif ($SignCommand) {
    # Another tool, e.g. "osslsigncode sign ... %1"; %1 is the file.
    $signing = @{ signCommand = $SignCommand }
}
if ($signing) {
    # As a file: Windows PowerShell takes the quotation marks out of JSON that it gives to a program.
    $file = Join-Path ([IO.Path]::GetTempPath()) "clockcycle-signing.json"
    [IO.File]::WriteAllText($file, (@{ bundle = @{ windows = $signing } } | ConvertTo-Json -Depth 5))
    $configs += $file
}

Write-Host "== The installer"
Push-Location "$root\app"
try {
    $arguments = @("tauri", "build", "--bundles", "nsis") + ($configs | ForEach-Object { "--config"; $_ })
    & npx @arguments
    if ($LASTEXITCODE -ne 0) { exit 1 }
} finally { Pop-Location }

$version = (Get-Content "$root\app\src-tauri\tauri.conf.json" -Raw | ConvertFrom-Json).version
$installer = Get-Item "$root\target\release\bundle\nsis\ClockCycleIDE_${version}_*-setup.exe"
Write-Host ""
# Tauri copies the resources beside the IDE in target\release too. That copy shows that .cargo came along; then it goes,
# or the tests, which start the IDE there, would find an SDK beside it.
$beside = "$root\target\release\sdk"
$complete = (Test-Path "$beside\c64-rs\.cargo\config.toml") -and (Test-Path "$beside\c64-rs\c64\Cargo.toml") -and (Test-Path "$beside\version.txt") -and
    (Test-Path "$beside\doc\en\api\index.html") -and (Test-Path "$beside\doc\de\index.html")
if (Test-Path $beside) { Remove-Item -Recurse -Force $beside }
if (-not $complete) { Write-Host "The SDK beside the IDE is incomplete: the installer lacks it"; exit 1 }

Write-Host "Installer: $($installer.FullName)"
Write-Host "Size:      $([math]::Round($installer.Length / 1MB, 1)) MB"
Write-Host "SHA-256:   $((Get-FileHash $installer.FullName -Algorithm SHA256).Hash)"
Write-Host "SDK:       $sdkVersion"
if ($sdkTag) { Write-Host "Its site:  the release $sdkTag" }
# Tauri signs cc-mcp and cc-toolhost where it takes them from, in binaries.
$sidecars = @("cc-mcp", "cc-toolhost") | ForEach-Object { "$root\app\src-tauri\binaries\$_-$triple.exe" }
foreach ($f in @($installer.FullName, "$root\target\release\clockcycle-ide.exe") + $sidecars) {
    $s = Get-AuthenticodeSignature $f
    Write-Host ("Signature: {0,-12} {1}" -f $s.Status, (Split-Path $f -Leaf))
}
Write-Host "Next: the test on a clean PC, docs\RELEASE.md"

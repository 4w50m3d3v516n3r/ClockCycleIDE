<#
.SYNOPSIS
  Prepares a Windows PC to build and sign ClockCycleIDE's installer, and brings it up to date. Run it again at any time.

.DESCRIPTION
  Installs or updates, with winget: Git, the GitHub CLI, Node.js 22 (unless a newer one is there), Rust (rustup, stable, MSVC, the WebAssembly target),
  Visual Studio's C++ build tools and the Windows SDK with signtool. Then it signs in to GitHub if needed, clones or updates
  the repository, downloads the tool host that CI built for the same commit (no SDK needed) and installs the window's
  packages. At the end it lists the code-signing certificates it sees, with the thumbprint for release.ps1.

  The repository is private: copy this file to the PC (a USB stick will do), then, in a normal PowerShell window:

    powershell -ExecutionPolicy Bypass -File .\prepare-signing-pc.ps1

  Windows asks for administrator rights for Git, Node.js, the build tools and the SDK. The token's own driver (for example
  SafeNet Authentication Client) comes from the certificate's vendor and is not installed here.

.PARAMETER Folder
  Where the repository is or goes. Default: %USERPROFILE%\src\ClockCycleIDE

.PARAMETER SkipRepo
  Only the tools: no GitHub sign-in, no clone, no tool host, no packages.
#>
param(
  [string]$Folder = (Join-Path $env:USERPROFILE "src\ClockCycleIDE"),
  [switch]$SkipRepo
)

$ErrorActionPreference = "Stop"
$Repo = "4w50m3d3v516n3r/ClockCycleIDE"
$Notes = New-Object System.Collections.Generic.List[string]

function Write-Step([string]$Text) { Write-Host ""; Write-Host "== $Text" -ForegroundColor Cyan }

# A program, and stop if it fails: PowerShell doesn't for programs.
function Invoke-Program([string]$What) {
  $program, $arguments = $args
  & $program @arguments
  if ($LASTEXITCODE -ne 0) { throw "$What failed (exit code $LASTEXITCODE)" }
}

# What was installed a moment ago is only in the PATH of new windows: this one reads it again.
function Update-Path {
  $machine = [Environment]::GetEnvironmentVariable("Path", "Machine")
  $user = [Environment]::GetEnvironmentVariable("Path", "User")
  $env:Path = "$machine;$user"
  $cargo = Join-Path $env:USERPROFILE ".cargo\bin"
  if ((Test-Path $cargo) -and ($env:Path -notlike "*$cargo*")) { $env:Path = "$cargo;$env:Path" }
}

# Installs a package, or updates it if it is there. "Nothing to update" is no error.
function Install-Package([string]$Id, [string]$Name, [string]$Override) {
  Write-Host "$Name ($Id)"
  $common = @("--id", $Id, "--exact", "--source", "winget", "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity")
  & winget list --id $Id --exact --accept-source-agreements --disable-interactivity | Out-Null
  if ($LASTEXITCODE -eq 0) {
    & winget upgrade @common --silent
  } elseif ($Override) {
    & winget install @common --override $Override
  } else {
    & winget install @common --silent
  }
  $code = $LASTEXITCODE
  $ok = @(
    0,
    -1978335189,  # 0x8A15002B: no newer version
    -1978335135,  # 0x8A150061: already installed
    -1978334967,  # 0x8A150109: done, after a restart
    -1978335188   # 0x8A15002C: no update for this installer type: it is there
  )
  if ($ok -notcontains $code) { throw ("winget could not install $Name (exit code 0x{0:X8})" -f $code) }
  if ($code -eq -1978334967) { $Notes.Add("$Name wants Windows to restart before it is used.") }
}

Write-Host "Prepares this PC to build and sign ClockCycleIDE's installer." -ForegroundColor White

# --- winget ---------------------------------------------------------------------------------------------------------
Write-Step "winget"
if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
  throw "winget is missing. Install 'App Installer' from the Microsoft Store (or update Windows), then run this again."
}
winget --version

# --- The tools ------------------------------------------------------------------------------------------------------
Write-Step "Git, GitHub CLI, Node.js, rustup"
Install-Package "Git.Git" "Git"
Install-Package "GitHub.cli" "GitHub CLI"
# The window's build (Vite) needs Node.js 22.12 or newer. A newer one that is there stays: Node's installer refuses to put an
# older version over it.
Update-Path
$nodeVersion = $null
if (Get-Command node -ErrorAction SilentlyContinue) {
  try { $nodeVersion = [version]((node --version).Trim().TrimStart("v") -replace "-.*$", "") } catch { $nodeVersion = $null }
}
if ($nodeVersion -and $nodeVersion -ge [version]"22.12.0") {
  Write-Host "Node.js $nodeVersion is there: 22.12 or newer is enough"
  & winget list --id OpenJS.NodeJS.22 --exact --accept-source-agreements --disable-interactivity | Out-Null
  if ($LASTEXITCODE -eq 0) { Install-Package "OpenJS.NodeJS.22" "Node.js 22" }
} else {
  if ($nodeVersion) { Write-Host "Node.js $nodeVersion is too old" }
  Install-Package "OpenJS.NodeJS.22" "Node.js 22"
}
Install-Package "Rustlang.Rustup" "rustup"
Update-Path

# Rust for Windows (MSVC) needs Visual Studio's C++ compiler and linker.
Write-Step "Visual Studio's C++ build tools"
$installer = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer"
$vswhere = Join-Path $installer "vswhere.exe"
$vc = $null
if (Test-Path $vswhere) {
  $vc = & $vswhere -products * -latest -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
}
if ($vc) {
  # Visual Studio updates itself; Build Tools only if they are what has the compiler.
  Write-Host "There, in $vc"
  if ($vc -like "*BuildTools*") { Install-Package "Microsoft.VisualStudio.2022.BuildTools" "Build Tools 2022" }
} else {
  $vs = $null
  if (Test-Path $vswhere) { $vs = & $vswhere -products * -latest -property installationPath }
  if ($vs) {
    # A Visual Studio without C++: it gets the workload.
    Write-Host "Visual Studio in $vs gets the C++ build tools"
    Invoke-Program "Visual Studio Installer" (Join-Path $installer "setup.exe") modify --installPath $vs `
      --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended --passive --norestart
  } else {
    Install-Package "Microsoft.VisualStudio.2022.BuildTools" "Build Tools 2022" `
      "--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
  }
}

# Tauri finds signtool in the Windows SDK by itself.
Write-Step "signtool (Windows SDK)"
$kits = Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\bin"
$signtool = Get-ChildItem -Path $kits -Filter signtool.exe -Recurse -ErrorAction SilentlyContinue |
  Where-Object { $_.DirectoryName -like "*\x64" } | Sort-Object FullName | Select-Object -Last 1
if (-not $signtool) {
  Install-Package "Microsoft.WindowsSDK.10.0.26100" "Windows SDK"
  $signtool = Get-ChildItem -Path $kits -Filter signtool.exe -Recurse -ErrorAction SilentlyContinue |
    Where-Object { $_.DirectoryName -like "*\x64" } | Sort-Object FullName | Select-Object -Last 1
}
if (-not $signtool) { throw "The Windows SDK is installed, but signtool.exe isn't in $kits" }
Write-Host $signtool.FullName

Write-Step "Rust: stable for Windows (MSVC), and WebAssembly for the window's engine"
Update-Path
if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) { throw "rustup is installed but not in the PATH: open a new PowerShell window and run this again." }
Invoke-Program "rustup" rustup toolchain install stable-x86_64-pc-windows-msvc
Invoke-Program "rustup" rustup default stable-x86_64-pc-windows-msvc
Invoke-Program "rustup" rustup update stable
Invoke-Program "rustup" rustup target add wasm32-unknown-unknown
rustc --version
node --version
git --version

if ($SkipRepo) {
  Write-Step "Done (without the repository)"
  foreach ($n in $Notes) { Write-Host "Note: $n" -ForegroundColor Yellow }
  return
}

# --- GitHub ---------------------------------------------------------------------------------------------------------
Write-Step "GitHub"
# gh writes its answer to stderr; Windows PowerShell would take that for an error.
$ErrorActionPreference = "Continue"
& gh auth status *> $null
$signedIn = $LASTEXITCODE -eq 0
$ErrorActionPreference = "Stop"
if (-not $signedIn) {
  Write-Host "Sign in to GitHub: the repository and CI's files are private."
  Invoke-Program "gh auth login" gh auth login --hostname github.com --git-protocol https --web
}
# git pull uses the same sign-in.
Invoke-Program "gh auth setup-git" gh auth setup-git

# --- The repository -------------------------------------------------------------------------------------------------
Write-Step "The repository: $Folder"
if (Test-Path (Join-Path $Folder ".git")) {
  $changed = git -C $Folder status --porcelain
  if ($changed) {
    $Notes.Add("The repository has changes of its own: it was not updated. git -C `"$Folder`" status shows them.")
  } else {
    Invoke-Program "git switch" git -C $Folder switch master
    Invoke-Program "git pull" git -C $Folder pull --ff-only
  }
} else {
  New-Item -ItemType Directory -Force -Path (Split-Path $Folder) | Out-Null
  Invoke-Program "gh repo clone" gh repo clone $Repo $Folder
}
$sha = (git -C $Folder rev-parse HEAD).Trim()
Write-Host "Commit $sha"

# The tool host runs the compiler for every build. CI builds it against the SDK; it must belong to the same commit, because
# the IDE and the tool host speak cc-proto, which changes with both.
Write-Step "The tool host from CI"
$runs = (gh run list -R $Repo --workflow CI --branch master --status success --limit 50 --json databaseId,headSha | Out-String) | ConvertFrom-Json
$run = $runs | Where-Object { $_.headSha -eq $sha } | Select-Object -First 1
if (-not $run) {
  # A newer commit that CI hasn't finished yet: an older tool host fits if neither side of their language changed since.
  $run = $runs | Select-Object -First 1
  if (-not $run) { throw "CI has no successful run on master yet." }
  & git -C $Folder diff --quiet $run.headSha $sha -- toolhost crates/cc-proto
  if ($LASTEXITCODE -ne 0) {
    throw "CI hasn't finished commit $sha yet, and the tool host changed since its last success. Wait for the run (gh run list -R $Repo), then run this again."
  }
  Write-Host "CI hasn't finished $sha yet; the tool host of $($run.headSha) is the same."
}
$resources = Join-Path $Folder "app\src-tauri\resources"
$toolhost = Join-Path $resources "cc-toolhost.exe"
if (Test-Path $toolhost) { Remove-Item $toolhost -Force }
Invoke-Program "gh run download" gh run download $run.databaseId -R $Repo -n cc-toolhost -D $resources
Write-Host "Run $($run.databaseId): $toolhost"
# The SDK goes into the installer; this PC has none. CI's copy of the same run fits the tool host.
$sdk = Join-Path $Folder "target\sdk"
if (Test-Path $sdk) { Remove-Item -Recurse -Force $sdk }
Invoke-Program "gh run download" gh run download $run.databaseId -R $Repo -n sdk -D $sdk
Write-Host "SDK $((Get-Content (Join-Path $sdk 'version.txt') -Raw).Trim()): $sdk"

Write-Step "The window's packages"
Push-Location (Join-Path $Folder "app")
try { Invoke-Program "npm ci" npm ci --no-audit --no-fund } finally { Pop-Location }

# --- The token ------------------------------------------------------------------------------------------------------
Write-Step "Code-signing certificates"
$certificates = @(Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert -ErrorAction SilentlyContinue |
  Where-Object { $_.NotAfter -gt (Get-Date) })
if ($certificates.Count -eq 0) {
  $Notes.Add("No code-signing certificate is visible. Plug in the token (its driver from the vendor must be installed) and look with: Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert")
} else {
  $certificates | Format-Table @{ n = "Thumbprint"; e = { $_.Thumbprint } }, @{ n = "For"; e = { $_.GetNameInfo("SimpleName", $false) } }, @{ n = "Until"; e = { $_.NotAfter.ToString("yyyy-MM-dd") } } -AutoSize | Out-Host
}

Write-Step "Done"
foreach ($n in $Notes) { Write-Host "Note: $n" -ForegroundColor Yellow }
$thumbprint = "<thumbprint>"
if ($certificates.Count -eq 1) { $thumbprint = $certificates[0].Thumbprint }
Write-Host "To build and sign the installer:"
Write-Host "  cd `"$Folder`""
Write-Host "  scripts\release.ps1 -Thumbprint $thumbprint"

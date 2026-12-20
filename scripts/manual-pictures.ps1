# The manual's pictures are the end-to-end test's: run `scripts\check.ps1 -All` with CC_SHOTS set to a folder,
# then this script with that folder. It copies each picture the manual shows to its place in docs\manual\pictures.
# The German manual's: `npm run e2e` in app with CC_LANGUAGE=de and CC_SHOTS, then this script with -German: to pictures\de.
param([Parameter(Mandatory)][string]$Shots, [switch]$German)
$ErrorActionPreference = "Stop"
$to = Join-Path (Split-Path $PSScriptRoot) "docs\manual\pictures"
if ($German) { $to = Join-Path $to "de"; New-Item -ItemType Directory -Force $to | Out-Null }

# The test's name of a picture, and the manual's.
$pictures = [ordered]@{
    "2b-gallery"      = "gallery"
    "3-running"       = "run"
    "3b-explorer"     = "explorer"
    "4-hover"         = "hover"
    "5-problem"       = "problem"
    "8b-cycles"       = "cycles"
    "9-menu"          = "menu"
    "9b-find"         = "find"
    "9c-bookmarks"    = "bookmarks"
    "9d-options"      = "options"
    "11-debugger"     = "debugger"
    "12b-graphics"    = "graphics"
    "12c-modules"     = "modules"
    "13-breakpoint"   = "breakpoint"
    "14-sprites"      = "sprites"
    "14b-joined"      = "joined"
    "16-stage"        = "stage"
    "17-map"          = "memory"
    "18-map-editor"   = "maps"
    "19-preview"      = "preview"
    "22-image-editor" = "image"
    "23-convert"      = "convert"
    "26-fli"          = "fli"
    "26-tracker"      = "tracker"
    "27-effects"      = "effects"
    "31-lessons"      = "lessons"
    "32-review"       = "review"
    "33-german"       = "german"
}
$missing = @()
foreach ($p in $pictures.GetEnumerator()) {
    $from = Join-Path $Shots "$($p.Key).png"
    if (Test-Path $from) { Copy-Item $from (Join-Path $to "$($p.Value).png") -Force } else { $missing += $p.Key }
}
if ($missing) { Write-Host "Not in ${Shots}: $($missing -join ', ')"; exit 1 }
Write-Host "$($pictures.Count) pictures copied to $to"

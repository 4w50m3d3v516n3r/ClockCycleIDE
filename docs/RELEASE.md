# Releasing ClockCycleIDE

## The installer

On the PC with the code-signing token:

```powershell
scripts\build-toolhost.ps1                 # the tool host, if toolhost/, cc-proto or the SDK changed
$env:CC_VICE = "F:\bin\GTK3VICE-3.10-win64"
scripts\check.ps1 -All                     # everything, with the compiler and VICE
scripts\release.ps1 -Thumbprint <sha1>     # the token asks for its PIN
```

`release.ps1` builds `cc-mcp`, puts it and the tool host beside the IDE as sidecars (`app\src-tauri\tauri.release.json`), puts the
SDK in, and makes `target\release\bundle\nsis\ClockCycleIDE_<version>_x64-setup.exe`. The SDK is the last commit of `..\c64power`,
the one the tool host was built from: `c64-rs`, the templates' pictures and `rust-toolchain.toml`, from Git, with `version.txt`
naming it (`git describe`, as Setup shows it). The script stops while those parts have changes that aren't committed. The
SDK's website (guide and API, English and German) comes from the SDK's release before that commit: the script downloads its
`c64-sdk-<tag>-windows-setup.exe` from github.com/4w50m3d3v516n3r/VICEBOOT, checks it against the release's `SHA256SUMS` and takes
`doc` from the SDK appended to it (kept in `target\sdk-release`). CI checks the SDK out with its tags for this. With `-Thumbprint` Tauri signs the IDE, `cc-mcp.exe`,
`cc-toolhost.exe`, the uninstaller and the installer with `signtool` from the Windows SDK, SHA-256 with an RFC 3161 time stamp (`-TimestampUrl`, by
default DigiCert's). `-SignCommand "tool … %1"` takes another tool instead. At its end the script names the installer, its size,
its SHA-256, the SDK's version and the signature of each file: `Valid` is signed, `NotSigned` isn't.

### On a PC without the SDK

Only the tool host needs the SDK's source to be built. CI builds it on every push and keeps it as the artifact
`cc-toolhost`. `scripts\prepare-signing-pc.ps1` prepares such a PC and brings it up to date, as often as it is run: Git, the GitHub
CLI, Node.js 22, Rust with the WebAssembly target, Visual Studio's C++ build tools and the Windows SDK with `signtool`, all through
winget; then the GitHub sign-in, the repository (`%USERPROFILE%\src\ClockCycleIDE`, or `-Folder`), the tool host of the same
commit from CI with the SDK of that run and its website (the artifact `sdk`, into `target\sdk`, where `release.ps1` takes it) and
the window's packages. At its end it lists the code-signing certificates with their thumbprints. The repository
is private: copy the script to the PC, then

```powershell
powershell -ExecutionPolicy Bypass -File .\prepare-signing-pc.ps1
cd $env:USERPROFILE\src\ClockCycleIDE
scripts\release.ps1 -Thumbprint <sha1>
```

The token's driver (for example SafeNet Authentication Client) comes from the certificate's vendor. The tool host must belong to
the same commit as the rest, because the IDE and the tool host speak `cc-proto`: for a commit that CI hasn't finished, the script
takes an older one only if `toolhost/` and `cc-proto` haven't changed since.

`Get-ChildItem cert:\CurrentUser\My` shows the thumbprint of the certificate on the token while the token is plugged in.

CI makes the same installer unsigned for every push (`.github/workflows/ci.yml`, artifact `installer`). The script refuses to
build while Claude's proposals wait in `courses\.proposals`: the installer takes the courses as they are.

The version is in `app\src-tauri\tauri.conf.json`, `app\package.json` and the crates' `Cargo.toml`: all three change together.

## On a clean PC

M12 is done when this works on a Windows PC that has never seen the IDE: a new Windows 11 (or 10) installation, or a new user
on it, best a virtual machine whose state can go back. Write down the Windows version, how long each step took, and everything
that was unclear, wrong or slow.

1. **Install.** Start the installer. Signed, Windows names the publisher; unsigned, SmartScreen warns (**More info > Run
   anyway**). It needs no administrator. The IDE is in the Start menu and in `%LOCALAPPDATA%\ClockCycleIDE`, beside it
   `cc-mcp.exe`, `cc-toolhost.exe`, `sdk\`, `courses\` and `help\`.
2. **First start.** The Setup page says what is missing. Since M18 it needs no WSL: there is no Linux on the page. The SDK is
   green at once: the one that came with the IDE, with its version.
3. **Compiler.** **Download and install**: about 750 MB, a few minutes, 3.5 GB on the disk. Output shows each file; at the end
   the compiler is green.
4. **C++ build tools.** On a PC without Visual Studio they are missing. **Install**: Windows asks for administrator rights,
   Visual Studio's installer shows its progress; how long, and how much disk? At the end they are green.
5. **VICE.** **Download VICE 3.10**: about 50 MB, then it is green with its folder in `%LOCALAPPDATA%\clockcycle\vice`.
   Everything is green.
6. **A program.** **New project**, **hello**, **Create project**, Ctrl+F5: VICE shows the program. F9 in a line of `main.rs`
   and F5: the debugger stops there; F10 steps.
7. **The other editors.** **Project > Add New Sprites**, draw, F5: the sprite is in the program. The same once with a map, a
   picture and music (the tracker plays on the PC's sound device: is it heard?).
8. **Lessons.** **Help > Courses**, **Continue**: a quiz, then **Open the exercise**, **Build > Check Exercise**: it fails and
   says why; after the change the lesson asks for it passes.
9. **Help.** **Help > View Help** opens the manual in the browser, **C64 Hardware Reference** too. **SDK Guide** opens the SDK's
   website, **SDK Reference** its API at once, without rustup; its search and its tools (the sprite editor) work from the disk.
10. **German.** **Tools > Setup**, **Language: Deutsch**, start the IDE again: menus, dialogs and the lessons are German.
11. **Claude.** **Tools > Connect Claude**, **Copy for Claude Code**, run it in a terminal where Claude Code is installed;
    `claude mcp list` shows `clockcycle` connected. Ask Claude to build and run the project.
12. **Remove.** **Settings > Apps > ClockCycleIDE > Uninstall**: the folder is gone, with its SDK; projects,
    `%APPDATA%\com.clockcycle.ide` and what Setup downloaded (`%LOCALAPPDATA%\viceboot`, `%LOCALAPPDATA%\clockcycle`) stay, and
    so do the build tools, which **Settings > Apps** lists as Visual Studio Build Tools 2022.

## Publishing

Only when the clean PC passed and the release is approved: tag the commit (`v<version>`), push the tag, and make a GitHub
release with the signed installer and its SHA-256.

# Releasing ClockCycleIDE

## The installer

On the PC with the code-signing token:

```powershell
scripts\build-toolhost.ps1                 # the Linux side, if toolhost/ or cc-proto changed
$env:CC_VICE = "F:\bin\GTK3VICE-3.10-win64"
scripts\check.ps1 -All                     # everything, with the compiler and VICE
scripts\release.ps1 -Thumbprint <sha1>     # the token asks for its PIN
```

`release.ps1` builds `cc-mcp`, puts it beside the IDE as a sidecar (`app\src-tauri\tauri.release.json`) and makes
`target\release\bundle\nsis\ClockCycleIDE_<version>_x64-setup.exe`. With `-Thumbprint` Tauri signs the IDE, `cc-mcp.exe`, the
uninstaller and the installer with `signtool` from the Windows SDK, SHA-256 with an RFC 3161 time stamp (`-TimestampUrl`, by
default DigiCert's). `-SignCommand "tool … %1"` takes another tool instead. At its end the script names the installer, its size,
its SHA-256 and the signature of each file: `Valid` is signed, `NotSigned` isn't.

### On a PC without WSL

Only the tool host, the Linux half of every build, needs WSL. CI builds it on every push and keeps it as the artifact
`cc-toolhost`. `scripts\prepare-signing-pc.ps1` prepares such a PC and brings it up to date, as often as it is run: Git, the GitHub
CLI, Node.js 22, Rust with the WebAssembly target, Visual Studio's C++ build tools and the Windows SDK with `signtool`, all through
winget; then the GitHub sign-in, the repository (`%USERPROFILE%\src\ClockCycleIDE`, or `-Folder`), the tool host of the same
commit from CI and the window's packages. At its end it lists the code-signing certificates with their thumbprints. The repository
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
   `cc-mcp.exe`, `cc-toolhost`, `courses\` and `help\`.
2. **First start.** The Setup page says what is missing. Linux: open PowerShell as administrator,
   `wsl --install -d Ubuntu-24.04`, restart the PC, and let Ubuntu ask for a user name and password once.
3. **Compiler.** Back in Setup (**Tools > Setup**): Linux is green. **Download and install**: about 1.2 GB, some minutes.
4. **SDK.** Get the SDK (`git clone https://github.com/4w50m3d3v516n3r/VICEBOOT`, or its ZIP) and choose its folder `c64-rs`.
5. **VICE.** Get VICE 3.10 or newer for Windows from vice-emu.sourceforge.io, unpack it, choose its folder. Everything is green.
6. **A program.** **New project**, **hello**, **Create project**, Ctrl+F5: VICE shows the program. F9 in a line of `main.rs`
   and F5: the debugger stops there; F10 steps.
7. **The other editors.** **Project > Add New Sprites**, draw, F5: the sprite is in the program. The same once with a map, a
   picture and music (the tracker plays on the PC's sound device: is it heard?).
8. **Lessons.** **Help > Courses**, **Continue**: a quiz, then **Open the exercise**, **Build > Check Exercise**: it fails and
   says why; after the change the lesson asks for it passes.
9. **Help.** **Help > View Help** opens the manual in the browser, **C64 Hardware Reference** too, **SDK Reference** builds and
   opens the SDK's.
10. **German.** **Tools > Setup**, **Language: Deutsch**, start the IDE again: menus, dialogs and the lessons are German.
11. **Claude.** **Tools > Connect Claude**, **Copy for Claude Code**, run it in a terminal where Claude Code is installed;
    `claude mcp list` shows `clockcycle` connected. Ask Claude to build and run the project.
12. **Remove.** **Settings > Apps > ClockCycleIDE > Uninstall**: the folder is gone; projects and
    `%APPDATA%\com.clockcycle.ide` stay.

## Publishing

Only when the clean PC passed and the release is approved: tag the commit (`v<version>`), push the tag, and make a GitHub
release with the signed installer and its SHA-256.

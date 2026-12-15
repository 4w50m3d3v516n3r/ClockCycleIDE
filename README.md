# ClockCycleIDE

A desktop IDE for writing Commodore 64 programs in Rust. It is at its beginning: projects, editor, building, running in VICE,
the debugger, the sprite editor and the map editor work; see the [roadmap](docs/ROADMAP.md) for what comes next, and the [manual](docs/manual/README.md) for how to use it.

## Building it

You need Windows 11, WSL 2 with Ubuntu 24.04 and [Rust](https://rustup.rs) in both, Node.js 22, and the C64 SDK in a folder `c64power`
beside this one.

```powershell
scripts\build-toolhost.ps1     # the Linux side
cd app
npm ci
npx tauri dev                  # or: npx tauri build
```

`scripts\check.ps1` runs the tests.

## Licence

The IDE is under the GPL, version 3 or later ([LICENSE](LICENSE)). What becomes part of your C64 programs will be under MIT or
Apache-2.0, so your programs are yours.

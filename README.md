# ClockCycleIDE

**English** · [Deutsch](README.de.md)

An IDE for writing Commodore 64 programs in Rust, made like Visual Studio: real menus and toolbars, a debugger that knows the C64,
and editors for sprites, maps, pictures and music. Your programs run in VICE, and the IDE shows what happens in the C64 meanwhile.

![The debugger: a program stopped before line 14, the instructions that ran last with their cycles, and the C64's screen](docs/manual/pictures/graphics.png)

## What it has

**Write, build, run.** rust-analyzer completes names, explains what is under the mouse and shows mistakes while you type; F12 jumps
to where a name comes from, also into the SDK. F5 builds the program and starts it in VICE. The Size window shows what takes the
space, and the memory map where everything lies and what overlaps. In a `.s` file the margin counts each instruction's cycles.

![Built and running in VICE: what takes the program's space](docs/manual/pictures/run.png)

**The debugger.** Breakpoints on a line, when memory is used, or at a line of the picture, each with a condition and a hit count.
Steps by line or by instruction. Locals, Watch, Registers, Memory, Call Stack, Disassembly, the last 200 instructions, the VIC-II,
the SID and both CIAs register by register, and the picture with its sprites and characters as the C64 has them in its memory.

**Sprites and maps.** Draw sprites in hires or multicolor, animate them, and try them on a stage. Draw characters, put them
together into tiles and maps, and place objects with fields of their own. The IDE writes the Rust code that shows them.

![The sprite editor](docs/manual/pictures/sprites.png)

![The map editor with an object](docs/manual/pictures/maps.png)

**Pictures.** Multicolor, hires, PETSCII, FLI, AFLI and IFLI, and the modes of characters, with the C64's rules for colours in each
field. Lines, curves, gradients, layers, and photos converted with dithering. Files of Koala Painter, Art Studio, Doodle!, Amica
Paint, FLI Graph and AFLI-editor come in and go out, and a picture can become a C64 program of its own.

![An FLI picture in the image editor, and the memory map below](docs/manual/pictures/fli.png)

**Music.** A tracker with three voices, or six on two SIDs, instruments with wave, pulse and filter tables, and sound effects. What
you hear is the C64's own player on an emulated 6502 with reSID: the same bytes play in your program. Songs of GoatTracker 2,
SID Factory II and CheeseCutter 2 come in; a song goes out as a `.sid` file, too.

![The tracker, with a piano under the patterns](docs/manual/pictures/tracker.png)

**Examples.** 35 projects, each with a README that explains it with drawings: the basics, demo effects from raster bars to FLI,
VSP and a vector cube, and menus, forms and a database on two drives. **File > New Project** makes your own copy.

![The gallery of examples](docs/manual/pictures/gallery.png)

**Lessons.** Five courses about the C64 and the SDK. Each exercise is checked by building it and running it in a C64 that you don't
see.

![A lesson whose exercise isn't done yet](docs/manual/pictures/lessons.png)

**Claude.** The IDE comes with an MCP server: Claude can build and run your projects, look at the screen and the memory, and check
lessons.

**English and German.** The window, the messages, the manual, the hardware reference, the examples and the lessons.

The [manual](docs/manual/README.md) describes all of it.

## Installing

1. Download `ClockCycleIDE_<version>_x64-setup.exe` from the releases and start it. It installs the IDE for you alone, without
   administrator rights. The C64 SDK comes with it, with its guide and reference (**Help > SDK Guide**), and so do the manual,
   the courses and the MCP server for Claude.
2. The IDE opens on its Setup page. One click each gets what it can't bring along:
   - **the compiler** for the C64, about 750 MB, once;
   - **Microsoft's C++ build tools**, which Rust needs on Windows: Windows asks once for administrator rights;
   - **VICE 3.10**, the emulator that runs your programs, from its makers' page.
3. **File > New Project**, then F5.

Windows 10 or 11. No WSL, and nothing to set up by hand. A VICE or an SDK of your own can be chosen on the Setup page instead.

## Building it

You need Windows 11, [Rust](https://rustup.rs), Node.js 22, and the C64 SDK in a folder `c64power` beside this one. No WSL: the
IDE's Setup installs the SDK's compiler for Windows.

```powershell
scripts\build-toolhost.ps1     # the tool host, against the SDK
cd app
npm ci
npx tauri dev                  # or: npx tauri build
```

`scripts\check.ps1` runs the tests, `scripts\release.ps1` makes the installer with the SDK in it.

## Licence

The IDE is under the GPL, version 3 or later ([LICENSE](LICENSE)). What becomes part of your C64 programs is under MIT or
Apache-2.0, so your programs are yours.

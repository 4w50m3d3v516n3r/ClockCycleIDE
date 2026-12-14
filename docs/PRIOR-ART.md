# Prior art

What to learn from existing tools. Not a list of things to copy.

**Evidence.** Entries marked ✔ were checked on 2026-12-14 against the project's repository, documentation or source.
The others come from general knowledge of the tools, and should be confirmed by using them before we design the matching editor.
Versions and licences in the table were read from GitHub the same day.

| Tool | State | Licence |
|---|---|---|
| VS64 | 2.8.3, 2026-11-28 | see repository |
| C64 Studio | 8.5, 2026-09-19 | see repository |
| Retro Debugger | 1.0.0, 2026-06-03 | unclear wording in its README |
| SID Factory II | 2026-03-14 | not recognised by GitHub |
| CheeseCutter | active 2026 | GPL-2.0 |
| SID-Wizard (mirror) | 1.9.7, 2026-06-26 | not recognised by GitHub |
| GoatTracker 2 (mirror) | last push 2022 | GPL-2.0 |
| Pixcen | last push 2025-06 | GPL-3.0 |

## The closest competitor: VS64 ✔

The spec does not list it, but this VS Code extension already overlaps with a good part of our plan. According to its README it has:

- **rust-mos support**, next to ACME, Kick Assembler, cc65, llvm-mos C++, Oscar64 and BASIC
- a resource compiler for sprites, charsets, tiles, maps, bitmaps and SID files, which reads SpritePad, CharPad, SpriteMate and Koala
- debugging in its own 6502 emulator and in VICE through the binary monitor

**What this means for us.** "Rust on the C64 with a VICE debugger" is not unique. What VS64 does not offer is an SDK behind
it: its resources become data, ours should become typed objects that a beginner can use in one line. Editors that know the
hardware's limits, music, a memory planner and lessons are also ours to win. Our DAP server keeps VS Code users welcome.

## IDEs

**C64 Studio.** Loved for having everything in one window: assembler, sprite, charset, map and screen editors, and a VICE debugger.
*Better through the SDK:* its editors export bytes that you wire up yourself. Ours should write a module and show the line that uses it.

**CBM prg Studio.** Loved by BASIC and assembly beginners for its built-in editors and gentle start, on many Commodore machines.
*Better:* guided lessons with automatic checks, in place of documentation only.

**Relaunch64.** Loved for being small and working with any assembler. It is a reminder that fast start-up and an editor that
stays out of the way matter. *Better:* one tested toolchain instead of user-configured scripts.

**VS Code with Kick Assembler extensions.** Loved for a modern editor and for Kick Assembler's scripting, which generates
tables and imports pictures at build time. *Better:* Rust's `const fn` fills that role, and the SDK uses it already. We can show
its result and its size next to the code.

## Debuggers

**Retro Debugger** (formerly C64 Debugger) ✔. The benchmark for *seeing* the machine: live memory map, picture view
with a locked raster position, a timeline you can rewind, watches, and 1541 views. Version 1.0.0 added an MCP server and
C64 Ultimate support, and it has had a WebSocket interface since 0.64.70.
- *Learn:* visualise memory access live, let the user click a pixel and see the code that drew it, and rewind.
- *Better:* it works on symbols. We have types, struct fields and inlined frames from DWARF.
- *Limit:* rewind needs the emulator in-process. Over VICE's monitor we only get CPU history and snapshots. Offering "open in
  Retro Debugger" is cheaper than competing on this.

**VICE's monitor** ✔. Exact and complete: conditional checkpoints, raster line and cycle as conditions, CPU history, memory banks.
*Better:* no command syntax to learn. A missing pair of parentheses silently changes what a condition means, so the IDE should build them.

## Graphics

**SpritePad and CharPad.** The de-facto standards. Loved for overlays, animation, tile and map workflow, and per-character materials.
- Their formats matter more than the programs. The author says the CharPad formats 1 to 7 are described in the help files that
  come with it ✔. I found no public specification of the newest versions, so we need those help files and real sample files.
- *Better:* flags become typed values in Rust, and the multiplexer warning knows the program's real layout.

**Multipaint.** Loved for one consistent tool across many 8-bit machines, with the colour limits applied while you draw ✔.
*Better:* show which cell breaks the rule and offer the smallest repair.

**Pixcen.** Loved by C64 artists for being close to the hardware and quick. *Better:* layers, dithered gradients and import with
per-cell optimisation.

**Project One.** A C64 painting and conversion tool for Windows, known for its many modes. My search found no usable documentation ✔,
so this entry needs your help if it matters to you.

**RECOIL** ✔ is not in the spec, but it reads a very large number of retro picture formats and is maintained (7.0.0, October 2026).
Use it as an independent referee for our format tests.

## Music

**GoatTracker 2** ✔. The reference for our workflow: orderlists, patterns, and wave, pulse, filter and speed tables on one screen.
Its `.sng` format (`GTS5`) is fully documented in its readme, section 6, so import and tested export are realistic.
*Better:* it plays through a PC reimplementation of the player and relocates the 6502 player at export. We run the real player all the time.

**SID-Wizard.** Runs on the C64 itself. Loved for its sound and instrument features and for a documented player. *Better:* the same
depth with a mouse, MIDI and undo.

**SID Factory II.** Loved because it also runs the **real 6502 driver** in an emulated machine, with interchangeable drivers that
describe their own tables. This is the closest relative of our engine, and the driver description is worth studying.
Because instruments depend on the driver, import can only be good for drivers we know.

**CheeseCutter.** Loved for speed and simplicity with one fixed, good player. *Learn:* one excellent player beats many options.

## What we take from this

1. **From data to typed objects** is the gap nobody fills. Every editor should end in a line of Rust that works.
2. **Real player, real limits.** SID Factory II proves the approach for music. Apply it to pictures and sprites as well.
3. **Speed and keyboard first.** The tools people love start at once and never block.
4. **Be a good neighbour.** Read and write the common formats, expose DAP, and hand over to Retro Debugger where it is stronger.
5. **Study licences before code.** Most music tools are GPL or unclear. Use documentation and files, not their source, for anything
   that ends up in the permissively licensed SDK.

## Sources

- VS64: <https://github.com/rolandshacks/vs64>
- C64 Studio: <https://github.com/georgrottensteiner/C64Studio>
- Retro Debugger: <https://github.com/slajerek/RetroDebugger> and its releases page
- CharPad format statement: <https://subchristsoftware.itch.io/c64-pro-editions/comments>
- Multipaint: <https://drterrorz.itch.io/multipaint> · Pixcen: <https://github.com/Hammarberg/pixcen>
- RECOIL: <https://recoil.sourceforge.net/news.html>
- GoatTracker 2: readme of version 2.77 (installed on this PC), <https://github.com/leafo/goattracker2>
- SID Factory II: <https://github.com/Chordian/sidfactory2> · CheeseCutter: <https://github.com/theyamo/CheeseCutter>
- SID-Wizard: <https://github.com/anarkiwi/sid-wizard>

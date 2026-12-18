# Architecture

Approved on 2026-12-14. The SDK is used unchanged (spec, rule 9). Evidence for the SDK and debugger statements is in [SDK-INVENTORY.md](SDK-INVENTORY.md).

## 1. Decisions in short

| Topic | Decision | Why |
|---|---|---|
| Core | Rust workspace, no UI code in it | testable without a window; the CLI, DAP and MCP servers reuse it |
| Shell | Tauri 2 with TypeScript | the spec's default, and I found no reason to change it |
| Window | menu bar, toolbars and tool windows as in Visual Studio; no command palette | the user's rule. One list of commands (`app/src/lib/commands.ts`) feeds menus, toolbars and shortcuts |
| Code editor | Monaco | inlay hints, peek and a **diff view** are built in. We need the diff view to review Claude's edits |
| Compiler | behind a *toolchain host*: `cc-toolhost.exe` beside the IDE, built against the SDK's `cargo-c64`, with the compiler the SDK pins (rust-mos-sync 1.100) | it was WSL2 until M18, while the compiler was Linux-only; the SDK made the same step (its ADR 0076) |
| Emulator | VICE 3.10 or newer, as its own process | CPU history is new in 3.10; its GPL code stays separate |
| SID sound | `resid-rs` first, `libresidfp` as the alternative | pure Rust, 6581 and 8580, simple build |
| 6502 assembly | own two-pass assembler in `cc-6502` for the music player, not the SDK's `llvm-mc` | the IDE joins the player and a song's tables in 5 ms, also in the window's engine, without the tool host. Only the player's simple syntax is needed (decided in M6) |
| Licence | **IDE: GPL-3.0-or-later.** C64-side player: MIT or Apache-2.0 | both SID engines are GPL, see §9 |
| Build tool | use `cargo-c64` as a library, don't replace it | one way to build, the same as on the command line |
| Help | in the browser, as Visual Studio's: the manual and the hardware reference rendered from Markdown (`pulldown-cmark`); the SDK's reference from the PC's rustdoc (rustup) | rust-mos has no rustdoc; the SDK builds its own docs the same way (decided in M10) |
| Examples | complete projects in `examples/`, built into the IDE by `cc-examples`; tested in stock VICE with `-limitcycles` and `-exitscreenshot` | the same picture on every run, no monitor needed (decided in M10) |
| Lessons | Markdown with TOML front matter in `courses/`, one `## ` heading per step; an exercise is a project with a `check.toml`. Checked in a VICE that nobody sees, stopped at line 0 of each frame through the binary monitor | the same text is the lesson, the diff Claude proposes and what a person reviews; frames counted from the program's start make a check the same on every run (decided in M11) |
| Languages | English and German. The window's texts are one object (`strings.ts`), the German one has its type (`strings.de.ts`), chosen before the window's modules load. A lesson's translation is a file beside it (`NN-id.de.md`), held to the same steps, code and answers by `cc-learn`; it falls back to English if it doesn't fit. The Rust side writes `cc_lang::t!("English {x}")` and finds the German in the crate's `de.toml` while it compiles; the backend, the WebAssembly engine and the tool host (`--lang de`) are told the language. The manual and the hardware book have a `README.de.md` beside them, with the same headings and pictures. MCP and DAP, and the code the IDE writes into projects, stay English | a missing text is a compile error, a lesson can't drift from its translation (decided in M12); a missing German message too (M16) |
| Installer | NSIS for the user alone, no administrator; `cc-mcp.exe`, the courses, Help and the tool host beside the IDE. Signed on the PC with the token, unsigned in CI (`scripts/release.ps1`) | the spec: signing on the user's machine (decided in M12) |
| MCP | `cc-mcp`, newline-delimited JSON-RPC on standard input and output, no SDK of its own: the IDE's crates and settings. Changes to lessons are proposals in `courses/.proposals/`, accepted in the IDE's diff view | the spec: never a silent overwrite (decided in M11) |

## 2. Processes

```mermaid
flowchart LR
  subgraph Windows
    UI["Webview<br/>Monaco, canvas editors"]
    APP["IDE backend (Rust)<br/>project, assets, audio, debugger"]
    VICE["VICE x64sc 3.10+"]
    DAP["cc-dap<br/>for other editors"]
    MCP["cc-mcp<br/>for Claude"]
  end
  subgraph Tools["%LOCALAPPDATA%"]
    HOST["cc-toolhost<br/>wraps cargo-c64"]
    RA["rust-analyzer"]
    MOS["rust-mos-sync + llvm-mos"]
  end
  UI <-->|"Tauri IPC"| APP
  APP <-->|"JSON lines over stdio"| HOST
  APP <-->|"LSP over stdio"| RA
  HOST --> MOS
  APP <-->|"binary monitor, TCP 127.0.0.1"| VICE
  DAP -->|"same crates"| VICE
  MCP <-->|"local connection"| APP
```

- **Webview:** display and input only. It never touches files or processes.
- **Backend:** owns all state. Long work runs as *jobs* with progress and cancel.
- **`cc-toolhost`:** a small program beside the IDE (an installer's sidecar, as `cc-mcp`). It calls the `cargo-c64` library
  and reports diagnostics, sizes and the ELF path as JSON. It installs the compiler the SDK pins with the SDK's own
  `toolchain::ensure` (`%LOCALAPPDATA%\viceboot\mos\<release>`; `build.rs` reads the release's name from the SDK's source), and
  rust-analyzer, which rust-mos-sync lacks, from a pinned release with its SHA-256. Until M18 it was a Linux program in WSL; it still
  builds for Linux.
- **A job is cancelled** by closing the tool host's standard input. Everything it started is in a job object that Windows ends with
  it (on Linux: its process group), also when the IDE ends or crashes, so nothing keeps running.
- **The assembler writes line numbers** only with `-g`, which the SDK doesn't give it: the tool host puts a `mos-c64-clang.bat` of
  its own first in `PATH`, which calls the tool host (`cc-toolhost assemble`), which adds `-g` for `.s` files.
- **Two target folders** per project, in `%LOCALAPPDATA%\clockcycle\target`: `build`, and `editor` for rust-analyzer. With one,
  they would wait for each other.
- **Paths are written with `/`** also on Windows (`E:/src/game/src/main.rs`), in the folder without links: the window puts paths
  together with `/`, and Windows takes them. The compiler writes `\`; the tool host's messages and `cc-dwarf` turn it into `/`.
  Monaco makes `/e:/src/…` of such a path in a URI; `hostPath` in `format.ts` turns it back.
- **VICE** runs on Windows, in its own window. The IDE binds the monitor to 127.0.0.1 on a free port, because the protocol has no password.

**Files.** Projects live where the person puts them, build output in `%LOCALAPPDATA%\clockcycle`.

## 3. Crates

```mermaid
flowchart TD
  app["cc-app (Tauri)"] --> project & build & dbg & assets & audio & learn
  cli["cc-cli"] --> build & assets
  dap["cc-dap"] --> dbg
  mcp["cc-mcp"] --> project & build & learn & examples & formats
  mcp --> vice
  build["cc-build"] --> project["cc-project"]
  build --> assets["cc-assets"]
  formats["cc-formats"] --> assets
  formats --> vic["cc-vic"]
  assets --> vic
  web["cc-web (WebAssembly)"] --> assets & paint["cc-paint"]
  web --> cpu
  app --> web
  app --> examples["cc-examples"] --> project
  app --> plan["cc-plan"] --> elf
  dbg["cc-debug"] --> elf["cc-dwarf"]
  dbg --> vice["cc-vice"]
  audio["cc-audio"] --> sid["cc-sid"]
  audio --> assets
  sid --> cpu["cc-6502"]
  learn["cc-learn"] --> build & vice
```

| Crate | Contents |
|---|---|
| `cc-project` | project file, autosave and recovery |
| `cc-build` | tool host client, incremental asset build, size report |
| `cc-assets` | source formats, conversion, generation of Rust modules |
| `cc-plan` | the 64 KB: what a program takes, where the SDK puts graphics, what can't work |
| `cc-formats` | files of other programs: PNG, bytes and SPD since M3; CTM, Koala, Art Studio, Doodle since M4 and M5; GoatTracker 2, SID Factory II and CheeseCutter songs since M7 |
| `cc-vic` | VIC-II modes, palettes, cell rules. The one place that knows what is legal |
| `cc-paint` | drawing engine: only dots, no colours |
| `cc-web` | the editors' engine as WebAssembly: `cc-assets`, `cc-paint` and the cycle counts behind one function |
| `cc-examples` | the gallery: `examples/*/` with their `example.toml`, into a new project with the disk's files in `Cargo.toml` and `small` in `project.toml`; `tests/vice.rs` builds and runs each |
| `cc-6502`, `cc-sid`, `cc-audio` | CPU core with every opcode and its cycles, an assembler, the cycles of each line of a `.s` file for the editor's margin (`timing.rs`); SID with register log, a small C64 for SID files (`c64.rs`), PSID and RSID (`file.rs`), what a player does (`analyse.rs`); the engine, output through `cpal`, MIDI through `midir`, WAV |
| `cc-dwarf`, `cc-vice`, `cc-debug` | DWARF reader (`gimli`), monitor client, debugger logic |
| `cc-dap`, `cc-mcp`, `cc-cli` | thin programs around the core. `cc-mcp`: `tools.rs` has the tools, `sdk.rs` the SDK's inventory from its rustdoc pages |
| `cc-learn` | courses and lessons (`lesson.rs`, `library.rs`), what an exercise must do (`check.rs`) and the C64 that checks it (`machine.rs`), progress and badges, proposals and their diff, the drift check (`drift.rs`) |
| `cc-lang`, `cc-lang-macros` | the language of messages: `t!` and `s!` take the English text, and the German from the crate's `de.toml` at compile time; `set_german` switches. `tests/tables.rs` checks that every German text is used |

**C64-side crates.** What the SDK does not offer, and we may not add there, lives in `c64/` in this repository: sprite sets and multiplexer,
richer tiles, extra picture formats, the music player. These crates use only the SDK's public API and are MIT or Apache-2.0, because they
end up in users' programs. Names start with `cc64-`, so they can't be confused with SDK crates.

**The SDK folder is read-only for us.** Builds use it as a path dependency and write all output elsewhere. A CI check compares the SDK's
`git status` before and after a build.

**Parallel work** (for subagents) is safe in `cc-formats`, `cc-6502`/`cc-sid` and `cc-vic`: they have small interfaces and no shared state.

## 4. Editors and IPC

Drawing must feel instant, so a brush stroke cannot wait for a round trip to the backend. The engine (`cc-web`) runs **in the webview as
WebAssembly**.

**The text of the file is the truth.** An editor for sprites holds no document of its own, and neither does the backend. The file is open as a
text model, as code is. The engine remembers nothing:

1. It reads the text into a sheet, which the window shows.
2. An edit (`{"op": "dots", …}`) gives the lines of the text that become others.
3. They go into the text model as one step.

So undo, unsaved changes, autosave, recovery after a crash, and files that another program changes work as for code, with the same code. F7
shows the text, and both views are always the same. This replaces the first idea, a document with commands and a journal in the backend.

*Measured in the real window (M3's design test):*

| | Time |
|---|---|
| Loading the engine (444 KB) | 12 ms, once |
| One step of a brush stroke | under 0.2 ms, 0.9 ms at worst |
| Reading a file with 256 frames (295 KB of text) | 7 ms |
| An edit in that file | 6 ms, 11 ms in the worst of 100 cases |

**Pictures are text, too (decided in M5).** A `*.picture.ron` has one line per row of dots, one hex digit (the colour) per dot; PETSCII
has 25 lines of 40 times character and colour. Measured in the engine with a line across the whole picture, the median of 50 and the worst:

| | Text | Reading | An edit | A step of a stroke, without text |
|---|---|---|---|---|
| Multicolor, 160 x 200 | 34 KB | 0.6 ms (1.3) | 0.5 ms (0.8) | 0.4 ms (0.8) |
| Hires, 320 x 200 | 65 KB | 0.9 ms (1.8) | 0.7 ms (1.4) | 0.7 ms (1.3) |
| PETSCII, 40 x 25 | 4 KB | 0.1 ms | 0.2 ms | under 0.1 ms |

That is far below a frame, so the folder with PNG layers of the first draft (§5) isn't needed, and pictures get undo, recovery and diffs
like everything else. While the button is down, a stroke is drawn on what the window shows (`drawPicture`); the text changes once, when
it is let go. Layers come with M9 and will need more thought: 4 layers of hires would be 260 KB of text.

Converting a photo is the one slow thing: 70 to 130 ms for a photo of 1600 x 1067 (the longest side is cut to 1600 first). It runs in the
backend (`cc-vic::convert`), which keeps the photo while the dialog is open, so a slider sends only the settings. A newer conversion
stops an older one.

## 5. Project format

```text
my-game/
  Cargo.toml          as cargo-c64 makes it; still builds without the IDE
  project.toml        IDE settings
  src/main.rs
  src/assets.rs       generated, "do not edit", checked in
  assets/
    player.sprites.ron
    world.tiles.ron   characters, tiles, maps and their objects
    title.picture.ron one hex digit per dot (M5; see §4)
    theme.song.ron
  .clockcycle/        unsaved work, the debugger's marks (not in git)
```

```toml
format = 1

[target]
output = ["prg", "d64"]

[memory]
config = "io-kernal"
layout = "text"

[vice]
model = "pal"
```

- **No setting exists twice.** `Cargo.toml` keeps what `cargo-c64` reads (disk name, disk files). It rejects unknown keys, so
  everything else goes into `project.toml`.
- **Where the SDK is** stands in `Cargo.toml` (the path of the crate `c64`) and, for new projects, in the IDE's own settings.
  Those are in `%APPDATA%\com.clockcycle.ide\settings.json`, with a copy of VICE's settings beside them, so that the IDE never
  changes the person's own VICE.
- M1 reads `format`, `[target]` and `[vice]`. Unknown keys are errors, so a typing mistake is noticed.
- **Assets aren't in a list.** Every `assets/**/*.sprites.ron`, `*.tiles.ron` and `*.picture.ron` belongs to the program. Its path gives the module's name; the linker leaves out what
  isn't used.
- **The generated module is checked in.** The project then builds with plain `cargo c64 build`, for example in CI or for a friend
  without the IDE. `cc-cli assets --check` reports if it is out of date.
- Source files carry a format version, and each version has a migration test. RON with one item per line keeps diffs readable.

## 6. Asset pipeline

```mermaid
flowchart LR
  SRC["source file"] --> CHK["rules check<br/>cc-vic"]
  CHK --> CONV["C64 bytes"]
  CONV --> GEN["src/assets.rs"]
  PLAN["memory plan"] --> GEN
  GEN --> CARGO["cargo-c64"]
  CARGO --> ELF["ELF + PRG"]
  ELF --> REP["sizes back into<br/>the memory plan"]
```

Generated code uses the SDK's own types, so a wrong asset is a compile error:

```text
assets::player::RUN.load().figure(Sprite::S0)   // colours, size, overlay and animation
assets::player::RUN_SHAPES                      // [[u8; 63]; 8], for Shapes::load
assets::world::LEVEL_1.show(0, 0)               // a Scroller: scroll_to, place, flags_at
assets::world::LEVEL_1_ENEMY                    // [Enemy; 3]: the objects of a kind on a map
assets::world::flags::SOLID                     // the flags of characters
assets::title::PICTURE.show()                   // a Koala or Art Studio file in the program, shown with the SDK's Picture
assets::sunset::PICTURE.show()                  // FLI or AFLI: an FLI Graph or AFLI-editor file, shown with the SDK's fx::Fli
assets::castle::PICTURE.show()                  // characters: a set of its own with Characters::from_file, screen and colours
```

A picture in multicolor or hires becomes the bytes of a Koala or Art Studio file, which the SDK's `gfx::Picture` knows by their length;
the generated `Bitmap` adds the border. PETSCII isn't in the SDK (G-09): the generated `Petscii` copies 1000 characters to $0400 and
1000 colours to the colour RAM. A field with too many colours is an error at its line, and the build stops. `a_photo_from_the_editor_is_shown`
converts a photo, draws on it, and compares the chip's memory in VICE with the file's bytes.

**Pictures of characters (M15).** Hires, multicolour and ECM characters, as pictures of dots like the bitmaps, with the colours that all
fields share in the file (`shared`). `cc_vic::chars` has their rules: a field fits a set of colours (the background and its own colour;
multicolour the background, two shared ones and one of the first eight; ECM its own on one of four backgrounds), and the fields that look
the same share a character, up to 256 (ECM 64). More shapes are clashes; `reduce` merges them, a few rounds as in k-means, where each field
keeps its colours and takes the kept shape that draws it nearest. The converter chooses the shared colours by the votes of the fields.
The generated `CharPicture` calls `gfx::show_text()` first: the SDK's `Characters` refuse while a bitmap is shown.

**FLI and AFLI (M9).** The SDK has them since its commit 2a53b72: `c64::fx::Fli` takes an FLI Graph 2.2 or AFLI-editor 2.0 file, copies it
to bank 3 (8 screens at $C000, the bitmap at $E000), and a raster entry `fx::fli()` makes a bad line in each line. So G-09 is closed by
the SDK, and the IDE writes those two files. The generated `FliPicture` adds the border and a table with only that entry; a program with
a table of its own calls `place()`. The program must keep $C000 to $FFFF free: the tool host reads `c64_stack_top` from the ELF (as
`cargo-c64` does), and the memory planner says when the stack is still at $D000. The rules are those of the C64 with the SDK's routine,
in `cc-vic::fli`: per piece of a line (4 or 8 dots) two colours of a screen, in FLI also the colour RAM's and the line's background; the
left 24 dots of lines 1 to 199 (the FLI bug) show the background (FLI) or light grey (AFLI), and lines 197 to 199 keep line 196's
screens. The end-to-end test compares every dot that VICE shows with the picture.

**A picture as a program of its own (M9).** `c64/cc64-viewer` (MIT or Apache-2.0) is ours, not the SDK's: it must work without a compiler
and comes into files people give away. Bitmaps and PETSCII only copy bytes. FLI and AFLI have their own interrupt, exact to the cycle,
with a double interrupt and a look at `$D012` for the last cycle; after line 51 the bad lines time the code themselves. Its two waits were
measured in VICE (`cc-formats/tests/viewer.rs`): a main loop of 9 cycles hid a wrong wait, since a PAL frame is a multiple of 9 cycles;
the viewer's loop has 11. VICE 3.10's `DISPLAY_GET` puts the inner part one line lower than it is; `cc-vice` corrects it.

Tiles of any even size become the SDK's tiles of 2 × 2 characters with one colour (`c64::tiles`), each different one once; at most 256.
So the SDK's smooth scrolling works for them as it is. The SDK writes sprite pointers only behind the screen that is shown; the
generated `Scroller` copies them to the other one before each step. `a_level_from_the_editor_scrolls` checks every character and colour
of the screen in VICE after scrolling.

`src/assets.rs` needs no crate of ours. It is written before each build and after saving, and only when it has changed: making it takes
milliseconds, so there is no cache. `hello_sprites_from_the_editor` compiles it with the SDK and looks at the chip's registers in VICE, so an SDK change shows up there.

**Memory planner.** Version 1 *shows and checks*: the linker's result plus the addresses the SDK uses at run time. Which parts of the SDK a program
uses is read from its debug information: from which source files does its code come?
Dragging blocks works for what the SDK lets us choose (`VideoLayout`, tune address, `Config`). Free placement of any
asset would need support in the SDK's linking, so it is out of scope for now.

**Hot reload.** Sprites, charsets, colours and maps can be patched in VICE when their size is unchanged. The SDK copies shapes and
characters to other addresses, so both copies must be patched. The second one is found by its old bytes: all shapes of a sprite, side by side. Code,
music and anything that changes size needs a restart. M3 does this for the shapes of sprites.

## 7. Debugger

```mermaid
flowchart TD
  IDE["IDE"] --> D["cc-debug<br/>breakpoints, stepping, variables"]
  VSC["Other editors"] --> P["cc-dap"] --> D
  D --> W["cc-dwarf<br/>lines, types, locations"]
  D --> T{"Target"}
  T --> V["VICE"]
  T --> B["VICEBOOT<br/>(VICE over the network)"]
  T --> U["Ultimate 64<br/>limited"]
```

- **One debug core** behind the IDE and DAP. `Target` states its abilities, and the UI hides what a target cannot do.
- **Stepping** by source line uses the line table, with temporary checkpoints. Interrupts are recognised by the stack depth and the
  SDK's entry symbols, and skipped unless the user wants to enter them.
- **Variables** have three honest states: a value, "not available here", "optimised out". Register numbers are decoded by producer, because
  two numberings exist.
- **Call stack:** there is no frame information, so it is rebuilt from return addresses on the 6502 stack and checked against `JSR`
  instructions. Uncertain frames are marked.
- **Raster breakpoints:** a checkpoint with a condition on line and cycle, reduced to one stop per frame.

**Ultimate 64 / 1541 Ultimate.** The REST API (firmware 3.11 and later) can load and run programs, mount disks, pause, and read and write memory.
It has **no breakpoints, no single steps and no register access.** So real hardware gets "run, look, patch", not full debugging.
A stub in the C64's memory could do more later. VICEBOOT speaks VICE's protocol, so it gets everything.

How it is built (M8):

- `Target` (`cc-debug/src/target.rs`) has `abilities()`, and `history()` and `screen()` with defaults that say "can't". `Vice` connects
  to the IDE's VICE or to any address (`connect_to`): VICEBOOT is a VICE at an address. `Ultimate` (`ultimate.rs`) speaks HTTP itself,
  without a crate: pause and resume, memory in pieces of 4 KB, `run_prg`. A stop there has no registers, so the call stack is one line.
- The core refuses what a target can't do (steps, breakpoints), and the window greys it out from `debug_abilities`.
- `views.rs` builds the windows that are not about variables, all from memory read in a stop: the chips (`chips.rs` decodes their
  registers), the graphics (the VIC's bank, screen, characters and sprites, with the character ROM where the VIC sees it), the
  processor's history (VICE's `CPU_HISTORY`), VICE's picture (`DISPLAY_GET`), and the modules.
- **Modules** is the spec's "log exactly what's missing": for each compile unit its producer, DWARF version and whether it has lines
  and variables, and a list of what is missing with what it costs and a request to the compiler's or the SDK's makers. The window
  writes the list into Output when debugging begins.
- Slices (`&[T]`) are shown as their elements; a slice whose pointer is optimised out says how many elements it has.

## 8. Music engine

The editor never synthesises a note itself. It writes song data, and the **real 6502 player** runs in `cc-6502` with `cc-sid`
behind it. Cycles per frame are counted there, which gives the raster-time display for free.

```mermaid
flowchart LR
  text["*.song.ron"] --> song["cc-assets::song: read, compile"]
  player["c64/cc64-player/player.s"] --> song
  song -- "bytes for $A000" --> engine["cc-audio: Engine (its own thread)"]
  engine -- "samples, lock-free ring" --> device["cpal callback"]
  song -- "bytes for $A000, or a PSID" --> code["src/assets.rs: SidTune"]
  song --> sid[".sid (PSID)"]
```

- **The player** (`c64/cc64-player/player.s`, MIT or Apache-2.0) is plain 6502 assembly. The IDE appends a song's tables to it as
  `.byte` lines and assembles both with its own assembler (`cc_6502::asm`) for $A000. The same bytes play in the tracker, in the
  program and in an exported PSID. Init at $A000 (A = tune), play at $A003, the requests for effects and notes at $A009–$A00C. The
  song sets two constants before the first pass: `voices` (3, or 6 with a second SID) and `sid2`, its address.
- **In the program** the generated code hands the bytes to the SDK's `SidTune::from_prg`, which copies them to $A000 and calls play each
  frame. A multispeed song goes as a PSID to `SidTune::new` instead: its speed bits say that init sets CIA 1's timer, and the SDK keeps
  it. A song with a second SID makes the IDE start VICE with one (`-sidextra 1 -sid2address`). A sound effect writes its number to $A009 (`mem::ram_write`); the player starts it in the next frame, borrows the effect's voice
  and gives it back. The memory planner shows $A000 and the biggest song there.
- **In the IDE** `cc-audio`'s engine runs on its own thread: each frame one call of play, or `speed` calls spread over it, then reSID for
  that frame's cycles, with each SID write at its cycle. A second SID is a second reSID; `cc-sid` keeps its registers from 32 on. It keeps 60 ms ahead of the device. The `cpal` callback only takes samples from a lock-free ring (`rtrb`); it
  never allocates or waits. Edits reach the engine as commands through a channel.
- **What is shown follows what is heard.** The engine notes each frame's state (rows, raster time, registers) with the number of its first
  sample; the window asks for the newest one whose sample the device has taken. Only samples from the engine count, so a late start
  doesn't shift the display. Where a voice is comes from the player's own pointers: the compiler knows where each row and each orderlist
  entry begins.
- **Tests are silent**: with `CLOCKCYCLE_SILENT` the engine runs at a device's pace without a device.
- `cc-6502` passes Klaus Dormann's functional test and Tom Harte's single-step tests for every documented and stable undocumented opcode,
  with cycles (`crates/cc-6502/tests/suite.rs`, the files aren't in the repository).

| Song | Text | Read | Player and song compiled | Bytes for the C64 |
|---|---|---|---|---|
| A new file: 3 patterns of 16 rows | 3.5 KB, 135 lines | 0.6 ms | 4.7 ms | 2,353 |
| 33 patterns of 64 rows | 54 KB, 2,115 lines | 3.1 ms | 6.2 ms | 5,323 |

A song may reach $CFFF: 12 KB. The memory map warns when it goes past $BFFF, where the SDK's own things can be.

**Other trackers' songs** (`cc-formats`: `goattracker.rs`, `sidfactory.rs`, `cheesecutter.rs`) become a song text: each importer reads
the other format into memory and turns its instruments, tables and sequences into ours, with a report of what didn't come over. Where the
other player works differently, the importer follows it frame by frame: SID Factory II's arpeggios run beside the wave table and
CheeseCutter's chords at the wave table's pace, so each instrument with a chord becomes an instrument of its own whose wave table is the two
played together until they repeat. Tests (`crates/cc-formats/tests/`, the songs aren't in the repository) play each song with its own
player in `cc-sid` and, imported, with ours, and compare the SID's registers frame by frame: GoatTracker 99.4 %, SID Factory II 92.7 %,
CheeseCutter 94.8 %. The SID player plays SID files and those songs as they are, with their own player, in `cc-sid`'s small C64.

**The player's groove.** Each voice counts its own rows. A tune's tempo can be a groove of 2 to 8 values, which the rows take in turn;
GoatTracker's funktempo (command E) is a groove of two. SID Factory II's tempo programs and CheeseCutter's swing tempo come over as one.

## 9. Licences

`resid-rs` is GPL-3.0 and `libresidfp` is GPL-2.0. Linking either makes the whole IDE GPL. Options:

- **IDE under GPL-3.0-or-later (recommended).** Simple, and usual in this community.
- **SID engine as a separate program.** Keeps another licence possible, costs latency and complexity.
- **Own SID engine.** Reaching reSID quality would take months.

The user's programs stay free of this: the SDK, the generated code and the 6502 player remain MIT or Apache-2.0.
VICE is a separate process. Its ROMs are Commodore's copyright, so the installer should ask for an existing VICE or
download it from its official site. It should not contain the ROMs.

## 10. Reusing Deluxe Pixel

Version 1.0.0, MIT, about 21,000 lines, `egui` interface. I read the engine; I did not run it or its 80 tests.

| Part | Verdict |
|---|---|
| `pix.rs`: lines, curves, ellipses, polygons, flood fill, brush rotate, shear, bend, outline | **Take it.** Indexed pixels, no UI code |
| `paint.rs`: strokes, spray, symmetry, stencil, gradient fills | **Take the core.** It needs `Document`; put a small trait between them |
| `palette.rs`, `convert.rs` | **Partly.** Useful structure. Colour matching is in RGB, we need OKLab; one function uses `egui` |
| `doc.rs`: undo | **Replace.** It keeps 40 copies of the whole picture. We need commands, unlimited undo and layers |
| Dithering | **Extend.** It has random, smooth and pattern. Bayer choices, checker, Floyd–Steinberg and Atkinson are missing |
| `app.rs`, `v52.rs`, dialogs, Amiga formats | **Leave.** Tied to `egui` or to the Amiga |

What it does not know at all: colour limits per cell, and pixels that are twice as wide as high. Cell rules belong around the engine:
paint first, then let `cc-vic` check the touched cells and either repair or mark them.

**Estimate:** roughly 2,000 lines carry over, about a fifth of the image editor's engine work. Worth doing.

**What happened in M5 and M9:** nothing was copied. What version 1 needs, lines, rectangles, ellipses, fill, spray and flips, was small in
`cc-paint` (under 300 lines with tests, mostly from M3). Cell rules (`cc-vic::bitmap`) and the photo conversion (`cc-vic::convert`, OKLab,
all the dithers of the spec, a colour set chosen per field) are our own, as planned. In M9 Deluxe Pixel isn't on this PC, and its parts
turned out small against what the C64 needs around them: curve and polygon (even-odd rule) are 60 lines in `cc-paint`, gradients with
the spec's four dithers and three shapes (along a line, around a point, a chamfer distance from the area's edge) 150. The stencil and
drawing without seams are options of every edit in `cc-assets`, so the C64's rules apply after them as after any tool. Shear, bend and
outline aren't in M9's list and wait.

## 11. Testing and CI

| Level | What |
|---|---|
| Unit, property | formats round-trip; `cc-vic` rules; the 6502 core |
| SDK | generated modules and examples compile with the current SDK; each line of Rust in an example's README is a line of its program (`cc-examples`); the cycle counts agree with the SDK's comments (`cc-6502/tests/sdk_cycles.rs`) |
| VICE | headless, `-debugcart` and `-limitcycles`; pictures compared on a fixed frame, as the SDK does. The examples: `-limitcycles`, `-exitscreenshot`, `-seed 1`, and the WAV sound device, because without sound VICE doesn't compute the SID that a program reads |
| Debugger | a fixed program: stop on a line, check known variable values |
| Lessons | each lesson's programs build, each exercise's start fails its check and its solution passes, in VICE (`cc-learn/tests/courses.rs`); the MCP server as a client speaks to it (`cc-mcp/tests/protocol.rs`) |
| UI | `app/e2e/run.mjs` drives the real window through WebView2's debugging port, with the real compiler and VICE; it also makes the screenshots for the manual. With `CC_LANGUAGE=de` all of it runs in German (`e2e/words.mjs`), and its screenshots are the German manual's |

`scripts/check.ps1` does all checks, `-All` also those with VICE. CI (`.github/workflows/ci.yml`) takes the SDK's newest commit, also
once a day, so that we notice when a change there breaks something here. One open point: VICE needs ROMs, which must not be in our
repository. A self-hosted runner on your PC solves that at first.

**Signing.** `scripts/release.ps1 -Thumbprint <sha1>` gives Tauri the certificate on the USB token; Tauri calls `signtool` for the
IDE, `cc-mcp.exe` (in `app/src-tauri/binaries/`, where the installer takes it from), NSIS's plugins, the uninstaller and the
installer. CI runs the same script without a thumbprint. [RELEASE.md](RELEASE.md) has the steps and the test on a clean PC.

## 12. Lessons and their checks

A course is a folder in `courses/` with a `course.toml` and its lessons, `NN-<id>.md`. A lesson's exercise is the folder `<id>/`: the
start (`src/main.rs`, maybe `assets/` and `project.toml`), the solution in `solution/`, and `check.toml`. **Open the exercise** makes a
project of the start, marked with `lesson.toml`; **Check Exercise** builds it, as Run would, and hands the program to `cc-learn`.

The check starts VICE with `-initbreak reset`, a fixed seed and the WAV sound device, minimised. A checkpoint on the program's `SYS`
address stops it where the program begins; from there it steps from frame to frame: a checkpoint on every address with the condition
`RL == $00`, then one with `RL == $01` so that it doesn't stop again in the same line. Frame 50 is one second after the program began,
on every run (3.3 s for 250 frames, 3.2 of them VICE's start and the KERNAL's). At each frame that an expectation names, the check
reads what it needs: memory and chips through the CPU's view, sprites from the VIC's registers, text through `$D018` and CIA 2, dots
from `DISPLAY_GET`. A failed expectation says what it wanted and what it found, in words.

The drift check (`cc-learn/src/drift.rs`, `docs_check_drift` in MCP, `cc-learn/tests/courses.rs` in `check.ps1 -All`) builds each
program of each lesson, and wants each exercise's start to fail its check and its solution to pass. Code in a lesson's text must be a
line of its programs, as in the examples' READMEs.

## 13. Plugin boundaries

No public plugin system in version 1. The internal seams are traits: `Target` (debug targets), `ToolHost` (compilers), `Importer`/`Exporter`
(formats) and `Generator` (SDK versions). DAP and MCP are the public interfaces.

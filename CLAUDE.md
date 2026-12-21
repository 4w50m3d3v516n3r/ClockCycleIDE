# ClockCycleIDE

A desktop IDE for Commodore 64 development on top of our Rust C64 SDK. The full task is in `docs/spec.md`; its ground rules (§0) apply to all work.

## Hard rules

- **Nothing in the SDK (`F:\src\c64power`) will be changed.** It is under active development. Read it, build against it or
  copy it, but never write there, not even build output. Close gaps on our side (`docs/SDK-INVENTORY.md` §9).
- Stop for approval after every milestone.
- **The IDE is like Visual Studio, not like VS Code: no command palette, but real menus and toolbars.** Everything the IDE can do
  is in a menu, with Visual Studio's names, order and shortcuts where it has them. The editors to come get their own toolbars.
- No extension for VS Code: the user doesn't want one (2026-12-14).
- No copyrighted tunes, pictures or ROMs in the repository.
- Cycle-exact code lives in `.s` files: the SDK's compiler has no inline assembly.
- VICE 3.10 or newer.
- Licences: IDE GPL-3.0-or-later; everything that ends up in a user's C64 program MIT or Apache-2.0.

## Where things are

| File | Contents |
|---|---|
| `docs/ARCHITECTURE.md` | processes, crates, formats, debugger, music engine |
| `docs/ROADMAP.md` | milestones, estimates, risks, decisions |
| `docs/SDK-INVENTORY.md` | what the SDK offers, what its debug info can do, gaps |
| `docs/PRIOR-ART.md` | lessons from other tools |
| `docs/TOOLCHAIN-TEST.md` | newer compilers: what works, what fails |
| `docs/manual/` | the IDE's manual. Every feature and shortcut gets into it with the milestone that adds it |
| `crates/cc-proto` | messages between the IDE and the tool host |
| `crates/cc-project` | `project.toml`, files, recovery of unsaved work. `sdk.rs`: the SDK in a project's `Cargo.toml`, which Setup only gives new projects. `find.rs`: Find in Files |
| `crates/cc-build` | runs the tool host; its paths are written with `/` (`E:/src/game`), in the folder without links |
| `crates/cc-vice` | finds, starts and controls VICE (binary monitor) |
| `crates/cc-6502` | the processor's instructions: lengths, names, disassembly. `cpu.rs` runs them, `asm.rs` assembles the music player, `timing.rs` counts each line of a `.s` file for the editor's margin (`CC_6502_SDK` compares with the SDK's comments). `tests/suite.rs`: Dormann's and Harte's tests, with `CC_6502_SUITE` and `CC_6502_STEPS` |
| `crates/cc-sid` | reSID with a 6502 in front: runs a player, records its SID writes, makes the sound. `file.rs`: PSID and RSID, `c64.rs`: a small C64 for them, `analyse.rs`: what a player does |
| `crates/cc-audio` | the music engine on its own thread, the sound device (`cpal`), MIDI (`midir`) |
| `c64/cc64-player` | the music player in 6502 assembly, MIT or Apache-2.0. The IDE assembles it with each song |
| `c64/cc64-viewer` | the program that shows an exported picture, MIT or Apache-2.0. FLI exact to the cycle; `cc-formats/tests/viewer.rs` checks every dot in VICE (`CC_VICE`; `CC_VIEWER_CALIBRATE` measures its waits) |
| `crates/cc-dwarf` | reads a program's debug information: lines, functions, variables, types |
| `crates/cc-debug` | the debugger: breakpoints, steps, values. A `Session` is its own thread. `testdata/` is the program its tests debug. `vice.rs` and `ultimate.rs` are its targets, `views.rs` the chips, graphics, history and modules, `chips.rs` what their registers mean |
| `crates/cc-vic` | what the VIC can show: colours, sprites. `bitmap.rs`: the rules of hires and multicolor fields, and their bytes. `fli.rs`: the same for FLI and AFLI, and IFLI as two FLI pictures in one array. `chars.rs`: pictures of characters (hires, multicolour, ECM). `convert.rs`: photos become pictures (`CC_CONVERT_OUT` writes them, `CC_CONVERT_PHOTOS=folder` adds your own `*.rgb` of 320 x 200) |
| `crates/cc-paint` | drawing tools: only dots, no colours. Curves, polygons, gradients and their dithers |
| `crates/cc-assets` | `*.sprites.ron`: reading, writing, edits as changed lines, the stage. `world.rs` and `world_edit.rs`: the same for `*.tiles.ron` (characters, tiles, maps, objects). `picture.rs`: `*.picture.ron`. `song.rs` and `song_edit.rs`: `*.song.ron`, and the player with the song's tables. `generate.rs` writes the project's `src/assets.rs`, `runtime.rs.txt` is the part of it that is always the same |
| `crates/cc-formats` | import and export: PNG, bytes, SpritePad version 1; `tiles.rs`: character sets and pictures of maps; `bitmap.rs`: Koala, Art Studio, Doodle, Amica, FLI Graph, AFLI, photos; `viewer.rs`: a picture as a program of its own; `goattracker.rs`, `sidfactory.rs`, `cheesecutter.rs`: other trackers' songs. `tests/`: their songs with their player and with ours, with `CC_GOATTRACKER`, `CC_SIDFACTORY`, `CC_CHEESECUTTER` (`*_SHOW=name:voice` shows the frames that differ) |
| `crates/cc-examples` | the gallery: `examples/basics`, `examples/effects` and `examples/ui`, each a project with `example.toml`, `README.md`, `README.de.md`, `picture.png` and `pictures/`, the READMEs' drawings. `tests/vice.rs` builds each and compares its picture in VICE (`CC_EXAMPLES=a,b`, `CC_EXAMPLES_BLESS=1` writes the pictures, `CC_EXAMPLES_KEEP` keeps the projects) |
| `docs/hardware` | the C64's hardware for Help; the manual is the other book there. `app/src-tauri/src/help.rs` makes pages of them |
| `crates/cc-plan` | the memory map and its conflicts. The SDK's places at run time are only here |
| `crates/cc-web` | `cc-assets` and `cc-paint` as WebAssembly for the window |
| `crates/cc-lang` | the Rust side in German: `t!("text {x}")`, and `s!` for tables, take the German from `de.toml` beside the crate's `Cargo.toml` while it compiles. `cc-lang-macros` is the macro, `tests/tables.rs` checks every table |
| `crates/cc-learn` | the lessons: `lesson.rs` reads one, `library.rs` the courses, `check.rs` is what an exercise must do, `machine.rs` the VICE that checks it, `proposal.rs` changes that wait for a person, `drift.rs` whether lessons still fit the SDK. `tests/courses.rs` checks every lesson in VICE (`CC_LESSONS=a,b`) |
| `courses/` | five courses, MIT or Apache-2.0: `<course>/NN-<id>.md` and the exercise in `<course>/<id>/` (start, `solution/`, `check.toml`). `sdk-api.txt`: the SDK's items they were written for |
| `crates/cc-mcp` | the MCP server for Claude (`docs/MCP.md`): `tools.rs` has the tools. `cc-mcp api-snapshot` writes `courses/sdk-api.txt` |
| `crates/cc-dap` | the same debugger for other editors (Debug Adapter Protocol, as the spec wants). Not in the installer |
| `toolhost/` | `cc-toolhost.exe`: the tool host, around the SDK's `cargo-c64`, beside the IDE. Installs the compiler the SDK pins (`build.rs` reads its release from the SDK) and rust-analyzer (`analyzer.rs`), for Setup VICE (`vice.rs`) and Microsoft's C++ build tools (`buildtools.rs`); `os.rs` is what Windows and Linux do differently, `small.rs` links a small program on Windows. Its own workspace; it still builds for Linux, which CI tests |
| `app/src-tauri` | the window's backend: commands, settings, rust-analyzer's process |
| `app/src-tauri/tauri.release.json` | what only the installer has: `cc-mcp` and `cc-toolhost` as sidecars beside the IDE, and the SDK (`sdk\c64-rs`, `cc_project::sdk::own`, with its website in `sdk\doc`). `scripts/release.ps1` uses it |
| `app/src` | the window: Svelte 5, Monaco. `lib/ide.svelte.ts` holds what is open, `lib/debug.svelte.ts` is the debugger's state, `lib/sprites.svelte.ts` is the sprite editor's state, `lib/tiles.svelte.ts` the map editor's, `lib/picture.svelte.ts` the image editor's, `lib/music.svelte.ts` the tracker's, `lib/learn.svelte.ts` the lessons', `lib/dots.ts` a sprite's dots (turned, cut, pasted, joined), `lib/markdown.svelte.ts` and `components/Markdown.svelte` a `.md` file as a page, `lib/engine.ts` asks `cc-web`, `lib/language.svelte.ts` speaks with rust-analyzer, `lib/commands.ts` has every command once: menus, toolbar and shortcuts come from it. `lib/strings.ts` has the English texts,
`lib/strings.de.ts` the German ones in the same shape; `main.ts` chooses the language before anything else is loaded |
| `scripts/diagrams.mjs` | the gallery's drawings as SVG: each example's in `scripts/diagrams/<example>.mjs`, once for both languages; `scripts/diagram-kit.mjs` has the parts. `--check` compares, and `check.ps1` runs it: never change an `.svg` in `pictures/` by hand |
| `app/e2e/run.mjs` | drives the real window, compiler and VICE. `CC_LANGUAGE=de` runs all of it in German: `words.mjs` gives each `tr("English")` its German from the window's and the Rust side's tables (`node e2e/words.mjs` checks them without a run) |

## Commands

| Command | What |
|---|---|
| `scripts/build-toolhost.ps1` | builds the tool host into `app/src-tauri/resources`. First of all, and after changes in `toolhost/`, `crates/cc-proto` or `cargo-c64` |
| `cd app; npx tauri dev` | the IDE, with changes shown at once |
| `cd app; npx tauri build` | the installer, in `target/release/bundle/nsis` |
| `scripts/check.ps1` | all checks that CI does on Windows |
| `node scripts/diagrams.mjs [example…]` | writes the gallery's drawings, `pictures/*.svg` and `pictures/de/*.svg` |
| `scripts/manual-pictures.ps1 -Shots <folder> [-German]` | after `check.ps1 -All` with `CC_SHOTS=<folder>`: the manual's pictures from the test's. With `-German`, after the test with `CC_LANGUAGE=de`: the German manual's, in `pictures/de` |
| `scripts/release.ps1 [-Thumbprint <sha1>]` | the installer with `cc-mcp`, signed with the token's certificate; then `docs/RELEASE.md` |
| `scripts/prepare-signing-pc.ps1` | prepares and updates a PC without the SDK to sign: every tool through winget, the repository, CI's tool host |
| `scripts/check.ps1 -All` | also with the compiler and VICE (`CC_VICE`: the folder of VICE 3.10). Before every commit that touches building or running |

Tests start VICE minimised and silent, and the IDE outside of the screen: somebody works on this PC. They must end what they
started, and nothing else.

## Things that cost time to find out

- VICE 3.10 for Windows prints nothing, not even its version, unless `MSYSTEM` is set. Git Bash sets it, so a test started there
  can pass while the IDE fails for the user. `run.mjs` starts the IDE with Windows' own variables for this reason.
- Every command to VICE's monitor, also a question, stops the C64 until `EXIT`. After `AUTOSTART` it runs by itself: an `EXIT` too
  many makes it stop once more for no reason.
- VICE 3.10 has no setting `WarpMode` any more. Conditions of its checkpoints need brackets around each comparison.
- A raster breakpoint is a checkpoint on all addresses with `RL == $78`, and `RL != $78` after a stop, or it stops in each instruction
  of that line.
- The compiler turns a call at the end of a function into `JMP`, and calls through pointers go over `JMP (…)`: a step must know both.
- The SDK doesn't tell the assembler to write line numbers for `.s` files. The tool host puts a small program before it that does.
- PowerShell doesn't tell `$Code` from `$code`.
- rust-analyzer needs `--release`, as the compiler does. It can't see changes on a Windows drive: the IDE tells it.
- Monaco 0.58 has its own old copy of DOMPurify inside. `vite.config.ts` puts the fixed version in its place; look at it
  when Monaco is updated.
- Monaco brings a command palette. `vite.config.ts` leaves it out, and the editor's context menu is ours, too.
- WebView2 asks the person before a page reads the clipboard. `enable_clipboard_access()` in `main.rs` prevents that. In a test
  nobody answers, and `page.evaluate` has no time limit: `run.mjs` ends a step after 6 minutes.
- In the editors the file's text is the only document (`docs/ARCHITECTURE.md` §4). Don't add a second one.
- `npm run engine` builds `cc-web`; `dev`, `build`, `check` and `test` do it first. `app/src/engine/` is not in Git.
- VICE speaks with one monitor connection at a time. A second one gets no answer, also in a test that forgot to drop the first.
- Tauri's `invoke` can't be replaced in a test: a menu entry with a file dialog opens a real one on somebody's screen. Call the backend instead.
- In `run.mjs` everything made from `page` before `crash()` belongs to the old window.
- On Linux, the tool host and the compiler need glibc 2.39 (Ubuntu 24.04).
- This PC has VICE 3.8 in the PATH: tests without `CC_VICE` take it. It answers `--version` with nothing 3 times in 20, so `cc-vice` asks
  three times.
- The C64's characters (for PETSCII) are copyrighted: the IDE reads them from the user's VICE (`cc_vice::characters`), and the window
  draws blocks without them.
- The `image` crate and `cc-vic` are built with `opt-level = 3` also in debug builds: else a photo takes seconds instead of 0.1.
- The tracker plays on the PC's sound device. Tests set `CLOCKCYCLE_SILENT`: the engine runs without a device, nobody hears it.
- The window asks the backend what is heard with the next question after the last answer, never with `setInterval`: on a busy PC
  the answers came faster than the window drew them, and it stopped drawing (a screenshot waited 60 s).
- A script (also Playwright's click) can scroll a box with `overflow: hidden`, and `clip` on `html` counts as `hidden`: `app.css`
  clips at `body`, which is positioned. A menu taller than the window scrolls its entries; its submenu stands beside them, and
  scrolling moves it instead of closing it, or the focus is lost with it and Escape reaches nobody.
- reSID needs 0.4 s to start (its filter tables). Only samples from the engine count as played, or the display runs ahead.
- The player's `init` must not trust X or Y: PSID players don't set them. "Play from here" changes the orderlists instead.
- GoatTracker's `gt2reloc` fails on long paths: the test copies each song to a short one first.
- reSID's Rust port overflows in debug builds: `Cargo.toml` turns its overflow checks off.
- Other trackers' players differ in a frame here and there: GoatTracker runs effects in a row's first frame, SID Factory II and
  CheeseCutter slide in every frame and add slides to the wave table's pitch, SID Factory II's commands and arpeggios last over notes.
  The comparison tests find such things; read the other player's source before guessing.
- Our pattern byte $7F is `+++`: a rest is 30 rows at most.
- The player's `init` is at `$A019` (behind `sidoff` and `vsid`); `$A000` jumps there. `voices` and `sid2` reach `cc_6502::asm`
  through `defined`: the assembler has no conditionals, and only constants known before the first pass decide a `.fill`.
- The SDK's `SidTune::from_prg` always calls play 50 times a second. A multispeed song goes to the program as a PSID with its
  speed bits set: then `SidTune` keeps the timer that `init` set. It refuses PSIDs with a second SID: the program's copy says none.
- Without a second SID, VICE answers at `$D420` to `$D43F` with the first one's registers: a test for two SIDs must start VICE with
  `-sidextra 1 -sid2address`.
- The window sends serde's names: a Rust field `hard_restart` needs `#[serde(rename = "hardRestart")]` where the window writes it.
- The IDE's `vice.ini` begins as a copy of the person's, with their ROMs (JiffyDOS here) and drives. VICE's default autostart
  goes through the emulated 1541; `cc-vice` starts VICE with `-autostartprgmode 1`, which puts the program into memory.
- A project in a folder behind a link (here `F:\src` → `E:\src`) is in the debug information under the link's target: the tool
  host is given the folder without links (`Host::project_to_host`) and goes into it; use that for everything that must match
  the compiler's paths. The SDK's paths stay as written, as Cargo got them.
- VICE 3.10's answer to `DISPLAY_GET` is 4 bytes shorter than it says. `cc-vice` fills the last dots.
- The system's `llvm-dwarfdump` can't read our programs: take the one in `%LOCALAPPDATA%\viceboot\mos\<release>\llvm-mos\bin`. The
  ELF is in `%LOCALAPPDATA%\clockcycle\target\<project>-<hash>\program\mos-unknown-none\release\build\<project>\<hash>\out`.
- The compiler folds constant arguments into a function and gives parameters places only after the prologue: `testdata` uses
  `black_box`, and its test stops inside the function, not at its first line.
- An Ultimate's `readmem` takes the address in hex and the length in decimal; `writemem` with POST takes the bytes as the body.
- VICE 3.10's `DISPLAY_GET` says the inner part begins one line lower than it does. `cc-vice` subtracts it.
- `AUTOSTART` through the monitor in a test typed RUN without Enter: `cc-formats/tests/viewer.rs` starts a VICE for each program with
  the file on its command line.
- A PAL frame is 19656 cycles, a multiple of 9: a main loop of 9 cycles puts the interrupt at the same jitter in every frame, and a
  wrong wait passes. Measure raster code with a loop that doesn't divide it (the viewer's has 11).
- The SDK's `fx::Fli` needs $C000 to $FFFF: such a program starts with `c64::main!(start, stack_top = 0xC000)`. The tool host reads
  `c64_stack_top` from the ELF; the memory map warns.
- The SDK's `fli.s` is GPL-2.0: our viewer must not copy it.
- The SDK writes a sprite's shape number only behind the screen that is shown. A map scrolls on two screens: the generated code copies the
  numbers before each step.
- An example's test is stock VICE: `-limitcycles` and `-exitscreenshot` give the same picture each time. With `-sounddev dummy` VICE
  computes no SID, and a program that reads voice 3 gets nothing: the test uses `-sounddev wav`. VICE 3.10 has no `-virtualdev8`, and
  autostart through the true drive takes 90 s: the test puts the program into memory and the disk in drive 8.
- A song is at $A000: the program, with its variables and heap, must end below, or `SidTune::play_song` stops it. `small = true` in
  `project.toml` (`cargo c64 build --small`) saves a third.
- On Windows, rustc gives the linker its arguments in a file (`@…\linker-arguments`). The SDK's `--small` step doesn't read it,
  and the linker is a `.bat`, which takes 8191 characters: `toolhost/src/small.rs`. The settings for `--small` must be the SDK's
  (`shrink::smallest`, found by `build.rs`), or the next `cargo c64` builds everything again. Rust 1.100 has `panic = "immediate-abort"`.
- The SDK's map scrolling prepares the next step in the frames before it, only while 120 lines are left before the map's end: a loop
  that calls `scroll_to` later than line 85 or so does all of it in the step's frame and needs two.
- The SDK's `mem` functions refuse to write into the program's own memory (`c64_mem::check_target`): a buffer that
  `copy_char_rom` fills must lie outside it, not be a `static`. With `--small` the program stops without saying so:
  find the address with `llvm-symbolizer` on the `.elf` in `deps/`.
- `mem::ram_write` and `ram_copy_in` write the RAM below the chips, and slowly. `Scroller::place` only moves a figure: `show()` it first.
- The tool host takes the end of its standard input as "cancel": started by hand, it needs one that stays open (`< <(sleep 900)`).
- A check counts frames from the program's `SYS` address, not from VICE's start: the KERNAL and autostart take 3.2 s, and differently
  long with other ROMs. `-initbreak reset` stops VICE before anything ran, so the checkpoints are in place in time.
- A program that the KERNAL's timer interrupt can interrupt misses a raster line now and then: a test program that counts frames by
  polling needs `SEI`.
- VICE's monitor reads the SID's `$D41B` and `$D41C` as 0 without side effects. `Monitor::read_as_processor` reads them as the
  processor does; never use it on a CIA, whose interrupts it would clear.
- rustdoc's `all.html` is empty with the SDK's nightly: `cc-mcp` takes the SDK's items from the pages' names (`fn.name.html`).
- rust-mos has no rustdoc. The SDK's reference comes from rustup's nightly, for the PC, as the SDK's `xtask` does it; run from
  outside `c64-rs`, or its 6502 settings come along, and with `--locked`, or cargo writes the SDK's `Cargo.lock`.

- Windows PowerShell 5.1 takes the quotation marks out of JSON that it gives to a program: `release.ps1` gives Tauri a file.
- Tauri signs a sidecar where it takes it from (`app/src-tauri/binaries/`), not the copy in `target/release`.
- That copy stays after a release, and the IDE in `target/release` prefers the tool host beside it: a test said "it speaks 2,
  the IDE 3". `build-toolhost.ps1` replaces it, too.
- The window is in English and German, and so is every lesson (`courses/*/NN-id.de.md`, `[de]`, `[expect.de]`). A text or a
  lesson without its translation fails a test: `strings.de.ts` has the type of the English, `cc-learn`'s `every_lesson_is_translated`.
  `lib/strings.test.ts` checks that each menu underlines a letter once, in both languages.
- Modules take their texts when they are loaded: `main.ts` sets the language first and imports the window after it.
- An `e2e` step that measures with `boundingBox` right after a message changed may get the size from before: wait until it stays.
- VICE's `DISPLAY_GET` puts the inner part one line too low only on PAL: `cc-vice` corrects it only for frames of more than 263 lines.
- The viewer's waits differ for PAL, NTSC and the old NTSC: `CC_VIEWER_CALIBRATE=pal|ntsc|old` measures them; the program patches
  each line's code by the machine's last raster line. Its interrupts and syncs must stay on one page (`program` checks it).
- VICE's palettes are its `.vpl` files beside its `C64` data: `# NAME:`, then 16 lines `RR GG BB` (sometimes a fourth number).
- The SDK's `Characters` refuse while a bitmap is shown: the generated `CharPicture` calls `gfx::show_text()` first.
- A picture's `dots` is what is seen: with layers it is made from them (`compose`); edits change a layer, and the rules' changes go to
  the layer seen at each dot (`store`). IFLI's `dots` are both pictures, one after the other; `fli.rs` counts frames by the length.
- Hires and IFLI both have 64,000 dots: tell them apart by the mode, never by the length alone.
- A message for the person goes through `cc_lang::t!`: without its German in the crate's `de.toml` it doesn't compile, and
  `cc-lang`'s `tests/tables.rs` fails on German that nothing uses. The placeholders are `format!`'s and the same in both. Code and
  comments written into projects, MCP, DAP and test tools stay English; so does `cancelled`, which the window compares.
- The backend learns the language in `language_set`, the engine with the question `language`, the tool host by `--lang de` from
  `cc-build` (an older tool host ignores it). In German, Help opens a book's `README.de.md`; `help.rs` checks that it has the
  English one's headings and pictures (`pictures/de/` for the manual). An example's title and line come from `[de]` in its `example.toml`,
  its README from `README.de.md`: a new project gets one `README.md`, in the IDE's language.
- The window writes keys with `keyText` (Strg, Umschalt in German) and numbers with `thousands` and `decimal` (32.764, 2,5):
  never `toFixed` or a `,` of its own in what people read.
- An example's main loop must be done before its `wait_line` comes again, or it misses a picture and stutters. The gallery's
  test can't tell: it shows another moment of the same program, so a change of speed changes the picture. Count rounds of
  the loop against `irq::frames()` in a copy that writes the numbers into an empty row (demo-part missed one picture in four).
- Project Explorer shows the build's folder (`cc_project::files::OUTPUT`, greyed). Build > Clean is the tool host's job `clean`:
  `cargo clean --release -p <project>` with the build's `--config`, or cargo cleans another folder; the SDK's settings file in
  the output stays, or the next build compiles the SDK anew. Tests set `CLOCKCYCLE_EXPLORER_LOG`: File Explorer would open on
  somebody's screen, so the IDE writes the path into that file.
- CSS grid places an item with only its row given before the others, in the first free column: the image editor's side panel took
  the picture's place. Give such parts their `grid-area`. A status line under a centred picture needs a fixed height, or the picture
  moves by a pixel when the mouse comes, and at 200 % a click lands a row lower.
- axe counts text inside a button as its visible text even with `aria-hidden`, and wants it in the button's name: the piano's
  labels stand beside its buttons.
- A sprite sheet is `format: 2` only when a frame has a `hold` of its own: older IDEs read the others. Joined sprites and every
  frame at once are one `Edit::Several` (all or nothing), one step for Ctrl+Z.
- A project's window state (`debug`, `bookmarks`) is `.clockcycle/<name>.json` through `project_state_load` and `_save`; the backend
  allows only names it knows. Find Results and bookmarks name files by their host path, as rust-analyzer does: `ide.inProject`.
- In a designer (`.designer`) the designer's keys come first: `designerKeys()` in `commands.ts`, `App.svelte` lets the global
  command yield. Ctrl+- is Zoom Out there and Ctrl+Shift+F Fix Colors, as in Visual Studio's designers.
- Shift+- gives the key `_`: `strokeOf` reads it as `-`, or Ctrl+Shift+- never matches.
- Navigate Backward waits 150 ms before it records again (the editor moves the cursor after the jump), and the editor 60 ms after a
  file changed: a test that moves at once after Back loses that move.
- `[vice] expansion` in `project.toml` gives VICE an REU or a GeoRAM; a file is `format = 2` only with one, so older IDEs read the
  others. Disks for drives 9 to 11 (`[[package.metadata.c64.disks]]`) come back from the tool host in `Built::drives`; with them
  the IDE starts a new VICE each time. Each build copies the disks into `build/` anew: a database on them begins again.
- A database (`c64-data`) is a relative file on the program's own disk: named like the project, it finds the program and says
  `NoDatabase`. The gallery's names have a space. The SDK's own test never sees it: its drive 8 disk is empty.
- `--small` shrinks with the tool host's own copy of the SDK's `shrink` (`toolhost/src/small.rs`), not with the project's SDK:
  a fix there reaches the IDE only with a new tool host. Since the SDK's f600fc9 it shrinks as far with debug information as
  without. `stack_reserve` moves the limit: the tool host takes `Report::kept()`.
- The gallery's drawings of the C64's screens are checked by rendering them: the IDE's window (`CLOCKCYCLE_TEST`, WebView2 with
  `--remote-debugging-port`) and Playwright's `connectOverCDP`, a script in the scratchpad. A lone `msedgewebview2.exe` doesn't run.
- A worktree that builds into this `target` leaves test binaries with its own path in `env!("CARGO_MANIFEST_DIR")`, and `cargo test -p`
  reuses them after the worktree is gone ("cannot find the path"): touch the test's file. `--workspace` builds another variant.
- To test a commit of the SDK while its session works on: `git --no-optional-locks archive <commit>` into the scratchpad, and
  `CC_SDK` at its `c64-rs`. Every program compiles `c64-expansion` (the facade depends on it), with its build script.
- Every C64 program compiles a build script for the PC (`c64-expansion`'s), and on Windows rustc links it with Microsoft's
  `link.exe` and the Windows SDK: without Visual Studio's C++ build tools nothing builds. The tool host checks for them as rustc
  finds them (`find-msvc-tools`, `os::build_tools`); Setup installs Build Tools 2022 through winget (`toolhost/src/buildtools.rs`).
- The installer brings the SDK from `target/sdk`, which `release.ps1` takes from the SDK's last commit with `git archive`. Tauri
  copies resources beside the IDE in `target/release` as well: the script removes that `sdk`, or the window test finds an SDK
  beside the IDE. CI's `upload-artifact` leaves hidden files out unless asked: the SDK's `.cargo` needs `include-hidden-files`.
- The SDK's website (`doc`: guide and API, `en/` and `de/`) is built only by the SDK's xtask; its releases carry it inside
  `c64-sdk-<tag>-windows-setup.exe`: a tar archive appended to the program, then its FNV-1a sum, its length (8 bytes each) and
  `C64SDK\0\1`. `release.ps1` takes `doc` from the release that `git describe --tags --abbrev=0` names (CI checks the SDK out with
  `fetch-depth: 0` for it); `cc_project::sdk::site` finds it beside any `c64-rs`. `CLOCKCYCLE_EXPLORER_LOG` also takes what the
  browser would open (`help::logged`).
- SourceForge answers a script with an empty page, but `downloads.sourceforge.net/project/vice-emu/...` redirects to a mirror:
  `toolhost/src/vice.rs` downloads VICE's zip from there and pins its SHA-256.
- Python on Windows writes `\r\n` in text mode; the repository is LF (`.gitattributes`), and Git Bash's grep doesn't show the
  `\r`. Write files with `newline="\n"` or in binary mode.

## Building C64 programs

The compiler is the one the SDK pins (rust-mos-sync, since its ADR 0076), installed by the SDK's `toolchain::ensure` into
`%LOCALAPPDATA%\viceboot\mos\<release>` (`VICEBOOT_CACHE` moves it). It needs `RUSTC_BOOTSTRAP=1`, and its linker is a `.bat`:
`Toolchain::cargo()` sets both. Always build with `--release`: the program doesn't compile at `opt-level = 0`. Tests on this PC put
the compiler and the tool host's cache into the scratchpad (`VICEBOOT_CACHE`, `CLOCKCYCLE_CACHE`): nothing gets installed.

## Status

- M0 discovery and architecture: done, approved 2026-12-14
- M0.5 toolchain test: done 2026-12-14. Stay on the SDK's Rust 1.87 (`docs/TOOLCHAIN-TEST.md`)
- M1 skeleton IDE: done, approved 2026-12-14. Released as v0.1.0
- M2 debugger v1: done, approved 2026-12-14
- M3 asset pipeline, sprites, memory planner: done, approved 2026-12-15. Released with M2 as v0.2.0. Open: `.spd` after version 1 needs its layout or sample files
- M4 character sets, tiles and maps: done, approved 2026-12-15. Open: CTM import needs CharPad files to test with
- M5 image editor v1: done, approved 2026-12-15. Open: converting a colourful picture to hires loses much colour
- M6 SID engine, tracker, effects: done, approved 2026-12-15. Open: multispeed, two SIDs; the sound needs the user's ears
- M7 tracker formats, SID player, presets: done, approved 2026-12-15. Open: SID-Wizard, songs too big for our 254 table steps
- M8 debugger v2: done, approved 2026-12-15. Open: the Ultimate only against a pretend device
- M9 image editor v2: done, approved 2026-12-15. Open: layers, IFLI, character modes as pictures, VICE's palettes, the viewer's FLI on NTSC
- M10 docs, gallery, demo effects: done, approved 2026-12-15. Effects only where the SDK has them (decided 2026-12-15); the
  ones left open came in M13
- M11 learning module and MCP: done, approved 2026-12-16
- M12 installer, polish, release: done, approved 2026-12-16, released as v0.3.0 (signed). Waiting for the user: the test on a
  clean PC without WSL (`docs/RELEASE.md`). The Rust side's messages, the manual and Help became German in M16
- M13 demo effects from the SDK: done, approved 2026-12-16
- M14 music: multispeed, two SIDs, bigger tables: done, approved 2026-12-16
- M15 image editor v3: done, approved 2026-12-16. Open: IFLI in a program needs the SDK
- M16 German everywhere: done, approved 2026-12-17. The gallery's READMEs and the manual's pictures came in M17
- M17 German gallery and pictures: done, approved 2026-12-17
- M18 building without WSL: done, approved 2026-12-18. Released with M13 to M17 as v0.4.0 (unsigned), 2026-12-19. The SDK pins `v1.100.1-mos.5` since 2026-12-19 (its `d696e5c`); it passes all checks
- M19 Markdown as pages, the gallery explained: done, approved 2026-12-20. The SDK's own documentation is its session's
- M20 professional editors (Project Explorer, Rebuild and Clean, the piano, selections and more for sprites and pictures): done,
  approved 2026-12-20
- M21 Find and Replace in Files, bookmarks, Navigate Backward and Forward, Tools > Options: done,
  approved 2026-12-20
- M22 the SDK's new examples (`ui`, `expansion`, its 4d4f495): done, approved 2026-12-21. Tested in full against the SDK's 743efd5 (R2e: every program's start puts the KERNAL's vectors back;
  five moving examples have new pictures). Up to its v0.2.0 (93c170c) only the RAM disk and the database changed:
  screens, stock and shop still fit and show their pictures.
  `RamDisk` and its KERNAL drive came with the SDK's v0.2.0; the IDE doesn't show them yet
- M23 installing everything (the SDK in the installer, Setup installs the C++ build tools and downloads VICE): done, approved
  2026-12-21. Released with M19 to M22 as v0.5.0 (unsigned), 2026-12-21. The build tools' install through winget hasn't run on a PC without them
- M24 the SDK's documentation in the IDE (Help > SDK Guide, SDK Reference from the SDK's website): done, approved 2026-12-21. Released as v0.5.1 (unsigned), 2026-12-21

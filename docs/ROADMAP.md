# Roadmap

Approved on 2026-12-14. The milestones are those of the spec, §14, with changes from what Phase 0 found.

**About the estimates.** They are weeks of focused work for one developer, and they are judgement, not measurement.
Expect them to be off by half in either direction until M1 and M2 give us a real pace. Re-estimate after M2.
The rule that the SDK stays unchanged moves work to us in M4, M9 and M10, so expect the upper end there.

## Suggested changes to the spec's plan

1. **Add M0.5, a one-week toolchain test.** Rust 1.100 for the 6502 exists, and so does a Windows compiler. Both affect M1, the installer
   and inline assembly. Better to know before building on 1.87.
2. **Move DWARF work forward.** Line tables and raster breakpoints already work in a prototype, so they go into M2. M8 gets smaller.
3. **Cycle counter for `.s` files**, not for assembly inside Rust. That does not exist with the current compiler.
4. **M10 overlaps with the SDK.** It plans its own effects, loader and packer. Before M10 we check what exists by then and write only the rest.

## Milestones

| # | Milestone | Weeks | SDK gaps we close ourselves | Main risk |
|---|---|---|---|---|
| M0 | Discovery and architecture | done | – | – |
| M0.5 | Toolchain test ([result](TOOLCHAIN-TEST.md)) | done in a day | G-01 | newer compiler breaks the SDK's timing or size |
| M1 | Skeleton IDE ([manual](manual/README.md)) | done, approved 2026-12-14 | G-02, G-03, G-04 | WSL setup on other PCs |
| M2 | Debugger v1 ([manual](manual/README.md#the-debugger)) | done, approved 2026-12-14 | G-05 | stepping through optimised code feels jumpy |
| M3 | Asset pipeline, sprites, memory planner ([manual](manual/README.md#sprites)) | done, approved 2026-12-15 | G-06, G-07, G-11 | `.spd` newer than version 1 |
| M4 | Map and charset editor ([manual](manual/README.md#maps)) | done, approved 2026-12-15 | G-08 | CTM files: none to test with yet |
| M5 | Image editor v1 ([manual](manual/README.md#pictures)) | done, approved 2026-12-15 | G-09 (PETSCII) | quality of photo conversion |
| M6 | SID engine, tracker, effects ([manual](manual/README.md#music)) | done, approved 2026-12-15 | G-10 | the 6502 player; nobody but you can judge the sound |
| M7 | Tracker formats, presets ([manual](manual/README.md#import-and-export)) | done, approved 2026-12-15 | – | SID-Wizard: nothing to test with yet |
| M8 | Debugger v2 ([manual](manual/README.md#the-debugger)) | done, approved 2026-12-15 | – | call stack without frame information; the Ultimate is tested against a pretend device only |
| M9 | Image editor v2 ([manual](manual/README.md#pictures)) | done, approved 2026-12-15 | G-09 (FLI) | cycle-exact FLI display code |
| M10 | Docs, gallery, demo effects ([manual](manual/README.md#examples)) | done, approved 2026-12-15 | G-07, G-12, G-13 | effects the SDK doesn't have yet |
| M11 | Learning module, MCP ([manual](manual/README.md#lessons), [MCP](MCP.md)) | done, approved 2026-12-16 | – | amount of content to write |
| M12 | Installer, polish, release ([release](RELEASE.md)) | done, approved 2026-12-16, released as v0.3.0; the clean PC is the user's | G-03 | WSL2 on a clean PC |
| M13 | Demo effects from the SDK ([manual](manual/README.md#examples)) | done, approved 2026-12-16 | G-13 | effects that corrupt memory on some C64s (VSP) |
| M14 | Music: multispeed, two SIDs, bigger tables ([manual](manual/README.md#music)) | done, approved 2026-12-16 | – | the player's size and time per frame |
| M15 | Image editor v3: layers, IFLI, character modes, VICE's palettes, NTSC FLI, hires colours ([manual](manual/README.md#pictures)) | done, approved 2026-12-16 | G-09 | IFLI in a program needs the SDK |
| M16 | German everywhere: the Rust side's messages, the manual, Help ([manual](manual/README.md#setup)) | done, approved 2026-12-17 | – | amount of text |
| M17 | German gallery and pictures: the examples' READMEs, the whole end-to-end test in German, the German manual's pictures | done, approved 2026-12-17 | – | texts that look the same in English and differ in German |
| M18 | Building without WSL: the tool host for Windows, the SDK's rust-mos-sync, rust-analyzer of its own ([manual](manual/README.md#setup)) | done, approved 2026-12-18, released with M13 to M17 as v0.4.0 (unsigned) | G-01, G-02, G-14 | |
| M19 | Markdown as pages, the gallery explained: every example's README with drawings, the programs commented ([manual](manual/README.md#examples)) | done, approved 2026-12-20 | – | drawings that say more than the SDK measured |
| M20 | Professional editors: Project Explorer with the build, Rebuild and Clean, the piano under the patterns, selections, mirrors, joined sprites, frame times, pens, patterns, text, a picture to trace ([manual](manual/README.md#the-project-explorer)) | done, approved 2026-12-20 | – | a sprite turned in small steps loses dots |
| M21 | Finding and going back: Find and Replace in Files, Find Results with F8, bookmarks and their window, Navigate Backward and Forward, Tools > Options ([manual](manual/README.md#finding-and-going-back)) | done, approved 2026-12-20 | – | Replace All without "Keep modified files open" saves at once, without Undo; Monaco's sticky scroll can keep a line of the file shown before |
| M22 | The SDK's new examples: menus, forms and lists on the desk and in the terminal, a database on two drives, REU and GeoRAM ([manual](manual/README.md#examples)) | done, approved 2026-12-21 | – | a database begins anew with each build |
| M23 | Installing everything: the SDK in the installer, Setup installs Microsoft's C++ build tools and downloads VICE 3.10 ([manual](manual/README.md#setup)) | done, approved 2026-12-21, released with M19 to M22 as v0.5.0 (unsigned) | – | the build tools' install untested on a PC without them |
| M24 | The SDK's documentation in the IDE: Help > SDK Guide, and SDK Reference without rustup, from the SDK's own website ([manual](manual/README.md#help)) | done, approved 2026-12-21, released as v0.5.1 (unsigned) | – | the website is the release's, not the commit's |
| | **Total** | **61–82** | | |

## What each milestone delivers

**M24 The SDK's documentation in the IDE.** Asked for 2026-12-21, when Help > SDK Reference turned out to need rustup and a
nightly on a PC that only has the installer, and the SDK's guide wasn't reachable at all. The SDK builds its documentation as a
website (its ADR 0080: guide, API, effects, examples and tools, in English and German) and ships it in its own releases, checked;
building it needs the SDK's whole xtask. So `release.ps1` takes that website from the SDK's release before the commit it bundles
(the release's installer, checked against its `SHA256SUMS`) and puts it beside the SDK as `doc`, where the SDK's installer puts it
too. **Help > SDK Guide** opens it in the IDE's language, **Help > SDK Reference** its API at once; a clone of the SDK still gets
its reference built with rustdoc. *Done when* both open on a PC without rustup, and the manual says so in both languages.

**M23 Installing everything.** Asked for 2026-12-21 with "a complete install and run solution": the installer brings the C64
SDK (`c64-rs`, the templates' pictures, `rust-toolchain.toml`, from the SDK's commit that the tool host was built from), and
the IDE uses it while Setup names no other; **Use the IDE's Own** goes back to it. The check found that every program needs
Microsoft's C++ build tools on Windows (`c64-expansion`'s build script is linked with `link.exe`): Setup checks for them as
rustc does (`find-msvc-tools`) and installs *Build Tools for Visual Studio 2022* with its compiler and Windows SDK through winget.
**Download VICE 3.10** takes VICE's own zip from SourceForge, checks its SHA-256 and unpacks it into the tool host's cache, so
the IDE brings no ROMs. *Done when* a new installation needs nothing by hand but three clicks in Setup, and the manual says so in
both languages.

**M22 The SDK's new examples.** Asked for 2026-12-20, when the SDK had added `ui` and `expansion` (its 4d4f495): a third group
in the gallery, "Examples: menus, forms and lists", with the desk, a form, a list from a database, the terminal, its form, 80
columns and a shop on two drives that runs in both looks; and *REU and GeoRAM* among the basics. A project's `project.toml` can
give VICE an REU or a GeoRAM (`[vice] expansion`, `expansion-size`; `format = 2` only then), and the IDE starts VICE with the
disks for drives 9 to 11 that `Cargo.toml` asks for, a new VICE each time. The memory map takes a program's `stack_reserve`,
shows the places of the desk and the terminal, and warns when the desk would draw over code under the KERNAL; a test reads
those places from the SDK's sources, so that a move in the SDK is noticed. Each example has its README in both languages with
drawings drawn from the programs' own pictures in VICE, and the gallery's test runs each in VICE with its expansion and drives. The SDK's `RamDisk` waits until it is stable. *Done when* all examples build and show
their picture in VICE, and the manual has the settings in both languages.

**M21 Finding and going back.** Promised after M20: Find in Files (Ctrl+Shift+F) and Replace in Files (Ctrl+Shift+H) in the
project, the open documents, the document in front or the SDK, with case, whole words, Rust's regular expressions and file types
(`!` leaves out). The search is `cc_project::find`, in the backend; open files count with their unsaved text. Find Results lists
the lines by file, F8 and Shift+F8 go through them while it is shown, and Replace All changes the files in the editor as one undo
step each, or saves them when they shouldn't stay open. Bookmarks (Ctrl+K, Ctrl+K and the rest of Visual Studio's chords) move with
their lines, have names, a window of their own, and are kept for each project in `.clockcycle/bookmarks.json`. Navigate Backward
and Forward (Ctrl+-, Ctrl+Shift+-, the mouse's side buttons) remember places in other files or ten lines away. Tools > Options has
the pages Environment (open the last project at the start, the language), Fonts, Text Editor, Tabs, Projects and Debugging. In
the image and map editors their own keys come before the IDE's. *Done when* the manual has all of it in both languages and the
end-to-end test does it in both.

**M20 Professional editors.** Asked for 2026-12-20: the build's output in Project Explorer, File Explorer from it, Rebuild and
Clean, the tracker's keyboard bigger and under the patterns, Clear in the sprite and image editors, and what else makes the
editors professional. Project Explorer shows the `build` folder greyed, starts a `.prg` or `.d64` with a double click, and has a
context menu (Start in VICE, Open Folder in File Explorer, Copy Full Path); a tab has one, too. Build > Rebuild (Ctrl+Alt+F7)
and Clean: the tool host's new job `clean` removes the project's build and leaves the SDK compiled. The piano has four octaves
under the patterns, the PC's keys on its keys in the keyboard's layout, and lights the notes each voice plays. The sprite editor
gets a rectangle selection that moves, copies and pastes, drawing mirrored, Invert, Swap Inks, every frame at once, Clear Sprite,
the 63 bytes and a status line, a time for each frame (the sheet's format 2, written only when a frame has one), Turn into 4, 8
or 16 frames, a mirrored copy, and two or four sprites drawn as one. The image editor gets pens of 1 to 5 dots, round or square,
six patterns, text in the C64's characters as a brush, Replace Color, moving by a dot or a field around the edges, Export
Selection (PNG or the C64's bytes of its fields), a picture to trace that isn't saved, and a status line with the field's
colours. *Done when* the manual has all of it in both languages and the end-to-end test does it in both.

**M19 Markdown as pages, the gallery explained.** Asked for 2026-12-19: Markdown was shown as its text, and the examples' READMEs
said too little about how things work. A `.md` file opens as a page (View > Code and View > Preview switch, F7 and Shift+F7),
with code in the editor's colours, the boxes of `> [!NOTE]` and the like, and links that open files, headings or the browser.
All 27 examples get READMEs in English and German of the same shape: what you learn, how it works, timing, the program piece by
piece, Rust or assembly, the SDK's functions they use, memory, things to try. Their drawings (SVG, moving where the C64 moves)
come from `scripts/diagrams.mjs`, which `check.ps1` compares; every number in them comes from the program, the SDK's sources or
its measurements. Every function, constant and number in the programs has its comment. The SDK's own documentation is the
SDK's session's (decided 2026-12-19). *Done when* every example has both READMEs with drawings, the gallery passes in VICE,
and the end-to-end test opens a README as a page in both languages.

**M18 Building without WSL.** Asked for 2026-12-17, after `rust-mos-sync` passed every test on Windows ([toolchain test](TOOLCHAIN-TEST.md)).
The SDK makes the same step (its ADR 0076: `cargo c64` installs rust-mos-sync for Linux and Windows). The tool host becomes a Windows program
beside the IDE, built against the SDK's `cargo-c64` as before, and installs the compiler the SDK pins. It cancels with a job object
instead of a process group, and its `-g` for `.s` files stands in a `.bat` before the SDK's. rust-mos-sync has no rust-analyzer: the tool host
downloads a pinned release and checks its SHA-256. WSL, the choice of a Linux and the translation of paths go. *Done when* the
whole check (`check.ps1 -All`, both languages of the end-to-end test) passes on Windows without WSL. Small programs (`--small`) link through the tool host
(G-14); the gallery's pictures were written anew for Rust 1.100, and the tracker's window asks for the sound's state one question at a time.

**M0.5 Toolchain test.** Build the SDK and its examples with `rust-mos-sync` 1.100. Compare size, the SDK's own test suite, and
debug information. Test Kassane's compiler in a sandbox. The SDK itself stays unchanged; everything runs on a copy. *Done when* there is a recommendation with numbers.

**M1 Skeleton.** Workspace, CI, `CLAUDE.md`. Project wizard, Monaco with rust-analyzer, problems panel, size view, Build & Run.
Menus and a toolbar as in Visual Studio. A first-start check for WSL2, the compiler and VICE 3.10, with help for what is missing. *Done when* "Hello C64" builds and runs with one click.
Build output of deleted projects (`~/.cache/clockcycle/target` in Linux, some hundred megabytes for each) is removed since M2: a day
after the project is gone, or when nothing was built for 60 days.

**M2 Debugger v1.** Breakpoints on lines, addresses, conditions, hit counts, memory and **raster lines**. Stepping by line and instruction,
over interrupts. Registers, memory with banks, mixed disassembly, `static` variables, and locals where they exist. A debug adapter (DAP) offers the same
to other editors; there is no extension for VS Code. *Done when* you can step through Hello C64 at both levels.

**M3 Assets and sprites.** First a test of the editor design; its result is in [ARCHITECTURE](ARCHITECTURE.md#4-editors-and-ipc): WebAssembly in the
webview, and the file's text is the document. Sprite editor with a stage, import and export, generated handles, changes in the running program,
memory map that shows and checks. Of SpritePad's files only version 1 is there, and no real file has been tried yet. *Done when* a sprite drawn in the IDE moves on the screen.

**M4 Maps.** Charset, tile and map editors, flags, entities, CTM. *Done when* a scrolling level made in the IDE runs in VICE.
*Done 2026-12-15* without CTM, ECM, auto-tiling and compression: CTM needs real files to test with, the others come when a game needs them.
No scroller of our own was needed: bigger tiles become the SDK's tiles of 2 x 2 characters when the code is generated.

**M5 Image editor v1.** Deluxe Pixel's engine moved into `cc-paint`, cell rules, hires, multicolour, PETSCII, photo import, Koala and
Art Studio. *Done when* an imported photo, cleaned up, shows in a running program.
*Done 2026-12-15.* Pictures are text, as sprites and maps are (ARCHITECTURE §4, with the numbers). Also Advanced Art Studio, Doodle!, raw
bytes and PETSCII bytes. Deluxe Pixel's code wasn't needed yet: its gradients, stencil and brush shapes move with M9. Without layers,
curves, polygons and gradients.

**M6 Music.** CPU and SID core, the 6502 player, tracker with MIDI, instrument tables, effects designer, raster-time display.
Plan listening sessions with you every two weeks. *Done when* a tune and effects from the IDE play in a game example.
*Done 2026-12-15.* Our own CPU core (Dormann and Harte test suites pass) and assembler; the player in `c64/cc64-player`; tracker with
orderlists, patterns, instruments with wave, pulse and filter tables, vibrato, hard restart, 12 pattern commands; on-screen piano, PC keys
and MIDI; sound-effect designer with eight presets; raster time, registers and oscilloscope; PSID export. The tests check the player's SID
writes frame by frame, and VICE plays a tune and an effect from a song file. Not yet: multispeed, two SIDs, imports (M7). The sound itself
needs your ears.

**M7 Formats and presets.** `.sng` first, since its format is documented. Then SWM, CT and SF2 by importance. PSID, PRG and WAV export.
Register-log analysis of HVSC tunes on your PC, and an original preset library. *Done when* the compatibility matrix is filled and tested.
*Done 2026-12-15.* Import of GoatTracker 2 (99.4 % of its 14 examples sound the same, frame by frame), SID Factory II's driver 11 (92.7 %
of 48 songs; 6 too big for ours) and CheeseCutter 2 (94.8 % of 10; 2 too big, 2 multispeed); export as GoatTracker 2 (there and back
99.5 %), PSID v2NG, a C64 program and WAV. A SID player for `.sid` files and those songs, with an analysis of the techniques a player uses.
The player got commands D, E and a tempo for each voice, grooves, `+++`, a first frame and waits in the wave table. Nine library
instruments with a demo pattern and the technique's history, seven more sound-effect presets, Random and Mutate. The matrix is in the
manual and in Music > Song Formats. Not yet: SID-Wizard (no documentation or songs to test with here), multispeed, two SIDs.

**M8 Debugger v2.** Structs, enums and slices shown as Rust values, call stack, chip views, sprite and charset viewers, CPU history,
hardware targets. *Done when* a local variable of a running Rust function can be inspected, with gaps clearly marked.
*Done 2026-12-15.* Slices are shown as their elements, enums with data and tuples as Rust writes them; the VICE test stops inside a
function and reads its local variable and a `static` slice of enums. **Debug > Windows** got Chips (VIC-II, SID, both CIAs, decoded),
Instruction History (VICE 3.10's CPU history, with lines), Graphics (VICE's picture, the 8 sprites and the characters from live memory;
Save C64 Screen As… as PNG) and Modules (Ctrl+Alt+U: the compile units, and what the debug information lacks as requests, also in
Output at each start). **Attach to Process…** (Ctrl+Alt+P) takes the IDE's VICE, a VICE or VICEBOOT at an address, or an Ultimate 64
or 1541 Ultimate over its REST API: run, look and patch, with steps and breakpoints greyed out. Measured gaps are in
[SDK-INVENTORY.md](SDK-INVENTORY.md) §8: no `.debug_frame`, parameters without a place at a function's start, a slice without any.
Not yet: an Ultimate on a real device (none here), a stub in the C64 for breakpoints there.

**M9 Image editor v2.** FLI, AFLI, all dithers and gradients, the remaining formats. *Done when* every format passes its round trip.
Done 2026-12-15: FLI (160 x 200, a background for each line) and AFLI (320 x 200) with the rules of the SDK's `fx::Fli`, the FLI bug and
the last three lines included; converting photos to them; the generated code shows them with `fx::Fli`, and the memory map checks that
the stack is below $C000. Tools: curve, polygon and filled polygon, gradient fill (along a line, around a point, from an area's edge)
with ordered, checker, Floyd–Steinberg and Atkinson dithers over the colours between two by brightness, background of lines, stencil,
drawing without seams, magnifier, brushes twice and half as big with their colours chosen anew. Formats: Amica Paint, FLI Graph 2.2,
AFLI-editor 2.0, FLI as bytes, PETSCII as Rust, and a program that shows any picture (`c64/cc64-viewer`, MIT or Apache-2.0, FLI exact
to the cycle); each has a round trip, and `cc-formats/tests/viewer.rs` compares every dot in VICE with the picture. Not yet: layers,
IFLI, the character modes as pictures, VICE's palettes, the viewer's FLI on NTSC.

**M10 Docs and gallery.** Nine basic examples, the demo effects in three difficulty groups, manual, hardware reference.
Write the basic examples along the way from M3 on. *Done when* all examples pass in VICE.
Decided 2026-12-15: effects only where the SDK has them; the rest waits for the SDK (G-13). Done 2026-12-15: 9 basic examples and
7 effects (`examples/`), in **File > New Project** with their pictures, each opening its README (why, memory, the SDK's functions,
"Try this"); the effects with a timing diagram and where Rust is enough and where the SDK's assembly does the work. Each builds and runs
in stock VICE 3.10 and must give its picture on a fixed cycle (`cc-examples/tests/vice.rs`), and each line of Rust in a README is a
line of its program. Cycle counts in the margin of `.s` files and their sum in the status bar, checked against the 4,441 counts in
the SDK's own comments. Help as in Visual Studio, in the browser: the manual, a C64 hardware reference, and the SDK's reference
from rustdoc (G-12). `small = true` in `project.toml` for `cargo c64 build --small`. `scripts/manual-pictures.ps1` copies the
manual's pictures from the end-to-end test. Not yet: the effects of G-13, VSP and AGSP.

**M11 Learning and MCP.** Course player, automatic checks, five courses, drift check. A read-only MCP server (inventory, build, run,
screenshot) is small and useful to us earlier, so it can come with M2. *Done when* an exercise is checked automatically and Claude can update a lesson.
Done 2026-12-15: five courses with 14 lessons, each with an exercise, quizzes of all three kinds (choice, a register's value, the
line with the bug) and whole programs that open as projects. **Help > Courses** and **View > Lessons** show them beside the editor;
**Build > Check Exercise** runs the program in a VICE nobody sees, frame by frame from the program's start, and says in words what is
not yet as the lesson asks; hints come one per failed check; progress, **Continue** and badges. `cc-mcp` with the spec's tools:
`sdk_inventory` compares the SDK's public items with `courses/sdk-api.txt`, `learning_update` and `learning_create` only propose,
the IDE shows the proposal in Monaco's diff view to accept or reject; `docs_check_drift` builds and checks lessons, examples and
snippets. The MCP server isn't in the installer yet (M12). The SDK now has DYCP and DYSP (`fx::sine`, after M10): G-13 can begin.

**After M12** (decided 2026-12-16): the open items of M3 to M12, as milestones M13 to M16, and M17 for what M16 left. Still blocked for want of
something to test with: SpritePad files after version 1, CharPad's `.ctm`, SID-Wizard songs, a real Ultimate.

**M17 German gallery and pictures.** Done 2026-12-17. **The gallery**: each of the 27 examples has a `README.de.md`, which a
new project gets as its `README.md` in German; a test holds it to the English one's headings, code and picture, and its
Rust to the program's. **The test in German**: `CC_LANGUAGE=de` runs all of `app/e2e/run.mjs` with the window and the Rust
side in German. `e2e/words.mjs` finds each English text's German in the window's and the Rust side's tables; texts that
functions make come from the same functions; `node e2e/words.mjs` finds a text without German before a run does. Its
first run found a German menu that underlined H twice (the editor's context menu, which the letter test didn't look at;
it does now). Its pictures showed that German menus wrote the keys Ctrl and Shift, and numbers as 32,764: now
Strg and Umschalt, as the German manual writes them, and 32.764 (`keyNames` and `digits` in the window's tables). **The pictures**: the German manual shows the German IDE, from that run, in `docs/manual/pictures/de`.

**M16 German everywhere.** Done 2026-12-16. **Messages**: every text of the Rust side that reaches the person (the
backend, the WebAssembly engine, the tool host, and the crates beneath them) is written `cc_lang::t!("English {x}")`. A
macro finds the German in the crate's `de.toml` while it compiles, so a missing translation is an error, and `format!`
checks that both have the same placeholders: 18 tables, 754 texts. The engine is told the language when it
starts, the tool host by `--lang de`, which an older one ignores. **Help**: the manual and the hardware book in German,
`README.de.md` beside each; Help opens the one in the IDE's language, and a test holds both to the same headings and
pictures. **The gallery**: each example's title and line in German. Left English on purpose: MCP and DAP (for programs,
not people), the code and comments the IDE writes into projects, the SDK's reference. The examples' READMEs and the
manual's pictures followed in M17.

**M15 Image editor v3.** Done 2026-12-16. **VICE's palettes**: the editors read the `.vpl` files of the VICE the IDE uses
(27 here; its `colodore` and `pepto-pal` are ours to the byte), and photos are converted with the palette shown. **Colours
of conversions**: mixes of two colours are judged by the light they give (a table of 17 steps for each pair), and
Floyd–Steinberg spreads its error in light: the error fell in 39 of 40 cases, a photo in hires keeps 84 % of its colour
instead of 58 %. **The viewer's FLI on NTSC**: it finds the machine by its last raster line and lengthens each line's code
by 1 or 2 cycles; the waits are measured in VICE for PAL, NTSC and the old NTSC, and the test checks every dot on all
three. **Characters as pictures**: hires, multicolour and ECM, up to 256 characters of the picture's own (ECM 64), with
shared colours; fields that look the same share a character, and Fix Colors merges shapes that look alike. They convert
best with Bayer (ECM 0.039 on the test scene), become a `CharPicture` with the SDK's `Characters`, and
VICE shows set, screen and colours exactly. **Layers**: the picture's own and any number over it, with `.` where they
have no dot; the C64's rules apply to what is seen, and their changes go to the layer that is seen there. **IFLI**: two
FLI pictures that share the colour RAM, shown in turn a hires dot apart; the FLI rules count both pictures' lines in a
field, so the shared colour RAM needs no rule of its own. A photo's second picture makes up for what the first lacks:
15 to 25 % nearer than FLI in all ten tests. The viewer copies the second picture under the chips and swaps the VIC's
bank and XSCROLL after the last line; VICE shows one of the two pictures, exactly, in each frame. The SDK has no IFLI, so
a program can't show it yet.

**M14 Music.** Done 2026-12-16. **Speed** calls the player 2 to 8 times a frame: its `init` sets CIA 1's timer, and the
program gets a PSID whose speed bits tell the SDK's `SidTune` to keep it. A **second SID** at `$D420`, `$D500` or `$DE00`
gives six voices and a second filter; the player is assembled for 3 or 6 voices (`voices` and `sid2` come in as constants),
the PSID is version 3, the tracker has six columns and a second register table, and VICE starts with `-sidextra 1` when a
song of the project needs it. Bigger tables: 190 patterns (`$C0` to `$FD` in an orderlist are 128 to 189) and two pages
of wave steps, 508. Imports: CheeseCutter's multispeed songs now come over and are compared (94.0 % of 14); SID Factory II
refuses 1 song of 53 instead of 6 of 48. The gallery's *Two SIDs, twice a frame* shows both in VICE. Pulse and filter
tables still have 254 steps; nothing refused needed more.

**M13 Demo effects.** The SDK now has every effect that M10 left open. Done 2026-12-16: ten examples in the gallery,
each a project with a README (how it works, a timing diagram, the code, Rust or assembly, what to try) and a picture
that VICE must show dot for dot: DYCP, sine scroller, DYSP, tech-tech, plasma, rotozoomer, vector cube, VSP, AGSP, and
a demo of three parts with `c64::demo`, its joins on the music's clock. Most follow the SDK's own examples of
`c64-fx` (MIT or Apache-2.0); VSP has none there and is our own. The demo needs `small = true` and its font outside
the program: `mem::copy_char_rom` refuses to write into it.

**M12 Release.** Signed installer, performance, accessibility, German. *Done when* it installs and works on a clean Windows PC.
Decided 2026-12-16: German for the window and all lessons, the manual and the hardware reference stay English; the test on a clean
PC is the user's, with the checklist in [RELEASE.md](RELEASE.md), not on the development PC. Done: `scripts/release.ps1` builds the
installer with `cc-mcp.exe` beside the IDE and signs every file with the token's certificate (`-Thumbprint`); CI makes it unsigned.
**Tools > Connect Claude** copies the command for Claude Code or the lines for Claude Desktop. **Tools > Setup** chooses English,
German or Windows' language; menus keep Visual Studio's German names, and a test wants each menu's letters unique in both. Each lesson
has a German twin that `cc-learn` holds to the same steps, code, answers and hints; checks speak German. The end-to-end test checks
the window with axe-core (WCAG 2.1 AA) at 20 places, after fixes to tab strips, lists, the tracker's grid, the disassembly,
contrast and panels that scroll; and it measures the start: 1.1 s to a usable menu bar the first time, 0.4 to 0.6 s after. Open: the Rust side's error messages, the manual and
Help in German.

## Risks

| Risk | Likelihood | Effect | What we do |
|---|---|---|---|
| The SDK changes under us | certain | medium | only its public API, generators per SDK version, everything compiled in CI |
| WSL2 scares beginners away | high | high | guided setup in M1, a native compiler if one passes the SDK's tests |
| The compiler stays frozen at 1.87 | medium | high | 1.100 builds the SDK but fails 8 of 125 test runs. Repeat the test with each release |
| Too many locals are optimised out | high | medium | say so in the UI, show statics and registers, keep `println!` easy |
| Music is correct but sounds bad | medium | high | your ears, early and often |
| CharPad, SID Factory II and CheeseCutter formats unclear | medium | medium | real files as tests; honest compatibility matrix |
| Scope: more than a year of work | high | high | each milestone is usable alone. M0.5 to M5 already make a game IDE |

## If time gets short

Cut in this order: dual SID, IFLI, SWM/CT/SF2 import, Ultimate 64, the harder half of the demo effects, courses four and five.
Don't cut undo and recovery, the compatibility reports, or tests in VICE.

## Decisions (2026-12-14)

1. Toolchain test M0.5: yes, including the unofficial compiler in a sandbox.
2. The IDE is GPL-3.0-or-later. Our C64-side crates are MIT or Apache-2.0.
3. Cycle-exact code lives in `.s` files until a compiler supports inline assembly.
4. VICE 3.10 is the minimum.
5. **Nothing in the SDK will be changed.** Gaps are closed on our side.

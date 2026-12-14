# Build a C64 Development IDE on Top of Our Rust C64 SDK

You are the lead engineer on a new desktop IDE for Commodore 64 development. The IDE's reason to exist is **tight integration with our own Rust C64 SDK**, which is still being developed. Anyone, from beginners to demo-scene coders, should be able to make games, demos, tools and music for the C64 with it, without leaving the IDE.

This is a large, multi-month project. Work in phases and milestones, keep every milestone shippable, and stop for my approval at the checkpoints marked **⛔ STOP**.

---

## 0. Ground rules

1. **The SDK comes first.** The SDK lives in `F:\src\c64power` (part of the VICEBOOT project). Read it before you design anything. Every editor in the IDE has to produce data that the SDK consumes natively: typed Rust handles and generated modules, not loose binary blobs the user wires up by hand.
2. **The SDK is a moving target.** Do not hard-code its API into the docs, the examples or the learning content. Everything that references SDK code must be **compiled and tested against the current SDK in CI**, so that drift shows up immediately (see §11 and §12).
3. **Changes to the SDK need approval.** If the IDE needs something from the SDK (debug info, an asset-loading API, a hook), write a proposal to `docs/sdk-requests/NNN-title.md` and ask me first. Don't silently patch the SDK.
4. **What you hear and see is what you get.** Music previews must run the *real C64 player code* on an emulated 6502 + SID. Graphics previews must follow real VIC-II constraints. The editors must never promise something the hardware can't do.
5. **No copyrighted content ships.** Study famous SID tunes, demos and pictures for *technique*, but every bundled song, picture, sprite and example has to be original or clearly licensed. Never bundle HVSC tunes or CSDb releases.
6. **Testing is mandatory.** Every file-format reader and writer gets round-trip tests with fixtures. Every SDK example gets a headless VICE run test. Every lesson exercise gets an automated check.
7. **Keep a living `CLAUDE.md`** in the repo with the architecture, conventions, build commands and current milestone status, so later sessions pick up cleanly.
8. Use subagents for parallel, well-separated work (for example, file-format parsers and the 6502/SID core), but keep the architecture decisions in one place.
9. **Nothing in the SDK will be changed.** It is being developed currently. This overrides rule 3 for as long as it stands.
10. **The IDE is like Visual Studio, not like VS Code.** No command palette, but real menus and toolbars.

---

## 1. Phase 0: Discovery and architecture (⛔ STOP at the end)

Use plan mode. Produce these files and nothing else:

- **`docs/SDK-INVENTORY.md`**
  - How the SDK compiles Rust to 6502 (rust-mos/llvm-mos, a custom backend, or something else) and the exact toolchain and versions.
  - Its crate structure, public API surface, memory model, IRQ/raster API, and how it handles graphics, sprites, sound, input and disk I/O.
  - Which **debug information** the toolchain emits: ELF/DWARF, line tables, symbol maps, variable locations (zero-page "imaginary registers", soft stack, statics). This decides how good source-level debugging can get, so test it with a real build and write down what actually works.
  - How inline assembly works, and how cycle-exact code can be written. Demo effects depend on this.
  - Gaps the IDE will need closed (each as an SDK request).
- **`docs/PRIOR-ART.md`**: Short notes on what to learn from existing tools, not to copy:
  - C64 Studio, CBM prg Studio, Relaunch64, and VS Code + Kick Assembler extensions
  - Retro Debugger (formerly C64 Debugger)
  - SpritePad and CharPad
  - Multipaint, Pixcen and Project One
  - GoatTracker 2, SID Factory II, SID-Wizard and CheeseCutter
  - VICE's monitor

  For each one, note the features users love and where we can do better through SDK integration.
- **`docs/ARCHITECTURE.md`**: The stack, crate layout, process model, IPC, plugin boundaries, project file format and asset pipeline, with diagrams in Mermaid.
- **`docs/ROADMAP.md`**: The milestones from §14, refined with your estimates and risks.

**Default stack.** Justify it or propose something better:
- A Rust workspace for all core logic: project model, asset formats, build orchestration, debugger (DAP), 6502 core, SID engine, MCP server.
- Desktop shell: **Tauri 2**, with a web frontend (TypeScript) for the UI. Use **Monaco or CodeMirror 6** for code, with **rust-analyzer via LSP**. Use Canvas/WebGL for the pixel, map and sprite editors and the piano roll.
- Audio runs natively in the Rust backend (`cpal`), never in the webview. SID emulation should be reSID-quality (for example the `resid-rs` crate or reSIDfp via FFI), with 6581 and 8580 models selectable.
- Windows is the primary target, with Linux and macOS as secondary targets. The Windows installer must be signable with a code-signing certificate on a USB token (signing happens on my machine, not in CI).
- Check whether code from my **Deluxe Pixel** project (Rust Deluxe Paint clone, github.com/4w50m3d3v516n3r/Deluxe-Pixel) can be reused for the image editor's tool engine: brushes, fills, gradients, spray, brush pickup. Report what fits and what doesn't.

**⛔ STOP.** Present the four documents and wait for approval before writing product code.

---

## 2. Project model and SDK integration (the core of the product)

- **Project file** (`project.toml`): SDK version, target (PRG, CRT/EasyFlash, D64/D81 disk image), memory layout, asset list, build profiles (debug/release), and VICE settings.
- **Asset pipeline.** Each editor saves a lossless **source format** (versioned, diff-friendly: RON or JSON plus PNG where it helps). The build step converts assets into C64 binary data and **generates Rust modules** with typed handles, for example `assets::sprites::PLAYER_RUN` or `assets::maps::LEVEL_1`, or whatever the SDK's idioms turn out to be. Builds are incremental and cached.
- **Memory map planner.** A visual view of all 64 KB: VIC bank, screen RAM, charset, bitmap, sprite data, music player and data, code, and IO/ROM banking. It detects conflicts (for example "sprite data overlaps charset", or "the music doesn't fit below $D000 with this bank configuration") and lets you drag blocks around. It writes the linker config and SDK settings.
- **Live link.** When an asset changes while the program is running in VICE, offer a hot-reload: patch the memory over the binary monitor where that's safe.
- **Templates.** A "New Project" wizard: empty, game (scroller/single-screen), demo part, music disk, tool.

---

## 3. Code editor and build

- rust-analyzer integration (completion, go-to-definition, inlay hints, diagnostics) configured for the 6502 target.
- Syntax highlighting for inline 6502 assembly inside Rust, plus a **cycle counter in the gutter** for asm blocks and hot loops, with raster-line budget hints (63 cycles per line PAL, bad lines, sprite DMA cost).
- SDK-aware hovers: register names ($D011 → "VIC control register 1, bit meanings…"), memory addresses and SDK docs inline.
- Problems panel, build output, a size report per segment, and a "where did my bytes go" view (symbol sizes from the map file).
- One-click **Build & Run in VICE**, plus **Build & Debug**.

---

## 4. Debugger (VICE)

Use the **VICE binary monitor protocol** (`x64sc -binarymonitor`, TCP, default port 6502). Don't screen-scrape the text monitor. Implement the debugger as a **Debug Adapter Protocol (DAP)** server in Rust, so it also works from VS Code as a bonus.

Required features:
- Launching and attaching (autostart a PRG, D64 or CRT; warp until the program reaches main).
- Breakpoints: source-line, address, conditional, hit-count. Watchpoints on memory read/write (VICE checkpoints). **Raster-line breakpoints.**
- Stepping: into, over and out, at both **source level and instruction level**. Handle IRQs sensibly, with an option to step over interrupt handlers and not land in them.
- Registers (A/X/Y/SP/PC/flags), a CPU history/trace view, and a disassembly view mixed with source.
- **Locals, arguments and globals** from DWARF where the toolchain provides them, including zero-page imaginary registers and soft-stack variables. Where debug info is missing, degrade gracefully to symbols and raw memory, and log exactly what's missing as an SDK/toolchain request.
- Memory viewer and editor with banking awareness (RAM vs ROM vs IO).
- VIC-II, SID and CIA register views with decoded fields. Sprite and charset viewers that read live memory.
- Screenshot and current-frame capture from VICE.
- **Transport abstraction.** Keep the debugger backend pluggable so that, later, it can target real hardware through VICEBOOT's USB bridges, or an Ultimate 64 / 1541 Ultimate over the network (check what their current firmware APIs support).

---

## 5. Image editor

Model the VIC-II modes, and have the editor **enforce each mode's constraints live**, with an optional "clash view" that highlights cells breaking the colour limits.

**Modes:**
- Hires bitmap (320×200, 2 colours per 8×8 cell)
- Multicolor bitmap (160×200, 3 + background per 4×8 cell)
- **FLI** and **AFLI**; **IFLI/interlace** as a stretch goal
- Standard char mode, multicolor char mode, ECM
- **PETSCII** mode with the full character set, both cases

**Tools.** Everything Deluxe Paint users expect, made C64-aware:
- Pencil, line, curve, rectangle, ellipse, polygon (filled and outlined), and flood fill.
- **Gradient fills** using dithered ramps over the C64 luminance order. Dither choices: ordered/Bayer, checker, Floyd–Steinberg, Atkinson. Directional, radial and shape gradients.
- **Spray paint** with size, density and dither-aware output.
- Brush pickup and custom brushes (DPaint style), stencil/mask, symmetry/mirror modes, and a tile-seamless mode.
- Zoom with pixel grid, an 8×8 / 4×8 cell grid overlay, layers (flattened to the C64 format on export), unlimited undo/redo, and a magnifier window.
- Selection, copy, move, flip, rotate 90°, and scale with re-quantisation.
- Colour picker with selectable palettes (Pepto, Colodore and the VICE palettes). The per-cell colour assignment can be locked or automatic.
- **"Fix cell"** helpers: auto-reduce a cell to legal colours with minimum visual error.

**Import.** PNG, JPG, GIF, BMP and WebP, plus whatever the `image` crate handles well. The conversion pipeline:
1. Scale and crop to the mode's resolution, with the correct pixel aspect ratio.
2. Map colours in a perceptual colour space (CIELAB or OKLab) against the selected palette.
3. Choose dithering.
4. **Run a per-cell colour optimisation** to pick the best colour set for each cell.
5. Show a side-by-side preview with sliders for brightness, contrast, saturation and dither strength.

**Export and import of C64 formats** (each with round-trip tests and fixtures):
- Koala Painter
- Art Studio (hires)
- Advanced Art Studio (multicolor)
- Doodle!
- Amica Paint
- FLI Graph
- an AFLI format
- raw bitmap/screen/colour binaries
- a self-displaying PRG viewer
- PETSCII as a screen dump and as SDK data
- PNG (for sharing)

Native project format: lossless and layered.

---

## 6. Sprite editor

- Hires and multicolor sprites (24×21), shared multicolours, per-sprite colour, X/Y expand preview.
- Overlay sprites (hires on top of multicolor), shown as one combined image.
- Animation frames with a timeline, onion skinning, an FPS preview, and ping-pong/loop modes.
- Tools: pixel, line, fill, shift/roll, flip, mirror, rotate, and copy between frames.
- A **multiplexer-aware preview** that warns when the planned layout puts more than 8 sprites on one raster line.
- Import and export of **SpritePad** formats (`.spd`), raw sprite data, and PNG sprite sheets.
- Generated SDK handles for sprites and animations, including sprite pointer calculation for the chosen VIC bank.

---

## 7. Map editor (charset, tiles and maps)

- A charset editor (hires, multicolor, ECM) with per-char colour and attributes (solid, ladder, hazard, and user-defined flags).
- A tile editor (configurable tile size, e.g. 2×2, 4×4, 5×5 chars) and a map editor with layers. Multiple maps share one charset/tileset.
- Tools: tile stamp, fill, rectangle, random brush, and auto-tiling rules.
- An **entity/object layer** for spawn points, enemies, triggers and pickups, with custom properties that the SDK reads as typed structs.
- Scroll preview (horizontal, vertical, 8-way) at the real C64 screen size.
- Import and export of **CharPad** formats (`.ctm`), raw char/tile/map data, and compression options with the decompressor provided by the SDK.

---

## 8. SID music composer / tracker and sound effects

### 8.1 Engine
- The playback engine is a **6502 music player routine** (hand-optimised asm, exposed through SDK bindings) running inside the IDE on an emulated 6502 + reSID-quality SID. The tracker always sounds exactly like the C64 build.
- The editor shows the player's **raster time usage** per frame (average and peak) and its memory footprint.
- Support 1× speed and multispeed (2×, 4×), PAL and NTSC, 6581 and 8580 filter models, and an optional stereo/dual-SID mode (second SID address configurable).

### 8.2 Tracker UI
- A classic per-voice orderlist plus pattern editor (GoatTracker-style workflow), with a keyboard-driven editing mode.
- A **piano keyboard**: on-screen, PC-keyboard mapping (tracker-standard layout), and **MIDI input** (e.g. `midir`) with velocity mapped to configurable parameters.
- Instrument editor: ADSR, **hard restart** (configurable), wavetable, pulse table (PWM sweeps), filter table (cutoff sweeps, resonance, routing), arpeggio/chord tables, vibrato (delay, speed, depth), portamento/tie notes, gate timing, and test-bit tricks.
- Pattern commands: portamento up/down/to note, vibrato, set ADSR, set wave/pulse/filter pointer, volume, tempo/speed tables, and funktempo.
- Oscilloscope and spectrum per voice, voice mute/solo, and live register view.

### 8.3 Presets inspired by the masters
Study the work of the great C64 composers through the **High Voltage SID Collection (HVSC)**: Rob Hubbard, Martin Galway, Ben Daglish, Tim Follin, Chris Hülsbeck, Jeroen Tel, Matt Gray, David Whittaker, Fred Gray, Jonathan Dunn, Charles Deenen, Reyn Ouwehand, plus modern scene composers such as Laxity, Drax, Jammer, LMan and Linus.

**You cannot listen to audio**, so analyse register-write dumps instead. Run the tunes through the 6502+SID engine headlessly, log the register writes per frame, and extract the *techniques*:
- Hubbard-style vibrato and pulse sweeps
- Arpeggio chord speeds
- Noise/pulse/triangle drum tables (bass drum, snare, hi-hat)
- Galway-style sample-like tricks
- Filter sweep basses
- Hard-restart variants
- Echo emulation across voices

Turn these into an **original preset library** (instruments plus short demo patterns) with notes on the technique and who popularised it. **Never ship transcriptions of their songs.**

### 8.4 Sound effects designer
- A dedicated SFX editor: a timeline of wave/pulse/frequency/ADSR steps, randomisation, and "mutate" buttons.
- A preset library of classic C64 effects: laser, explosion, jump, coin/pickup, power-up, hit, alarm, engine, teleport, menu blips, and drum hits.
- **Runtime integration.** SFX play on a chosen voice while the music runs (voice stealing with priority and automatic restore), exposed as a simple SDK API like `sfx::play(EXPLOSION)`.

### 8.5 Formats and compatibility
Be honest about compatibility. Each tracker uses its own player routine, so build a **compatibility matrix** (in the docs and the UI) with these levels:
- **Native import into our format** (best effort, with a report of what didn't convert): GoatTracker 2 (`.sng`), SID-Wizard (`.swm`), CheeseCutter (`.ct`), SID Factory II (`.sf2`).
- **Export** (with a round-trip test): GoatTracker 2 `.sng`. Add others where their formats are documented well enough.
- **Playback/inspection** of any `.sid` (PSID/RSID) file in the built-in SID player and analyser.
- **Output**: PSID `.sid` (v2NG header with correct metadata), a standalone `.prg` music player, and **SDK asset** (player plus data placed via the memory map planner). Also WAV render.

Research each format's documentation and source code before implementing it, and use real files as test fixtures (keep them out of the repo if their licence is unclear).

---

## 9. Examples: SDK basics

A browsable **Example Gallery** inside the IDE. Every example is a complete project that opens, builds and runs in VICE with one click, and is covered by a CI test. Planned progression:
1. Hello C64 (text, colours, border/background)
2. Keyboard and joystick input
3. Sprites: show, move, animate, collide
4. Charsets, tiles and maps: a single screen, then smooth scrolling
5. Bitmaps: show a Koala picture made in the image editor
6. Music and sound effects from the tracker
7. Raster interrupts: split screens and a stable raster
8. Disk I/O: loading levels, saving high scores
9. A small complete game that uses every editor (the "capstone" example)

Each example has a README explaining the *why*, the memory layout, and the SDK API used.

---

## 10. Examples: Demo-scene effects

A **Demo Effects** section that explains how each classic effect works on the hardware, then shows how to build it with our SDK and IDE. Each one includes an explanation, a timing diagram (raster lines/cycles), annotated code, a "try this" variation, and a VICE test that checks for a stable result (a screenshot comparison on a fixed frame).

Effects, roughly ordered by difficulty:
- Raster bars, colour cycling
- Smooth scrollers (1×1 and big-font)
- Sine scroller, DYCP
- Sprite multiplexer
- Opening the top/bottom border; opening the side borders
- FLD, line crunch, tech-tech
- Plasma, Kefrens bars
- Vector bobs / simple 3D
- Rotozoomer-style char effects
- FLI display, VSP/AGSP (with the VSP crash caveat explained)
- A music + effect demo part that ties it together

Be explicit about where compiled Rust is enough and where **cycle-exact inline asm** is required. Measure it, and show the cycle counts in the IDE's gutter.

---

## 11. Documentation

- **SDK reference.** Generated from the SDK's rustdoc and enriched with C64 context (registers, timing, memory). Searchable, offline, and versioned per SDK release.
- **IDE manual.** Every editor, every format, every shortcut, with screenshots generated automatically by a script.
- **C64 hardware reference** written for developers: VIC-II, SID, CIA, memory map, banking, timing (PAL/NTSC), bad lines, sprite DMA.
- All code snippets in the docs are **compiled and tested in CI** against the current SDK (doc-test style). A broken snippet fails the build.

---

## 12. Learning module (inside the IDE)

- **Courses → lessons → steps.** Steps are explanation, interactive code, quiz and exercise. Content lives in Markdown with frontmatter (id, SDK version range, prerequisites, estimated time), stored in the repo, separate from the code.
- **Exercises with automated tests.** The learner edits code in the IDE, and the checker builds it and runs it headless in VICE (warp mode, `-limitcycles`, and the debug cartridge's exit code or binary-monitor memory checks). It then gives specific feedback ("sprite 0 should be at X=100, it's at X=24").
- **Quizzes** (multiple choice, "predict the register value", "spot the bug"), with explanations.
- Progress tracking, badges, a "continue where you left off" button, and hints that unlock gradually.
- Courses at minimum: *C64 & SDK Basics*, *Graphics & Sprites*, *Making Music*, *Your First Game*, *Raster Tricks & Demo Effects*.
- UI and content are i18n-ready: English first, German second.

---

## 13. MCP server: Claude integration

The IDE runs an **MCP server** so that Claude (Claude Code or the Claude app) can work with the project and the learning content. Planned tools:
- `sdk_inventory`: the current SDK version, its public API, and its diff since the version a lesson targets
- `learning_list` / `learning_read` / `learning_update` / `learning_create`: CRUD for courses, lessons, quizzes and exercises (writes go through validation and produce a reviewable diff, never silent overwrites)
- `docs_check_drift`: compile and test all lessons, examples and doc snippets against the current SDK and report what broke
- `examples_list` / `examples_run`
- `project_build` / `project_run_vice` / `vice_screenshot` / `vice_read_memory`: so Claude can build, run and inspect programs
- `assets_list` / `assets_export`

**Main workflow:** when the SDK changes, Claude calls `docs_check_drift`, then proposes updates to lessons, examples and docs through `learning_update`. The human reviews the diff in the IDE and accepts or rejects it.

Document the server's setup for Claude Code and the Claude desktop app in `docs/MCP.md`.

---

## 14. Milestones

Every milestone ends with a demo I can run, green CI, updated docs and an updated `CLAUDE.md`. **⛔ STOP after each milestone** and show me what was built.

| # | Milestone | Done when |
|---|---|---|
| M0 | Discovery & architecture (§1) | Four documents approved |
| M1 | Skeleton IDE: project model, code editor + rust-analyzer, build, run in VICE | "Hello C64" template builds and runs with one click |
| M2 | Debugger v1: breakpoints, stepping, registers, memory, disassembly | Step through Hello C64 at source and instruction level |
| M3 | Asset pipeline + sprite editor + memory map planner | A sprite drawn in the IDE moves on screen via generated SDK handles |
| M4 | Map editor + charset editor | A scrolling level made in the IDE runs in VICE |
| M5 | Image editor v1 (hires, multicolor, PETSCII; core tools; PNG import; Koala/Art Studio export) | Import a photo, clean it up, show it in a running program |
| M6 | SID engine + tracker v1 + SFX designer | A tune and SFX composed in the IDE play in a game example |
| M7 | Tracker formats + .sid/.prg export + master-technique preset library | Compatibility matrix filled in and tested |
| M8 | Debugger v2: locals/DWARF, raster breakpoints, VIC/SID/CIA views | Inspect a local variable in a running Rust function |
| M9 | Image editor v2 (FLI/AFLI, gradients, dither suite, all formats) | All formats round-trip in tests |
| M10 | Docs, example gallery, demo effects | All examples pass CI in VICE |
| M11 | Learning module + MCP server | A lesson exercise is checked automatically; Claude updates a lesson via MCP |
| M12 | Polish, installer (signable), performance, release | Installable build on a clean Windows machine |

---

## 15. Definition of done (every feature)

- It works end to end, from the editor through the SDK to running in VICE.
- It has tests: unit, format round-trip, and VICE integration where applicable.
- It's documented in the IDE manual, with keyboard shortcuts.
- Undo/redo works, and nothing loses user data: autosave, plus crash recovery for all editors.
- There's no UI freeze. Heavy work (conversion, builds, analysis) runs in the background with progress and cancel.

---

**Start now with Phase 0.** Read `F:\src\c64power`, then produce the four documents from §1 and stop.

# SDK inventory

Phase 0 snapshot, 2026-12-14. SDK: `F:\src\c64power`, commit `7c5b261`, plus 32 uncommitted entries in the working tree
(mostly the new `c64-data` crate). This describes one moment of a moving target. From M1 on, the API listing should be
generated from the SDK and checked in CI, and this file should shrink to the parts that need explaining.

**How to read the evidence.** *Measured* means I built or ran it for this document, on a copy of the SDK in WSL. *SDK docs*
means the SDK's own ADRs or `docs/c64-notes.md` say so and I did not repeat it. Nothing here was tried on a real C64.

## 1. The findings that change the plan

| # | Finding | Consequence |
|---|---|---|
| 1 | **Source-level debugging works.** With `debug = 2`, a breakpoint on a Rust line stopped a running program in VICE, and a local struct was read back with the right values. *Measured* | The debugger in the spec is realistic. DWARF work can start in M2 |
| 2 | **Many scalar locals cannot be shown.** The compiler keeps them in registers and records no location. *Measured* | "Locals" will have gaps. The UI must say "optimised out" and never guess |
| 3 | **There is no inline assembly.** `asm!` and `global_asm!` both fail with E0472. *Measured* | Spec §3 (cycle gutter for asm inside Rust) and §10 must target `.s` files instead |
| 4 | **The compiler is Linux-only.** On Windows everything goes through WSL2. *SDK docs, and the installer's code* | The IDE needs a toolchain host in WSL. A clean Windows PC needs WSL2 before it can build. **No longer since M18:** the SDK installs rust-mos-sync for Windows too (its ADR 0076), and the tool host runs on Windows |
| 5 | **The SDK already consumes most asset kinds natively** (`Picture`, `Shapes`, `Characters`, `Tiles`/`Map`, `SidTune`) | Generated modules can be thin: typed statics in the form the SDK already takes |
| 6 | **The compiler is frozen at Rust 1.87** (March 2025), but newer builds now exist elsewhere, see §3 | Decide on the toolchain before M1 |

## 2. Toolchain

| Part | Version | Origin |
|---|---|---|
| Rust | rust-mos 1.87.0-dev, LLVM 20 | `mrk-its/rust-mos`, prebuilt for Ubuntu 24.04. Last push 2025-03-11 |
| Linker, assembler, C runtime | llvm-mos-sdk v23.4.0, clang 24 git | `llvm-mos/llvm-mos-sdk`, maintained. Also published for Windows and macOS |
| Target | `mos-unknown-none`, linker `mos-c64-clang` | `c64-rs/.cargo/config.toml` |
| Build tool | `cargo-c64` 0.1.0 (a library with a small `main`) | in the SDK repository, MIT or Apache-2.0 |
| Emulator for tests | VICE 3.10, the SDK's own headless Linux build | the PC's PATH has VICE **3.8** for Windows |

- Rust becomes 6502 code through an LLVM backend. `core` and `alloc` are compiled from source with `build-std`.
- Every build is a release build: `opt-level = "s"`, fat LTO, one codegen unit, `panic = "abort"`, overflow checks on.
- `-C target-feature=-static-stack` is mandatory. Without it, a function shared by the program and an interrupt handler
  overwrites its own variables (ADR 0040).
- Everything installs into `~/.cache/viceboot/mos` in WSL. `toolchain::ensure` returns an error on any other system.

**Build times** (*measured*, i5-13400F): full build from an empty target folder, including `core`, 12 s; edit and rebuild 0.9 s, the same whether the
project is in WSL or on a Windows drive, as long as the target folder is in WSL. Starting `wsl.exe` costs 0.13 s. The SDK's
documents say the first `core` build takes 8.5 to 9 minutes; I could not reproduce that.

**Optimisation levels** (*measured* on a small program):

| Setting | Result |
|---|---|
| `"s"` (the SDK's) | 12,805 bytes |
| own crate at 1 | 13,852 bytes, and *fewer* visible locals |
| everything at 1 / at 2 | 14,908 / 14,473 bytes |
| own crate at 0 | does not compile: LLVM cannot legalise a 128-bit division |

So there is no useful "unoptimised debug build". Debug and release should use the same code, with debug info added.

## 3. Newer compilers exist

The SDK's ADR 0036 chose the only option it knew of. I found two more.
**Both were tested on 2026-12-14, and neither is ready:** see [TOOLCHAIN-TEST.md](TOOLCHAIN-TEST.md).

| | `sbechet/rust-mos-sync` | `kassane/rust-mos-examples` (release) |
|---|---|---|
| Rust | **1.100.1**, released 2026-11-28 | 1.98-dev, 2026-06-09 |
| LLVM | 23.1 | 23 |
| Platforms | Linux x86-64, Docker | Linux, macOS ARM, **Windows x64** |
| Inline `asm!` | no, listed in its backlog | yes (*measured*) |
| Upkeep | CI follows every stable Rust, checksums published | one release, about 20 downloads per file |

Neither offers everything, and both make some SDK programs compute wrong results. `rust-mos-sync` looks like the better base: current and reproducible. Kassane's shows that a
Windows compiler and `asm!` are both possible. The SDK stays on its own compiler (§9, G-01).

## 4. Crates and public API

Workspace `c64-rs/`, MIT or Apache-2.0, all version 0.1.0. Programs use the facade crate `c64` and its `prelude`.

| Crate (as `c64::…`) | What the IDE cares about |
|---|---|
| `c64` | `main!`, `println!`, `screen`, `joystick`, `breakpoint()`, the panic screen with file and line |
| `c64-sys` (`vic`, `sid`, `cia`, `color_ram`) | typed registers with doc comments, usable for register hovers; `Color`, `Sprite`, `Voice`, `Mode` |
| `c64-mem` (`mem`) | `Config` ($01), `prepare!`, `VideoLayout`, `claim`, `Arena`, `Heap`, `zero_page!`, `under_kernal!`, stack high-water mark |
| `c64-irq` (`irq`) | `Raster::new`, `Raster::stable`, `set_rasters`, NMI and CIA handlers, `modify_control1` |
| `c64-kernal` (`kernal`, `file`, `disk`, `keyboard`, `clock`, `Float`) | ROM routines, files, keys, decimals |
| `c64-gfx` (`gfx`) | `Picture`, `Canvas`, `Shapes`, `Actor`, `Characters` |
| `c64-sound` (`sound`) | `notes!`, `Tune`, `Instrument`, `Effect`, `SidTune` |
| `c64lib-text` (`tiles`) | `Tile`, `Tiles`, `Map`, `View` (scrolls in all directions) |
| `c64lib-copper64` (`copper`) | raster lists: colours, bars, modes, scrolling per line |
| `c64lib-common` (`shape`, `rle`) | shapes drawn as text at compile time, RLE packing |
| `c64-iec` (`drive`), `c64-data` (`data`) | directories, relative files, sectors, drive memory, databases |
| `c64-test` | test programs on the C64, exit code, log, SID and file checks |
| `c64-ui` (`ui`) | business programs: `Desk` (a bitmap at `$E000` with its colours at `$D000`, menus, windows, boxes) and `Terminal` (the text screen at `$0400`, or 80 columns as a bitmap where the desk's lies); `Menu`, `Entry`, `field`, `checked`, `choice`, `browse` over a database or an expansion's `Records`; `Screen` for programs that run in both looks. The pointer's sprites: `$FF40`/`$FF80`, in 40 columns `$0380`/`$03C0` |
| `c64-expansion` (`expansion`) | an REU or a GeoRAM: `find`, `claim` with a catalogue in page 0, `Region::stash`/`fetch` (RAM) and `stash_io`/`fetch_io` (as the processor sees it), `Records`. Since its v0.2.0 also `RamDisk`, its KERNAL drive (`install_drive`, device 12) and `c64-data` on it (`Database::open_on_ram_disk`); the IDE doesn't show them yet: no example, and the memory map doesn't know their places |

Since 4d4f495 (2026-12-20) the gallery has their examples (M22), tested up to the SDK's v0.2.0 (`93c170c`). The IDE gives VICE an expansion from `project.toml` and starts
it with the disks for drives 9 to 11 that `Cargo.toml` asks for. A database is a relative file on the same disk as the program:
its name must not be the program's (both examples use a name with a space).

The SDK also has `c64-fx` (demo effects and FLI, in the gallery since M13), `c64-loader` and `c64-crunch`, which were still planned when this inventory began.

The SDK tests its own documentation, examples and pictures in VICE. The IDE should run on top of that, not repeat it.

## 5. Memory model

- A program starts at $0801 and ends below $CC00; 1 KB below $D000 is the soft stack. BASIC is switched out at the start.
- `mem::prepare!(Config::Io)` also removes the KERNAL and frees $E000–$FFF9. `under_kernal!` links code and tables there.
  They are loaded in low memory and copied up, so everything must still fit below $D000 while loading.
- Zero page: $22–$8F is shared by compiler and program, allocated by the linker.
- `VideoLayout` checks the VIC's bank and alignment rules at compile time.
- The SDK places assets **at run time**, at conventional addresses. The memory planner has to model these:

| What | Where |
|---|---|
| Sprite shapes (`Shapes`) | from $D000, RAM under the chips. 32 shapes, 64 while a picture is shown |
| Own characters | $D800, text screen $C000 |
| Picture | dots $E000, colours $C000 |
| `.sid` tune | the address it was made for; $A000 is recommended |
| `ui::Desk`, `ui::Terminal` in 80 columns | dots $E000–$FF3F, colours $D000–$D3E7, the pointer's sprites $FF40–$FFBF |
| `ui::Terminal` in 40 columns | the text screen; the pointer's sprites in the tape buffer, $0380–$03FF |
| What menus and boxes cover (both looks) | $D400–$DFFF, under the chips; with `use_expansion` in the expansion |
| `expansion::RamDisk::install_drive` (not stable yet) | $CE00–$CFFF; $8800–$9FFF swapped with the expansion while the drive works (LOAD, SAVE, OPEN, channel 15) |

`cc-plan`'s test `as_the_sdk_has_them` reads `ui`'s places from the SDK's sources (`check.ps1 -All`).

**Cost to know about:** assets inside the program are copied to these places, so they take memory twice.

## 6. Interrupts and cycle-exact code

- Entries are assembly that saves the registers and switches stacks. An ordinary handler starts about 280 cycles after its
  line (*SDK docs*).
- `Raster::stable` uses CIA 2 timer B. The SDK measured 0 cycles of spread on PAL and two NTSC machines. It costs about 8 raster lines.
- **Compiled Rust is never cycle-exact.** Timing-critical code lives in `asm/*.s`, assembled by a build script with
  `mos-c64-clang` and called as `extern "C"`. 8-bit arguments arrive in A, then X; pointers in `__rc2/3`.
- A cycle counter can therefore be exact for `.s` files (with ranges for page crossings and branches), and can only annotate
  the *disassembly* of compiled Rust.
- *Measured in M10:* the SDK's `.s` files write the cycles of 4,441 lines in their comments (`; 3`, `; 2/3`). The editor's counts
  (`cc-6502/src/timing.rs`) agree with all of them but one: `cpx LEN ; 2` in `c64-crunch/asm/check.s`, twice. `LEN` is `__rc8`,
  in the zero page, and `CPX` there takes 3 cycles. `crates/cc-6502/tests/sdk_cycles.rs` lists it as known.

## 7. Assets the SDK takes today

| Asset | SDK type | Limits that matter to the editors |
|---|---|---|
| Koala, Advanced Art Studio, Art Studio, Doodle | `Picture::new(include_bytes!)` or `gfx::load` from disk | recognised by file length only. No FLI, AFLI, Amica, PETSCII |
| Sprites | `Shapes::load(&[[u8; 63]; N])`, `Shapes::from_file` (64 bytes each) | colours and multicolour are set in code, not in the data. No overlays, no multiplexer |
| Charset | `Characters::from_file`, `set_codes` | 2 KB. No colours or attributes |
| Tiles, map | `Tiles<N>`, `Map::new(&[[u8; W]; H])` | tiles are **2×2 only, one colour each**; maps up to 255×255, uncompressed. No flags, no entities |
| Music | `SidTune` (PSID v1–4 or `.prg`), `notes!` | no RSID, no multi-SID. The player must accept its address; `with_effects` rewrites SID writes in the player |
| Effects | `Effect` | simple sweeps, no step table |
| Disk files | `[[package.metadata.c64.files]]` in `Cargo.toml` | `cargo-c64` **rejects unknown keys** there, so IDE settings need their own file |

## 8. Debug information

Test program: a function with a loop, a struct passed by reference, a `static`, and `println!`. It was run in the SDK's
headless VICE 3.10 and driven through the binary monitor by a Rust prototype using `gimli` and `object`.

| Question | Answer (*measured*) |
|---|---|
| Does it compile with full debug info? | Yes, `debug = 2` in the profile. DWARF 4, and `llvm-dwarfdump --verify` finds no errors |
| Does debug info change the program? | Slightly: 6,269 instructions instead of 6,271, 3 bytes shorter, two small blocks in another order. So cycle counts may differ a little between builds; always ship the build you debugged |
| Line table | 95 % of the code bytes map to a source line, including inlined SDK and `core` code |
| Can every line take a breakpoint? | No. Of 10 lines tried, 5 had no address of their own. Breakpoints must move to the next line that has one |
| Struct on the soft stack | Correct: `p` read as x = 183, y = 100, lives = 2, which is the calculated result |
| Argument in a zero-page register | Correct (`points` = 2, then 3 on the next call) at the addresses its range covers |
| Loop counter and running total | No location inside the loop. Not visible |
| Reference parameter `player` | Optimised out |
| `static` | Has a fixed address and a type |
| Inlined functions | Recorded, so the call stack can show them |
| Call stack | **No frame information** (`.debug_frame` is missing). Callers must be worked out from the 6502 stack |
| SDK `.s` files | No line info today. With `-g` the assembler produces a correct table. Routines the linker drops leave ranges at address 0, which the reader must skip |

**A trap for the debugger:** llvm-mos renumbered its DWARF registers on 2026-09-26 (PR #608). rustc's LLVM 20 still uses the
old numbers (A 0, X 2, Y 4, `rcN` 0x10+2N, `rsN` 0x210+N), while C code from the current clang uses the new ones. Both can be in the
same file. With the wrapper from §9 they really are: 15 Rust units in DWARF 4 and 6 assembly units in DWARF 5.
The reader must choose per compilation unit, by producer.

**VICE's side** (*measured* in 3.10):

| Feature | Result |
|---|---|
| Raster-line breakpoint | Works: a checkpoint on all addresses with the condition `(RL == $64) && (CY < $08)` |
| Condition syntax | Parentheses are required. Without them the second half is silently misread |
| Stops per line | It stops at *every* instruction on that line, so the debugger must filter to one per frame |
| Emulation speed with such a checkpoint | Not measured |
| CPU history | Works. The command is **new in VICE 3.10**; your 3.8 does not have it |
| Frame capture, 64 KB read | Work, each under 1 ms |

| Picture (`DISPLAY_GET`) | Works, but the answer is **4 bytes shorter** than its length field says. The IDE fills the last 4 dots |

**Measured again in M8**, with `crates/cc-debug/testdata` and `llvm-dwarfdump` from the SDK's llvm-mos (the system's LLVM 18 can't
read its files):

| Question | Answer |
|---|---|
| Parameters at a function's start | Often none: `pair` and `best` of `weigh` have locations only from 6 bytes after the start, past the prologue, while `prologue_end` is set at the start itself. A breakpoint at the function's first line sees them as "not available here" |
| A slice parameter that is only iterated | No `DW_AT_location` at all (`moves`): always "optimised out" |
| Constant arguments | Folded into the function: the test needs `black_box` to keep a call with values |
| Slices, enums with data, tuples | Their types are complete: `&[Move]` has `data_ptr` and `length`, the enum its variants and discriminant |
| Units with lines | Every unit that has code. SDK units whose code the linker dropped have neither code nor lines, and are no gap |
| Frame information | Still none (`.debug_frame` and `.eh_frame` missing) |

The IDE writes such gaps into Output when debugging begins, and **Debug > Windows > Modules** lists them as requests to the
compiler's makers. They are closed on the compiler's side, not ours, and not in the SDK.

`cargo c64 debug` offers address breakpoints, watches and symbol names today, and no source lines.

**rust-analyzer** (*measured*): the version that ships with rust-mos gives hover texts, go to definition and completion on SDK
code. It must be told to use `--release`; otherwise it fails while building `core`, because the template has no `dev` profile.

## 9. Gaps, and how the IDE closes them without changing the SDK

Nothing in the SDK will be changed (spec, rule 9). So every gap is closed on our side: in the build around the SDK, or in our own
C64 crates on top of its public API (`c64/` in this repository, see [ARCHITECTURE.md](ARCHITECTURE.md) §3).

| ID | Gap | What the IDE does | Needed for |
|---|---|---|---|
| G-01 | Compiler is old and Linux-only | Uses the SDK's pinned compiler. A newer one is an option only if the *unchanged* SDK passes its tests with it. Since M18 the SDK pins rust-mos-sync 1.100 for Linux and Windows, which passed them | M0.5, M18 |
| G-02 | `cargo-c64` prints text, not data | Uses the `cargo-c64` library as it is; runs `cargo` with JSON messages for diagnostics; reads sizes from the ELF file | M1 |
| G-03 | The SDK has no releases | `project.toml` names a folder or a git commit. CI tests against the pinned and the newest commit | M1 |
| G-04 | Template has no `dev` profile | Our own project templates contain it | M1 |
| G-05 | SDK assembly has no line info | A small wrapper named `mos-c64-clang`, first in `PATH`, adds `-g` for `.s` files. *Measured:* the program stays byte-identical | M2 |
| G-06 | Assets can't be linked at fixed addresses | The planner shows and checks. Assets are copied at run time, as the SDK does it | M3 |
| G-07 | Sprites have no colours, overlays or multiplexer | Colours, overlays and animation: in the generated `src/assets.rs` (M3). Multiplexer: closed by the SDK itself (`c64::fx::Multiplexer`); the generated `LoadedArt::shapes` hands it a sprite set | M3, M10 |
| G-08 | Tiles are 2×2 with one colour; no flags or entities | The generator cuts bigger tiles into the SDK's 2×2 tiles (up to 256 different ones) and writes flags and objects beside them, so the SDK's scrolling stays. Sprite pointers are copied to the second screen at each step | M4 |
| G-09 | No PETSCII, FLI or AFLI pictures | PETSCII: closed in M5, in the generated code (`Petscii`, 20 lines). FLI and AFLI: closed by the SDK itself (`c64::fx::Fli`, its commit 2a53b72); M9 writes its files and checks the stack's place | M5, M9 |
| G-10 | No tracker player | Closed in M6: our player (`c64/cc64-player`, MIT or Apache-2.0) with the song at $A000, played by the SDK's `SidTune::from_prg`. Sound effects through a request byte at $A009, because `SidTune` has no call for them | M6 |
| G-11 | Assets can't be reloaded while running | The debugger patches every copy in memory | M3 |
| G-12 | rust-mos has no rustdoc | The SDK's reference is built as the SDK's own `xtask` builds it (its ADR 0042): with the PC's rustdoc, for the PC, with the toolchain the SDK pins and `--locked`, into `%LOCALAPPDATA%\clockcycle\reference`. Needs rustup (in WSL until M18) | M10, M18 |
| G-13 | DYCP, DYSP, sine scrollers, tech-tech, plasma, rotozoomer, vector lines, a demo framework | Wait for the SDK (decided 2026-12-15). VSP and AGSP are in the SDK now, with its warning that VSP can corrupt memory on some C64s: no example yet | M10 |
| G-14 | `--small` doesn't link on Windows: rustc gives the linker its arguments as `@file`, and `shrink::between` looks for `-o` among them | The tool host links small programs itself (`toolhost/src/small.rs`): the same steps with the SDK's `shrink`, and the arguments in a file again, because the linker is a `.bat` and `cmd` takes 8191 characters | M18 |
| G-15 | `fx::SineScroller` with too many different letters stops with "attempt to subtract with overflow" (`sine_scroll.rs`, `add_letter`) instead of its own message: the letters' code under the KERNAL counts past `$FFFF`, so `letter.at - self.end` overflows before the check `len <= self.free()`. About 34 different letters fit in 8 KB | Reported 2026-12-19; fixed in the SDK's `1fb3b8f` (`wrapping_sub`, `letter.at >= self.end` in the check, and its own message "the work area is too small for the letters"), in its v0.2.0. The sine scroller's README says how many letters fit, and both messages | – |
| G-16 | `--small` shrank less with debug information: `shrink` ended a block at each `.loc` and `.Ltmp` line, and the shop missed by 217 bytes with `debug = 2` | Reported 2026-12-20; until then the shop was built with `debug = false`. Fixed in the SDK's `f600fc9`, after its v0.2.0. The tool host shrinks with its own copy of `cargo-c64`: the IDE has the fix when its tool host is built from that commit or later, whatever SDK a project uses. The shop has its debug information again | – |

If the SDK gains one of these later, our crate becomes a thin layer over it, or goes away.

## 10. Reproducing this

The prototype and test programs are in WSL (Ubuntu-24.04), `~/ccide-spike` (about 700 MB): `sdk` is the SDK copy,
`dbg` the test program, `srcdbg` the debugger prototype. Delete the folder when you no longer need it.

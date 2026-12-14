# ClockCycleIDE

A desktop IDE for Commodore 64 development on top of our Rust C64 SDK. The full task is in `docs/spec.md`; its ground rules (§0) apply to all work.

## Hard rules

- **Nothing in the SDK (`F:\src\c64power`) will be changed.** It is under active development. Read it, build against it or
  copy it, but never write there, not even build output. Close gaps on our side (`docs/SDK-INVENTORY.md` §9).
- Stop for approval after every milestone.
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
| `crates/cc-project` | `project.toml`, files, recovery of unsaved work |
| `crates/cc-build` | runs the tool host through WSL, translates paths |
| `crates/cc-vice` | finds, starts and controls VICE (binary monitor) |
| `toolhost/` | `cc-toolhost`: the Linux side, around the SDK's `cargo-c64`. Its own workspace |
| `app/src-tauri` | the window's backend: commands, settings, rust-analyzer's process |
| `app/src` | the window: Svelte 5, Monaco. `lib/ide.svelte.ts` holds what is open, `lib/language.svelte.ts` speaks with rust-analyzer |
| `app/e2e/run.mjs` | drives the real window, compiler and VICE |

## Commands

| Command | What |
|---|---|
| `scripts/build-toolhost.ps1` | builds the Linux side in WSL. First of all, and after changes in `toolhost/`, `crates/cc-proto` or `cargo-c64` |
| `cd app; npx tauri dev` | the IDE, with changes shown at once |
| `cd app; npx tauri build` | the installer, in `target/release/bundle/nsis` |
| `scripts/check.ps1` | all checks that CI does on Windows |
| `scripts/check.ps1 -All` | also with the compiler and VICE (`CC_VICE`: the folder of VICE 3.10). Before every commit that touches building or running |

Tests start VICE minimised and silent, and the IDE outside of the screen: somebody works on this PC. They must end what they
started, and nothing else.

## Things that cost time to find out

- VICE 3.10 for Windows prints nothing, not even its version, unless `MSYSTEM` is set. Git Bash sets it, so a test started there
  can pass while the IDE fails for the user. `run.mjs` starts the IDE with Windows' own variables for this reason.
- Every command to VICE's monitor, also a question, stops the C64 until `EXIT`.
- rust-analyzer needs `--release`, as the compiler does. It can't see changes on a Windows drive: the IDE tells it.
- Monaco 0.58 has its own old copy of DOMPurify inside. `vite.config.ts` puts the fixed version in its place; look at it
  when Monaco is updated.
- The tool host and the compiler need glibc 2.39 (Ubuntu 24.04).

## Building C64 programs

The compiler runs in WSL (Ubuntu-24.04), from `~/.cache/viceboot/mos`. Keep `CARGO_TARGET_DIR` inside WSL. Always build with `--release`:
the program doesn't compile at `opt-level = 0`.

## Status

- M0 discovery and architecture: done, approved 2026-12-14
- M0.5 toolchain test: done 2026-12-14. Stay on the SDK's Rust 1.87 (`docs/TOOLCHAIN-TEST.md`)
- M1 skeleton IDE: built 2026-12-14, waiting for approval
- M2 debugger v1: not started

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

## Building C64 programs

The compiler runs in WSL (Ubuntu-24.04), from `~/.cache/viceboot/mos`. Keep `CARGO_TARGET_DIR` inside WSL. Always build with `--release`:
the program doesn't compile at `opt-level = 0`.

## Status

- M0 discovery and architecture: done, approved 2026-12-14
- M0.5 toolchain test: done 2026-12-14. Stay on the SDK's Rust 1.87 (`docs/TOOLCHAIN-TEST.md`)
- M1 skeleton IDE: not started, waiting for approval

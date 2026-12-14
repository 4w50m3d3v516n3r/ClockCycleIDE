# Toolchain test (M0.5)

2026-12-14. Question: can the IDE use a newer Rust compiler than the SDK's 1.87, with the SDK **unchanged**?

## Recommendation

**Stay on the SDK's compiler (1.87) for now, and test again with every new release of `rust-mos-sync`.**
Rust 1.100 builds the whole SDK and has big advantages, but some programs then compute wrong results. We switch when the SDK's tests pass completely.

## Results

The SDK's 105 test programs, 125 runs in VICE 3.10, judged by the SDK's own code. All from the same copy of the SDK.

| | Rust 1.87 (SDK) | Rust 1.100 (`rust-mos-sync`) | Rust 1.98 (Kassane, unofficial) |
|---|---|---|---|
| Programs built | 105 | 105 | 101 (compiler crashes on `Ord` comparisons) |
| **Runs passed** | **125 of 125** | **117 of 125** | **112 of 125** |
| Size of all programs | 3,035,995 bytes | 2,647,282 bytes (**13 % smaller**) | – |
| Own code unoptimised | doesn't compile | **works** | doesn't compile |
| Inline `asm!` | no | no | **yes**, with operands |
| Ships `core` as source | yes | no | yes |
| Debug info | DWARF 4, old register numbers | the same | the same |

Speed of ten test programs with 1.100 against 1.87, in clock cycles: from 10 % fewer to 25 % more, mostly within 6 %.

## What fails with 1.100

| Program | What happens |
|---|---|
| `c64_screen` | `Z` becomes the wrong character. Kassane's compiler makes the same mistake. Correct at `opt-level = 1` |
| `kernal_float` | a number converted to `f32` comes out wrong, at every level tried |
| `kernal_float_text` | prints unrelated memory instead of a number |
| `machine_sound` (3 machines) | the log is garbage |
| `sound_sidtune_ram` | 117 player calls in a period where at least 118 are expected. May only be timing |
| `sys_mem` | correct, but 25 % slower and therefore over its time limit |

**The cause is not known.** It could be the compiler or SDK code that relies on the old one. Which programs fail changes with the optimisation level, which
points to the compiler. llvm-mos has an open report of variables being overwritten in loops
([#636](https://github.com/llvm-mos/llvm-mos/issues/636), 2026-12-06) that would look like this, but I have not shown that it is the same bug.

## Why it is worth testing again

With 1.100 and only the user's own code unoptimised, **every local variable was visible and correct on every line**, including the loop
counter and running total that 1.87 optimises away. Nearly every line can take a breakpoint. The test program grows from 10,593 to 23,194 bytes.
That would be a real debug build, and the biggest possible improvement to the debugger.

It is no option to debug with 1.100 and release with 1.87 yet: the SDK's crates would still contain the wrong code.

## The Windows compiler

Not run. Windows Sandbox is not enabled on this PC, and I did not want to run an unofficial program without isolation. I tested the Linux
version of the same release instead. Its results are the worst of the three, so there is no reason to go further. **WSL2 stays necessary.**
A Windows build of `rust-mos-sync` would be the way to change that later.

## How it was done

- Downloads checked against the published SHA-256. Both compilers ran in a sandbox in WSL: no network, no Windows drives, no home folder,
  SDK copy read-only.
- `rust-mos-sync` ships `core` only precompiled, but the SDK compiles it itself with stack settings that its interrupts need. I added Rust's official 1.100.1
  source with that project's two one-line patches. So this is not exactly the published package.
- Debug test: the prototype from Phase 0, live in VICE.
- Scripts and logs are in WSL, `~/ccide-spike` (`scripts`, `runs`, `wk`).

Two things learned for the IDE: functions the linker drops leave debug ranges at address 0, which must be skipped. And asking VICE's monitor for
anything pauses the C64 until it is told to continue.

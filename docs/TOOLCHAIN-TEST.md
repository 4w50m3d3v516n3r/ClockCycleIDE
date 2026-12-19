# Toolchain test (M0.5)

2026-12-14. Question: can the IDE use a newer Rust compiler than the SDK's 1.87, with the SDK **unchanged**?

## Recommendation

**Stay on the SDK's compiler (1.87) for now, and test again with every new release of `rust-mos-sync`.**
Rust 1.100 builds the whole SDK and has big advantages, but some programs then compute wrong results. We switch when the SDK's tests pass completely.

**2026-12-17:** they do. `rust-mos-sync`'s `v1.100.1-mos.3` for Windows passes 204 of 204 runs, as 1.87 does
([below](#the-windows-compiler-v11001-mos3-2026-12-17)). The user asked for building without WSL the same day: M18. The SDK
switched, too (its ADR 0076, `v1.100.1-mos.2`), and the IDE takes the release the SDK pins: since 2026-12-19 `v1.100.1-mos.5`
([below](#the-windows-compiler-v11001-mos3-2026-12-17)).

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

## The Windows compiler, `v1.100.1-mos.3` (2026-12-17)

The published release (`00c2acb75`, SHA-256 checked), unpacked into a folder of its own and called directly, not installed, against the
SDK's 1.87 in WSL. Both built the same copy of the SDK (`03acaf6`, 140 test programs); the SDK's judge from that copy ran every program in
VICE 3.10.

| | Rust 1.87 (SDK, WSL) | Rust 1.100.1-mos.3 (Windows) |
|---|---|---|
| Programs built | 140 | 140, natively on Windows, in 59 s with 4 processors, without a warning |
| **Runs passed** | **204 of 204** | **204 of 204** |
| Size of all programs | 4,053,056 bytes | 3,564,946 bytes (12.0 % smaller) |

The seven failures of `mos.1` (below) are gone: three in the compiler's patches (floating-point comparisons, `fmt` on an odd stack
address, `static-stack`), two in the SDK's own tests. The release brings `rust-src`, so `__CARGO_TESTS_ONLY_SRC_ROOT` is no longer needed;
`RUSTC_BOOTSTRAP=1`, the `.bat` linker and the llvm-mos SDK's `bin` on `PATH` still are. The SDK's `find_elf` now finds the `.elf` in cargo
1.100's `build/<package>/<hash>/out/`.

**The compiler is no longer the reason for WSL.** On the SDK's commit `03acaf6`, `cargo-c64` still was: `toolchain::ensure` refused every
system but Linux and installed 1.87. Its next step (ADR 0076, in its working tree on 2026-12-17) installs `v1.100.1-mos.2` for Linux and
Windows; M18's tool host runs on Windows with it.

What changed for the IDE's own tests with it (M18): 14 of the gallery's 27 pictures show another moment of the same animation, because
the code runs at another speed; they were written anew after a look at each pair. `cc-debug`'s test looks 512 instructions back for the call
of `weigh`, no longer 64. A small program (`--small`) didn't link on Windows (`SDK-INVENTORY.md` G-14), and 1.100 wants
`panic = "immediate-abort"` where 1.87 had the feature `panic_immediate_abort`.

**`v1.100.1-mos.5` (2026-12-19).** The SDK pins it since its commit `d696e5c`. Its code is smaller, so programs lie
at other addresses and reach a moment a frame or a few earlier or later: 5 of the gallery's pictures (two-sids, game, demo-part, dysp,
plasma) show the same effect at another moment and were written anew after a look at each pair. Everything else in `check.ps1 -All`
passes unchanged: building, the debugger, the debug adapter, every lesson, the MCP server, the cycle counts and the end-to-end test.

## The Windows compiler, `mos.1` (2026-12-16)

`rust-mos-sync`'s Windows port, 1.100.1 (`ee56595c6`, LLVM 23.1.5), from the user's own build of it, against the SDK's 1.87 in WSL. Both built the
same copy of the SDK (`c1689ba`, 140 test programs now); the SDK's own judge (copied from `xtask`, unchanged) ran every program in VICE 3.10.

| | Rust 1.87 (SDK, WSL) | Rust 1.100.1 (Windows) |
|---|---|---|
| Programs built | 140 | 140, natively on Windows, in 46 s with 4 processors |
| **Runs passed** | **204 of 204** | **197 of 204** |
| Size of all programs | 4,052,774 bytes | 3,551,944 bytes (12.4 % smaller) |

The seven that fail are the programs that failed with the Linux build of 1.100 (above): `kernal_float`, `kernal_float_text`, `machine_sound`
on all three machines, `sound_sidtune_ram` (117 calls instead of 118), `sys_mem` (no end within 20 million cycles). `c64_screen` passes now. So the
port itself adds no mistakes; the compiler's are still there. **WSL stays** until a release passes all runs.

What the IDE would need on Windows, found on the way:

- The toolchain ships `core` only precompiled; the SDK compiles it itself (`build-std`). The test took the library from the source it was
  built from, through cargo's `__CARGO_TESTS_ONLY_SRC_ROOT`. A release for the IDE would need `rust-src`.
- It is a stable compiler: the SDK's `-Z` options need `RUSTC_BOOTSTRAP=1`.
- The linker is `mos-c64-clang.bat` (`CARGO_TARGET_MOS_UNKNOWN_NONE_LINKER`); the SDK's build scripts already call the `.bat` on Windows
  and need the llvm-mos SDK's `bin` on `PATH`.
- Cargo 1.100 has no `deps` folder: the linked program and its `.elf` are in `build/<package>/<hash>/out/`. `cargo-c64`'s `find_elf` and
  our IDE look in `deps`.
- Rust no longer knows the target feature `static-stack` and warns that it will become an error; it still reaches LLVM, which knows it.

After the test, as the port reports it (not yet tested here): three patches for its next release (`v1.100.1-mos.2`) fix floating-point
comparisons (`compiler_builtins` gave 16-bit results where LLVM-MOS reads 32), `fmt` on an unaligned stack (an odd address looked like a
plain string: `machine_sound`, `kernal_float_text`) and the `static-stack` warning, and its archive contains `rust-src`. The other two failures
are the SDK's tests, which its working tree already changes: `sound_sidtune_ram` starts counting at a frame's beginning, and `sys_mem` gets 40
million cycles (it needs 21.65 million with 1.100, 18.3 million with 1.87). The SDK's `d7672eb` builds on Windows and finds the `.elf` in
cargo 1.100's layout. `mos.3` (above) passes all runs.

Earlier, before the port: Windows Sandbox is not enabled on this PC, and I did not want to run an unofficial program without isolation. I tested the Linux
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

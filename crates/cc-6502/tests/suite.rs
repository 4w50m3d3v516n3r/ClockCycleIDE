//! Klaus Dormann's functional test of the 6502 (GPL-3.0, github.com/Klaus2m5/6502_65C02_functional_tests). It isn't in
//! the repository: `CC_6502_SUITE` names `bin_files/6502_functional_test.bin`. It runs at $0400 and ends in a loop at
//! $3469 when everything was right; any other loop is the place of a mistake.

use cc_6502::cpu::Cpu;

#[test]
#[ignore = "needs the test suite, see CC_6502_SUITE"]
fn klaus_dormann_functional_test() {
    let file = std::env::var("CC_6502_SUITE").expect("CC_6502_SUITE: the file 6502_functional_test.bin");
    let bytes = std::fs::read(file).unwrap();
    let mut memory: Box<[u8; 65536]> = bytes.into_boxed_slice().try_into().expect("64 KB");
    let mut cpu = Cpu { pc: 0x0400, ..Cpu::default() };
    loop {
        let at = cpu.pc;
        cpu.step(memory.as_mut());
        if cpu.pc == at {
            assert_eq!(at, 0x3469, "it stops at ${at:04X}, test ${:02X}, after {} cycles", memory[0x200], cpu.cycles);
            break;
        }
        assert!(cpu.cycles < 200_000_000, "it doesn't end");
    }
}

/// Tom Harte's SingleStepTests (MIT, github.com/SingleStepTests/65x02, folder `6502/v1`): for each instruction the
/// processor before and after it, and its cycles. `CC_6502_STEPS` names a folder with the files `00.json` to `ff.json`.
/// Each test is one line, so the beginning of a file is enough.
#[test]
#[ignore = "needs the tests, see CC_6502_STEPS"]
fn single_steps() {
    let folder = std::path::PathBuf::from(std::env::var("CC_6502_STEPS").expect("CC_6502_STEPS: the folder with 00.json to ff.json"));
    // Those that depend on the chip, and those that stop it.
    let unstable = [0x8B, 0xAB, 0x93, 0x9F, 0x9E, 0x9C, 0x9B];
    let (mut tested, mut wrong) = (0, Vec::new());
    for op in 0..=255u8 {
        let n = cc_6502::Instruction::at(0, |_| op).name();
        if n == "jam" || unstable.contains(&op) {
            continue;
        }
        let text = std::fs::read_to_string(folder.join(format!("{op:02x}.json"))).unwrap();
        for line in text.lines().filter(|l| l.starts_with("{ \"name\"")) {
            let Ok(t) = serde_json::from_str::<serde_json::Value>(line.trim_end_matches(',')) else { continue };
            let state = |s: &serde_json::Value| {
                let r = |k: &str| s[k].as_u64().unwrap();
                let cpu = Cpu { pc: r("pc") as u16, s: r("s") as u8, a: r("a") as u8, x: r("x") as u8, y: r("y") as u8, p: r("p") as u8, ..Cpu::default() };
                let ram: Vec<(u16, u8)> = s["ram"].as_array().unwrap().iter().map(|e| (e[0].as_u64().unwrap() as u16, e[1].as_u64().unwrap() as u8)).collect();
                (cpu, ram)
            };
            let (mut cpu, ram) = state(&t["initial"]);
            let (want, want_ram) = state(&t["final"]);
            let mut memory = Box::new([0u8; 65536]);
            for (a, v) in ram {
                memory[a as usize] = v;
            }
            let cycles = cpu.step(memory.as_mut());
            tested += 1;
            let got = (cpu.pc, cpu.s, cpu.a, cpu.x, cpu.y, cpu.p | 0x30, cycles as usize);
            let expected = (want.pc, want.s, want.a, want.x, want.y, want.p | 0x30, t["cycles"].as_array().unwrap().len());
            let ram_ok = want_ram.iter().all(|(a, v)| memory[*a as usize] == *v);
            if got != expected || !ram_ok {
                wrong.push(format!("{} {}: {got:02X?} instead of {expected:02X?}{}", t["name"], n, if ram_ok { "" } else { ", memory" }));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {tested} wrong:\n{}", wrong.len(), wrong.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
    assert!(tested > 5000, "{tested}");
}

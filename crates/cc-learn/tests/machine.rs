//! The checker's C64: the same memory at the same frame, every time.
//! `CC_VICE`: VICE 3.10's folder, if it isn't in the PATH.

use cc_learn::machine::{Machine, vice_program};

/// `10 SYS2061`, then a loop that counts frames at $C000: line 128 comes once in each. Without
/// interrupts: the KERNAL's could cover that line.
const COUNTER: [u8; 35] = [
    0x01, 0x08, // load address
    0x0B, 0x08, 0x0A, 0x00, 0x9E, b'2', b'0', b'6', b'1', 0x00, 0x00, 0x00, // the BASIC line
    0x78, // sei
    0xAD, 0x12, 0xD0, 0xC9, 0x80, 0xD0, 0xF9, // wait for line 128
    0xEE, 0x00, 0xC0, // inc $c000
    0xAD, 0x12, 0xD0, 0xC9, 0x80, 0xF0, 0xF9, // wait until it is over
    0x4C, 0x0E, 0x08, // jmp $080E
];

#[test]
fn where_programs_start() {
    assert_eq!(cc_learn::machine::entry(&COUNTER), Some(2061));
    assert_eq!(cc_learn::machine::entry(&[0, 0xC0, 0xEA]), None);
}

#[test]
#[ignore = "needs VICE 3.10"]
fn frames_are_the_same_each_time() {
    let vice = vice_program(std::env::var_os("CC_VICE").map(std::path::PathBuf::from).as_deref()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let prg = dir.path().join("counter.prg");
    std::fs::write(&prg, COUNTER).unwrap();
    let mut seen = Vec::new();
    for _ in 0..2 {
        let started = std::time::Instant::now();
        let mut m = Machine::start(&vice, &prg, None, "", dir.path()).unwrap();
        let start = m.clock().unwrap();
        for f in [1, 2, 3, 100, 101] {
            m.run_to(f).unwrap();
            let c = m.clock().unwrap();
            // A PAL frame has 19656 cycles; each stop is at the first instruction in line 0.
            assert_eq!((c - start).div_ceil(19656), u64::from(f), "frame {f}: clock {c}, the program began at {start}");
            assert!(c % 19656 < 70, "frame {f}: clock {c}");
        }
        m.run_to(200).unwrap();
        let a = m.ram(0xC000, 0xC000).unwrap()[0];
        m.run_to(250).unwrap();
        let b = m.ram(0xC000, 0xC000).unwrap()[0];
        let border = m.io(0xD020, 0xD020).unwrap()[0] & 15;
        m.stop();
        eprintln!("{a} {b} border {border} in {:?}", started.elapsed());
        assert_eq!(b.wrapping_sub(a), 50);
        assert_eq!(border, 14);
        seen.push(a);
    }
    assert_eq!(seen[0], seen[1]);
}

/// `10 SYS2061`, then a held note on voice 3, and a loop that copies its envelope to $C000.
const NOTE: [u8; 50] = [
    0x01, 0x08, // load address
    0x0B, 0x08, 0x0A, 0x00, 0x9E, b'2', b'0', b'6', b'1', 0x00, 0x00, 0x00, // the BASIC line
    0xA9, 0x0F, 0x8D, 0x18, 0xD4, // volume 15
    0xA9, 0x09, 0x8D, 0x13, 0xD4, // attack 0, decay 9
    0xA9, 0xF0, 0x8D, 0x14, 0xD4, // sustain 15, release 0
    0xA9, 0x58, 0x8D, 0x0E, 0xD4, 0xA9, 0x1B, 0x8D, 0x0F, 0xD4, // frequency 7000
    0xA9, 0x21, 0x8D, 0x12, 0xD4, // sawtooth, gate
    0xAD, 0x1C, 0xD4, 0x8D, 0x00, 0xC0, // the envelope to $c000, for ever
];

#[test]
#[ignore = "needs VICE 3.10"]
fn the_sid_sounds() {
    let mut note = NOTE.to_vec();
    note.extend([0x4C, 0x2B, 0x08]); // jmp $082b, the copy
    let vice = vice_program(std::env::var_os("CC_VICE").map(std::path::PathBuf::from).as_deref()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let prg = dir.path().join("note.prg");
    std::fs::write(&prg, &note).unwrap();
    let mut m = Machine::start(&vice, &prg, None, "", dir.path()).unwrap();
    m.run_to(100).unwrap();
    let copied = m.ram(0xC000, 0xC000).unwrap()[0];
    let read = m.io(0xD41C, 0xD41C).unwrap()[0];
    m.stop();
    eprintln!("the program read {copied}, the monitor {read}");
    assert!(copied > 200, "the program read {copied}");
    assert!(read > 200, "the monitor read {read}");
}

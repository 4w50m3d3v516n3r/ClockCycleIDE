//! The chips' registers, in words: the VIC-II, the SID and both CIAs. And what the VIC shows: its
//! memory, the sprites and the characters, for the viewers.

use cc_lang::{s, t};
use serde::Serialize;

/// One chip and its registers.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Chip {
    pub name: &'static str,
    pub base: u16,
    /// Something the person should know about all of it.
    pub note: Option<&'static str>,
    pub rows: Vec<ChipRow>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChipRow {
    pub address: u16,
    pub value: u8,
    pub name: String,
    pub meaning: String,
}

pub const COLOURS: [cc_lang::Text; 16] = [
    s!("black"),
    s!("white"),
    s!("red"),
    s!("cyan"),
    s!("purple"),
    s!("green"),
    s!("blue"),
    s!("yellow"),
    s!("orange"),
    s!("brown"),
    s!("light red"),
    s!("dark grey"),
    s!("grey"),
    s!("light green"),
    s!("light blue"),
    s!("light grey"),
];

const VIC: u16 = 0xD000;
const SID: u16 = 0xD400;
pub(crate) const CIA1: u16 = 0xDC00;
pub(crate) const CIA2: u16 = 0xDD00;

/// The numbers of the bits that are set: "0, 3, 7", or "none".
fn bits(v: u8) -> String {
    let set: Vec<String> = (0..8).filter(|b| v & (1 << b) != 0).map(|b| b.to_string()).collect();
    if set.is_empty() { t!("none") } else { set.join(", ") }
}

fn on(v: bool) -> String {
    if v { t!("on") } else { t!("off") }
}

/// Words from a list whose bits are set in `v`, or "none".
fn named(v: u8, names: &[cc_lang::Text]) -> String {
    let set: Vec<&str> = names.iter().enumerate().filter(|(b, _)| v & (1 << b) != 0).map(|(_, n)| n.get()).collect();
    if set.is_empty() { t!("none") } else { set.join(", ") }
}

/// The chips as they are in `io`, the 64 KB that the processor sees with the chips switched in.
pub fn chips(io: &[u8], pal: bool) -> Vec<Chip> {
    let at = |a: u16, n: usize| &io[a as usize..a as usize + n];
    vec![vic(at(VIC, 47), io[CIA2 as usize]), sid(at(SID, 29), pal), cia(1, CIA1, at(CIA1, 16)), cia(2, CIA2, at(CIA2, 16))]
}

/// Where the VIC looks: its 16 KB from CIA 2's port A.
pub fn vic_bank(dd00: u8) -> u16 {
    (3 - (dd00 & 3) as u16) * 0x4000
}

/// What the VIC shows: text, bitmap, multicolour.
pub fn mode(d011: u8, d016: u8) -> &'static str {
    match (d011 & 0x40 != 0, d011 & 0x20 != 0, d016 & 0x10 != 0) {
        (false, false, false) => s!("text").get(),
        (false, false, true) => s!("multicolour text").get(),
        (false, true, false) => s!("hires bitmap").get(),
        (false, true, true) => s!("multicolour bitmap").get(),
        (true, false, false) => s!("text with extended background colours").get(),
        _ => s!("an invalid mode: the picture is black").get(),
    }
}

/// Where in the VIC's 16 KB the character ROM appears: banks 0 and 2, at $1000 to $1FFF.
pub fn is_rom(bank: u16, offset: u16) -> bool {
    (bank == 0 || bank == 0x8000) && (0x1000..0x2000).contains(&offset)
}

fn vic(r: &[u8], dd00: u8) -> Chip {
    let mut rows = Vec::new();
    let mut row = |offset: u16, name: String, meaning: String| rows.push(ChipRow { address: VIC + offset, value: r[offset as usize], name, meaning });
    let sprites = |v: u8| t!("sprites {}", bits(v));
    for n in 0..8u16 {
        let x = r[2 * n as usize] as u16 + ((r[0x10] as u16 >> n) & 1) * 256;
        row(2 * n, format!("Sprite {n} X"), t!("{x}, with bit {n} of $D010"));
        row(2 * n + 1, format!("Sprite {n} Y"), r[2 * n as usize + 1].to_string());
    }
    row(0x10, t!("Sprite X bit 8"), sprites(r[0x10]));
    let c1 = r[0x11];
    row(0x11, t!("Control 1"), t!("{}; screen {}, {} rows, scroll Y {}", mode(c1, r[0x16]), on(c1 & 0x10 != 0), if c1 & 8 != 0 { 25 } else { 24 }, c1 & 7));
    row(0x12, t!("Raster line"), t!("the picture is drawn at line {}", r[0x12] as u16 | ((c1 as u16 & 0x80) << 1)));
    row(0x13, t!("Light pen X"), String::new());
    row(0x14, t!("Light pen Y"), String::new());
    row(0x15, t!("Sprites on"), sprites(r[0x15]));
    let c2 = r[0x16];
    row(0x16, t!("Control 2"), t!("{} columns, scroll X {}, multicolour {}", if c2 & 8 != 0 { 40 } else { 38 }, c2 & 7, on(c2 & 0x10 != 0)));
    row(0x17, t!("Sprites twice as high"), sprites(r[0x17]));
    let bank = vic_bank(dd00);
    let m = r[0x18];
    let screen = bank + (m >> 4) as u16 * 0x400;
    let data = if c1 & 0x20 != 0 {
        t!("bitmap at ${:04X}", bank + (m & 8) as u16 * 0x400)
    } else {
        let chars = (m & 0x0E) as u16 * 0x400;
        if is_rom(bank, chars) { t!("characters at ${:04X} (the character ROM)", bank + chars) } else { t!("characters at ${:04X}", bank + chars) }
    };
    row(0x18, t!("Memory"), t!("screen at ${screen:04X}, {data}; the VIC sees ${bank:04X}-${:04X} ($DD00)", bank + 0x3FFF));
    let interrupts = |v: u8| named(v, &[s!("raster line"), s!("sprite with background"), s!("sprite with sprite"), s!("light pen")]);
    row(0x19, t!("Interrupts that came"), interrupts(r[0x19]));
    row(0x1A, t!("Interrupts allowed"), interrupts(r[0x1A]));
    row(0x1B, t!("Sprites behind the background"), sprites(r[0x1B]));
    row(0x1C, t!("Multicolour sprites"), sprites(r[0x1C]));
    row(0x1D, t!("Sprites twice as wide"), sprites(r[0x1D]));
    row(0x1E, t!("Sprites that met sprites"), sprites(r[0x1E]));
    row(0x1F, t!("Sprites that met the background"), sprites(r[0x1F]));
    let colour = |v: u8| COLOURS[(v & 15) as usize].get().to_string();
    row(0x20, t!("Border"), colour(r[0x20]));
    for n in 0..4u16 {
        row(0x21 + n, t!("Background {n}"), colour(r[0x21 + n as usize]));
    }
    row(0x25, t!("Sprite multicolour 1"), colour(r[0x25]));
    row(0x26, t!("Sprite multicolour 2"), colour(r[0x26]));
    for n in 0..8u16 {
        row(0x27 + n, t!("Sprite {n} colour"), colour(r[0x27 + n as usize]));
    }
    Chip { name: "VIC-II", base: VIC, note: None, rows }
}

const ATTACK: [u32; 16] = [2, 8, 16, 24, 38, 56, 68, 80, 100, 250, 500, 800, 1000, 3000, 5000, 8000];
const DECAY: [u32; 16] = [6, 24, 48, 72, 114, 168, 204, 240, 300, 750, 1500, 2400, 3000, 9000, 15000, 24000];

fn time(ms: u32) -> String {
    if ms >= 1000 { format!("{} s", ms as f64 / 1000.0) } else { format!("{ms} ms") }
}

/// The note nearest to a frequency, as the tracker writes it: "C#4", "A-4".
pub fn note(hz: f64) -> Option<String> {
    const NAMES: [&str; 12] = ["C-", "C#", "D-", "D#", "E-", "F-", "F#", "G-", "G#", "A-", "A#", "B-"];
    if hz < 8.0 {
        return None;
    }
    let n = (69.0 + 12.0 * (hz / 440.0).log2()).round() as i32;
    (0..128).contains(&n).then(|| format!("{}{}", NAMES[(n % 12) as usize], n / 12 - 1))
}

/// "a and b", "a, b and c".
fn and(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => one.to_string(),
        [first @ .., last] => t!("{} and {last}", first.join(", ")),
    }
}

fn sid(r: &[u8], pal: bool) -> Chip {
    let clock = if pal { 985_248.0 } else { 1_022_727.0 };
    let mut rows = Vec::new();
    let mut row = |offset: u16, name: String, meaning: String| rows.push(ChipRow { address: SID + offset, value: r[offset as usize], name, meaning });
    for v in 0..3u16 {
        let b = 7 * v;
        let at = |o: u16| r[(b + o) as usize];
        let voice = v + 1;
        let f = at(0) as u32 | (at(1) as u32) << 8;
        let hz = f as f64 * clock / 16_777_216.0;
        let note = note(hz).map(|n| format!(", {n}")).unwrap_or_default();
        row(b, t!("Voice {voice} frequency"), format!("{f} = {hz:.1} Hz{note}"));
        row(b + 1, t!("Voice {voice} frequency high"), t!("with ${:04X}", SID + b));
        let w = at(2) as u32 | (at(3) as u32 & 15) << 8;
        row(b + 2, t!("Voice {voice} pulse width"), format!("{w} = {:.0} %", w as f64 / 40.95));
        row(b + 3, t!("Voice {voice} pulse width high"), t!("with ${:04X}", SID + b + 2));
        let c = at(4);
        let waves: Vec<&str> = [(0x10, s!("triangle")), (0x20, s!("sawtooth")), (0x40, s!("pulse")), (0x80, s!("noise"))]
            .iter()
            .filter(|(m, _)| c & m != 0)
            .map(|(_, n)| n.get())
            .collect();
        let mut words = vec![if waves.is_empty() { t!("no wave") } else { and(&waves) }, t!("gate {}", on(c & 1 != 0))];
        for (m, n) in [(2, s!("sync")), (4, s!("ring")), (8, s!("test bit"))] {
            if c & m != 0 {
                words.push(n.get().into());
            }
        }
        row(b + 4, t!("Voice {voice} control"), words.join(", "));
        let (ad, sr) = (at(5), at(6));
        row(
            b + 5,
            t!("Voice {voice} attack, decay"),
            t!("attack {} ({}), decay {} ({})", ad >> 4, time(ATTACK[(ad >> 4) as usize]), ad & 15, time(DECAY[(ad & 15) as usize])),
        );
        row(b + 6, t!("Voice {voice} sustain, release"), t!("sustain {} of 15, release {} ({})", sr >> 4, sr & 15, time(DECAY[(sr & 15) as usize])));
    }
    let cutoff = (r[0x16] as u16) << 3 | (r[0x15] & 7) as u16;
    row(0x15, t!("Filter cutoff low"), t!("with $D416"));
    row(0x16, t!("Filter cutoff"), t!("{cutoff} of 2047"));
    let f = r[0x17];
    let voices: Vec<String> = (0..3).filter(|v| f & (1 << v) != 0).map(|v| (v + 1).to_string()).chain((f & 8 != 0).then(|| t!("the outside input"))).collect();
    row(
        0x17,
        t!("Resonance, filtered voices"),
        t!("resonance {} of 15, filters {}", f >> 4, if voices.is_empty() { t!("nothing") } else { voices.join(", ") }),
    );
    let m = r[0x18];
    let kinds: Vec<&str> =
        [(0x10, s!("low pass")), (0x20, s!("band pass")), (0x40, s!("high pass"))].iter().filter(|(b, _)| m & b != 0).map(|(_, n)| n.get()).collect();
    let filter = if kinds.is_empty() { t!("no filter") } else { and(&kinds) };
    row(
        0x18,
        t!("Volume, filter type"),
        if m & 0x80 != 0 { t!("volume {} of 15, {filter}, voice 3 off", m & 15) } else { t!("volume {} of 15, {filter}", m & 15) },
    );
    for (o, n) in [
        (0x19, cc_lang::Text::new("Paddle X", "Paddle X")),
        (0x1A, cc_lang::Text::new("Paddle Y", "Paddle Y")),
        (0x1B, s!("Voice 3 oscillator")),
        (0x1C, s!("Voice 3 envelope")),
    ] {
        row(o, n.get().into(), t!("what was written last, not what the chip has now"));
    }
    Chip { name: "SID", base: SID, note: Some(s!("The SID's registers can't be read on a C64. These are the values written last.").get()), rows }
}

fn bcd(v: u8) -> u8 {
    (v >> 4) * 10 + (v & 15)
}

fn cia(n: u8, base: u16, r: &[u8]) -> Chip {
    let mut rows = Vec::new();
    let mut row = |offset: u16, name: String, meaning: String| rows.push(ChipRow { address: base + offset, value: r[offset as usize], name, meaning });
    let pressed = |v: u8| {
        let p: Vec<&str> =
            [s!("up"), s!("down"), s!("left"), s!("right"), s!("fire")].iter().enumerate().filter(|(i, _)| v & (1 << i) == 0).map(|(_, n)| n.get()).collect();
        if p.is_empty() { t!("nothing") } else { p.join(", ") }
    };
    if n == 1 {
        row(0, "Port A".into(), t!("keyboard columns; joystick 2: {}", pressed(r[0])));
        row(1, "Port B".into(), t!("keyboard rows; joystick 1: {}", pressed(r[1])));
    } else {
        row(0, "Port A".into(), t!("the VIC sees ${:04X}-${:04X}; serial bus", vic_bank(r[0]), vic_bank(r[0]) + 0x3FFF));
        row(1, "Port B".into(), t!("user port"));
    }
    row(2, t!("Direction A"), t!("outputs: bits {}", bits(r[2])));
    row(3, t!("Direction B"), t!("outputs: bits {}", bits(r[3])));
    row(4, "Timer A".into(), t!("{} cycles left", r[4] as u16 | (r[5] as u16) << 8));
    row(5, "Timer A high".into(), t!("with ${:04X}", base + 4));
    row(6, "Timer B".into(), t!("{} cycles left", r[6] as u16 | (r[7] as u16) << 8));
    row(7, "Timer B high".into(), t!("with ${:04X}", base + 6));
    let hour = r[0xB];
    row(
        8,
        t!("Clock tenths"),
        t!("time of day {}:{:02}:{:02}.{} {}", bcd(hour & 0x1F), bcd(r[0xA]), bcd(r[9]), r[8] & 15, if hour & 0x80 != 0 { "pm" } else { "am" }),
    );
    row(9, t!("Clock seconds"), String::new());
    row(0xA, t!("Clock minutes"), String::new());
    row(0xB, t!("Clock hours"), String::new());
    row(0xC, t!("Serial data"), String::new());
    row(0xD, t!("Interrupts that came"), named(r[0xD], &[s!("timer A"), s!("timer B"), s!("clock alarm"), s!("serial"), s!("FLAG line")]));
    let (a, b) = (r[0xE], r[0xF]);
    let runs = |v: u8| if v & 1 != 0 { t!("runs") } else { t!("stops") };
    let once = |v: u8| if v & 8 != 0 { t!("once") } else { t!("again and again") };
    let a_counts = if a & 0x20 != 0 { t!("the CNT line") } else { t!("cycles") };
    let hz = if a & 0x80 != 0 { 50 } else { 60 };
    row(0xE, t!("Control A"), t!("timer A {}, {}, counts {a_counts}; clock at {hz} Hz", runs(a), once(a)));
    let counts = [s!("cycles"), s!("the CNT line"), s!("timer A's ends"), s!("timer A's ends while CNT is high")][((b >> 5) & 3) as usize];
    row(0xF, t!("Control B"), t!("timer B {}, {}, counts {counts}", runs(b), once(b)));
    Chip { name: if n == 1 { "CIA 1" } else { "CIA 2" }, base, note: None, rows }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn io() -> Vec<u8> {
        let mut m = vec![0u8; 0x1_0000];
        // What the KERNAL leaves: text at $0400, the character ROM, a light blue border.
        m[0xD011] = 0x1B;
        m[0xD016] = 0xC8;
        m[0xD018] = 0x15;
        m[0xD020] = 0xFE;
        m[0xD000] = 44;
        m[0xD010] = 1;
        m[0xDD00] = 0x97;
        // Voice 1 at A-4, a pulse with the gate on.
        let f = (440.0 * 16_777_216.0f64 / 985_248.0).round() as u16;
        m[0xD400..0xD402].copy_from_slice(&f.to_le_bytes());
        m[0xD402..0xD404].copy_from_slice(&0x800u16.to_le_bytes());
        m[0xD404] = 0x41;
        m[0xD405] = 0x09;
        m[0xD418] = 0x1F;
        m[0xDC00] = !0x11;
        m[0xDC0E] = 0x81;
        m
    }

    fn meaning(c: &[Chip], address: u16) -> &str {
        &c.iter().flat_map(|c| &c.rows).find(|r| r.address == address).unwrap().meaning
    }

    #[test]
    fn registers_in_words() {
        let c = chips(&io(), true);
        assert_eq!(c.iter().map(|c| c.name).collect::<Vec<_>>(), ["VIC-II", "SID", "CIA 1", "CIA 2"]);
        assert_eq!(c[0].rows.len(), 47);
        assert_eq!(meaning(&c, 0xD000), "300, with bit 0 of $D010");
        assert_eq!(meaning(&c, 0xD011), "text; screen on, 25 rows, scroll Y 3");
        assert!(meaning(&c, 0xD018).starts_with("screen at $0400, characters at $1000 (the character ROM); the VIC sees $0000-$3FFF"));
        assert_eq!(meaning(&c, 0xD020), "light blue");
        assert!(meaning(&c, 0xD400).ends_with("Hz, A-4"), "{}", meaning(&c, 0xD400));
        assert_eq!(meaning(&c, 0xD402), "2048 = 50 %");
        assert_eq!(meaning(&c, 0xD404), "pulse, gate on");
        assert_eq!(meaning(&c, 0xD405), "attack 0 (2 ms), decay 9 (750 ms)");
        assert_eq!(meaning(&c, 0xD418), "volume 15 of 15, low pass");
        assert_eq!(meaning(&c, 0xDC00), "keyboard columns; joystick 2: up, fire");
        assert!(meaning(&c, 0xDC0E).starts_with("timer A runs, again and again, counts cycles; clock at 50 Hz"));
        assert!(c[1].note.is_some());
    }

    #[test]
    fn modes_banks_and_notes() {
        assert_eq!(mode(0x3B, 0x18), "multicolour bitmap");
        assert_eq!(mode(0x7B, 0x08), "an invalid mode: the picture is black");
        assert_eq!((vic_bank(0x97), vic_bank(0x94)), (0, 0xC000));
        assert!(is_rom(0x8000, 0x1800) && !is_rom(0x4000, 0x1000));
        assert_eq!(note(261.63).as_deref(), Some("C-4"));
        assert_eq!(note(277.18).as_deref(), Some("C#4"));
        assert_eq!(note(0.0), None);
    }
}

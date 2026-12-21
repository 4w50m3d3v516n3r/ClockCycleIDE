//! The C64's 64 KB: what a program takes, where the SDK puts graphics at run time, and what
//! can't work. It shows and checks; it doesn't move anything.
//!
//! The linker knows nothing of the places that the SDK uses at run time. They are in this one
//! file (`docs/SDK-INVENTORY.md` §5), and `hello_sprites_from_the_editor` in `cc-build` sees in
//! VICE whether they are still right; `as_the_sdk_has_them` reads those of `ui` from the SDK's sources.

use cc_dwarf::Program;
use cc_proto::Memory;
use serde::Serialize;

/// An FLI picture (`c64::fx::Fli`): 8 screens, then the dots, the VIC's whole bank 3.
const FLI_SCREENS: (u32, u32) = (0xC000, 0xE000);
/// Colours of a picture, or the text beside sprites and characters.
const SCREEN: (u32, u32) = (0xC000, 0xC3E8);
/// A scrolling map prepares the next picture on a second screen.
const SECOND: (u32, u32) = (0xC400, 0xC7E8);
const SHAPES: u32 = 0xD000;
const CHARACTERS: (u32, u32) = (0xD800, 0xE000);
const DOTS: (u32, u32) = (0xE000, 0xFF40);
/// Songs from the tracker: SidTune copies the player and the song there when a tune begins.
const MUSIC: u32 = 0xA000;
/// The picture of `ui::Desk`, and of `ui::Terminal` in 80 columns: its colours under the I/O chips, its dots at `DOTS`,
/// under the KERNAL, and the pointer's two sprites behind them.
const DESK_COLORS: (u32, u32) = (0xD000, 0xD3E8);
const POINTER: (u32, u32) = (0xFF40, 0xFFC0);
/// The 40 columns' pointer, in the tape buffer.
const TAPE_POINTER: u32 = 0x380;
/// What a menu, window or box covers, kept until it closes: behind the desk's colours, for both looks.
const COVERED: (u32, u32) = (0xD400, 0xE000);
/// The shapes of sprites lie before the characters. While a picture is shown, the text isn't
/// there and they have twice the room.
const ROOM: u32 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Program,
    Variables,
    Free,
    Stack,
    /// Put there while the program runs.
    Graphics,
    /// The C64's own.
    System,
}

/// `to` is the address behind the last byte.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Area {
    pub kind: Kind,
    pub from: u32,
    pub to: u32,
    pub name: cc_lang::Text,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Plan {
    pub areas: Vec<Area>,
    /// How many shapes of the files in `assets` the program contains.
    pub shapes: u32,
    pub problems: Vec<String>,
}

/// Which parts of the SDK a program uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Uses {
    pub shapes: bool,
    pub characters: bool,
    pub picture: bool,
    /// Scrolling maps.
    pub maps: bool,
    /// FLI and AFLI pictures.
    pub fli: bool,
    /// `ui::Desk`.
    pub desk: bool,
    /// `ui::Terminal` in 40 columns.
    pub terminal: bool,
    /// `ui::Terminal` in 80 columns.
    pub wide: bool,
    /// What boxes cover goes into an expansion (`use_expansion`), not under the I/O chips.
    pub covered_in_expansion: bool,
}

impl Uses {
    pub fn of(p: &Program) -> Uses {
        let code = |file: &str| p.has_code_from(&format!("c64-gfx/src/{file}.rs"));
        Uses {
            shapes: code("sprites"),
            characters: code("characters"),
            picture: code("picture") || code("canvas"),
            maps: p.has_code_from("c64lib-text/src/tiles.rs"),
            fli: p.has_code_from("c64-fx/src/fli.rs"),
            desk: p.has_code_from("c64-ui/src/desk.rs"),
            // Both terminals have code from screen.rs; only 80 columns from wide.rs.
            terminal: p.has_code_from("c64-ui/src/term/screen.rs") && !p.has_code_from("c64-ui/src/term/wide.rs"),
            wide: p.has_code_from("c64-ui/src/term/wide.rs"),
            covered_in_expansion: p.has_code_from("c64-ui/src/keep.rs"),
        }
    }
}

/// The names that the code from `cc-assets` gives to shapes.
pub fn is_shapes(symbol: &str) -> bool {
    symbol.contains("assets::") && (symbol.ends_with("_SHAPES") || symbol.ends_with("_OVERLAY"))
}

/// The name that the code from `cc-assets` gives to the bytes of a song and its player, with their address first.
pub fn is_music(symbol: &str) -> bool {
    symbol.contains("assets::") && symbol.ends_with("::_BYTES")
}

pub fn plan(m: &Memory, uses: Uses) -> Plan {
    let area = |kind, (from, to): (u32, u32), name| Area { kind, from, to, name };
    let shapes: u32 = m.symbols.iter().filter(|s| is_shapes(&s.name)).map(|s| s.size / 63).sum();
    let system = if uses.terminal { TAPE_POINTER } else { 0x400 };
    let mut areas = vec![
        area(Kind::System, (0, system), cc_lang::s!("Zero page, the processor's stack, and the KERNAL's variables")),
        area(Kind::Graphics, (system, 0x400), cc_lang::s!("The pointer's two sprites, in the tape buffer")),
        area(Kind::System, (0x400, 0x800), cc_lang::s!("Text screen")),
        area(Kind::Program, (m.start, m.file_end), cc_lang::s!("Program")),
        area(Kind::Variables, (m.file_end, m.end), cc_lang::s!("Variables")),
        area(Kind::Free, (m.end, m.limit), cc_lang::s!("Free")),
        // The local variables of functions grow down from where the stack begins: the SDK keeps 1 KB for them, or what
        // `c64::main!(start, stack_reserve = ..)` says.
        area(Kind::Stack, (m.limit, m.stack_top), cc_lang::s!("Stack: the local variables of functions")),
    ];
    let mut problems = vec![];
    problems.extend(m.problem.clone());
    if uses.fli {
        // The SDK's other graphics use these places too, at other times: FLI's are what the map shows.
        areas.push(area(Kind::Graphics, FLI_SCREENS, cc_lang::s!("FLI picture: a screen of colors for each of the 8 lines of a row")));
        areas.push(area(Kind::Graphics, DOTS, cc_lang::s!("FLI picture: dots")));
        if m.stack_top > FLI_SCREENS.0 {
            problems.push(cc_lang::t!(
                "The program shows an FLI picture, which needs $C000 to $FFFF, but the stack begins at ${:04X}. Start the program with c64::main!(start, stack_top = 0xC000)",
                m.stack_top
            ));
        }
    }
    let ui_picture = uses.desk || uses.wide;
    if ui_picture {
        let (colors, dots) = if uses.desk {
            (cc_lang::s!("Desk: colors of the picture"), cc_lang::s!("Desk: dots of the picture"))
        } else {
            (cc_lang::s!("Terminal in 80 columns: colors of the letters"), cc_lang::s!("Terminal in 80 columns: dots of the letters"))
        };
        areas.push(area(Kind::Graphics, DESK_COLORS, colors));
        areas.push(area(Kind::Graphics, DOTS, dots));
        areas.push(area(Kind::Graphics, POINTER, cc_lang::s!("The pointer's two sprites")));
        if m.high > 0 {
            problems.push(cc_lang::t!(
                "{} bytes of the program are at $E000 (under_kernal!), where the desk and the terminal in 80 columns draw. Leave under_kernal! out",
                m.high
            ));
        }
    }
    if (uses.desk || uses.terminal || uses.wide) && !uses.covered_in_expansion {
        areas.push(area(Kind::Graphics, COVERED, cc_lang::s!("What menus and boxes cover, until they close")));
    }
    // Below $C000 everything is the program's; above it only graphics.
    let shown = |a: &Area| !uses.fli || a.to <= FLI_SCREENS.0 || a.kind != Kind::Graphics || a.name.english.starts_with("FLI");
    let moved = uses.shapes || uses.characters || uses.maps;
    if moved || uses.picture {
        areas.push(area(
            Kind::Graphics,
            SCREEN,
            if uses.maps {
                cc_lang::s!("Screen of the map")
            } else if !moved {
                cc_lang::s!("Colors of the picture")
            } else if uses.picture {
                cc_lang::s!("Text screen, or colors of the picture")
            } else {
                cc_lang::s!("Text screen beside sprites and characters")
            },
        ));
        if uses.maps {
            areas.push(area(Kind::Graphics, SECOND, cc_lang::s!("Second screen of the map, for scrolling")));
        }
        if m.end > SCREEN.0 {
            problems.push(cc_lang::t!(
                "The program ends at ${:04X}, but the SDK puts the screen for sprites, characters and pictures at $C000. It must be {} bytes smaller, or use another place (VideoLayout)",
                m.end,
                m.end - SCREEN.0
            ));
        }
    }
    if uses.shapes {
        let n = shapes.clamp(1, 64);
        areas.push(area(Kind::Graphics, (SHAPES, SHAPES + n * 64), cc_lang::s!("Shapes of sprites")));
        let most = if uses.picture { 2 * ROOM } else { ROOM };
        if shapes > most {
            problems.push(if uses.picture {
                cc_lang::t!("The sprites have {shapes} shapes, and the SDK has room for {most} at a time while a picture is shown. Load fewer of them, or take frames away")
            } else {
                cc_lang::t!("The sprites have {shapes} shapes, and the SDK has room for {most} at a time. Load fewer of them, or take frames away")
            });
        }
    }
    if moved && !(uses.shapes && shapes > ROOM) {
        areas.push(area(Kind::Graphics, CHARACTERS, cc_lang::s!("Characters")));
    }
    if uses.picture {
        areas.push(area(Kind::Graphics, DOTS, cc_lang::s!("Dots of the picture")));
        if m.high > 0 {
            problems.push(cc_lang::t!(
                "{} bytes of the program are at $E000 (under_kernal!), where the SDK puts the dots of a picture. Give the picture another place (show_at)",
                m.high
            ));
        }
    } else if m.high > 0 && !ui_picture {
        areas.push(area(Kind::Program, (0xE000, 0xE000 + m.high), cc_lang::s!("Program, under the KERNAL")));
    }
    // Several song files take turns there: the biggest counts.
    let music = m.symbols.iter().filter(|s| is_music(&s.name)).map(|s| s.size.saturating_sub(2)).max();
    if let Some(size) = music {
        areas.push(area(Kind::Graphics, (MUSIC, MUSIC + size), cc_lang::s!("Music: the player and the song")));
        if m.end > MUSIC {
            problems.push(cc_lang::t!(
                "The program ends at ${:04X}, but the music is put at $A000 when it plays. The program must be {} bytes smaller",
                m.end,
                m.end - MUSIC
            ));
        }
        if (moved || uses.picture) && MUSIC + size > SCREEN.0 {
            problems.push(cc_lang::t!(
                "The music goes up to ${:04X}, but the SDK puts its screen at $C000. The songs of a file must be {} bytes smaller",
                MUSIC + size - 1,
                MUSIC + size - SCREEN.0
            ));
        }
    }
    areas.retain(|a| a.to > a.from && shown(a));
    Plan { areas, shapes, problems }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cc_proto::Symbol;

    fn memory(end: u32, high: u32, shapes: u32) -> Memory {
        let symbols = vec![
            Symbol { name: "game::assets::ships::RUN_SHAPES".into(), address: 0x900, size: shapes * 63 },
            Symbol { name: "game::assets::ships::RUN".into(), address: 0x890, size: 12 },
        ];
        Memory {
            start: 0x801,
            file_end: end - 10,
            end,
            limit: 0xCC00,
            stack_top: 0xD000,
            high,
            zero_page: 4,
            zero_page_size: 110,
            parts: vec![],
            symbols,
            problem: None,
        }
    }

    #[test]
    fn places_do_not_overlap() {
        let gfx = (0..32).map(|bits: u32| Uses {
            shapes: bits & 1 > 0,
            characters: bits & 2 > 0,
            picture: bits & 4 > 0,
            maps: bits & 8 > 0,
            fli: bits & 16 > 0,
            ..Uses::default()
        });
        // The desk and the terminals don't go with the SDK's other graphics: each with itself.
        let ui = (0..8).map(|bits: u32| Uses {
            desk: bits % 4 == 1,
            terminal: bits % 4 == 2,
            wide: bits % 4 == 3,
            covered_in_expansion: bits & 4 > 0,
            ..Uses::default()
        });
        for uses in gfx.chain(ui) {
            for shapes in [0, 32, 64] {
                let mut m = memory(0x3000, 0, shapes);
                if uses.fli {
                    m.stack_top = 0xC000;
                }
                let mut p = plan(&m, uses);
                // The free part ends where the stack begins, and the screen is in it.
                p.areas.retain(|a| a.kind != Kind::Free);
                p.areas.sort_by_key(|a| a.from);
                assert!(p.areas.windows(2).all(|w| w[0].to <= w[1].from), "{uses:?}: {:#?}", p.areas);
            }
        }
    }

    /// A constant `const NAME: u16 = 0x....;` in a file of the SDK.
    fn constant(sdk: &std::path::Path, file: &str, name: &str) -> u32 {
        let text = std::fs::read_to_string(sdk.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        let at = text.find(&format!("const {name}: u16 = 0x")).unwrap_or_else(|| panic!("{file} has no constant {name} any more"));
        let hex = &text[at..].split_once("0x").unwrap().1[..4];
        u32::from_str_radix(hex, 16).unwrap()
    }

    /// The places of `ui` as the SDK's sources have them: when the SDK moves one, the memory map must move with it.
    #[test]
    #[ignore = "needs the SDK: CC_SDK"]
    fn as_the_sdk_has_them() {
        let sdk = std::env::var_os("CC_SDK")
            .map(std::path::PathBuf::from)
            .unwrap_or(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../c64power/c64-rs"));
        let ui = |file: &str, name: &str| constant(&sdk, &format!("c64-ui/src/{file}"), name);
        let desk = std::fs::read_to_string(sdk.join("c64-ui/src/desk.rs")).unwrap();
        assert!(desk.contains("DESK_SCREEN: [(u16, u16, u8); 2] = [(0xE000, 8000, 0), (0xD000, 1000, 0)]"), "the desk's picture moved");
        assert_eq!((DOTS.0, DOTS.0 + 8000), (0xE000, 0xFF40));
        assert_eq!(DESK_COLORS, (0xD000, 0xD000 + 1000));
        assert_eq!((ui("term/wide.rs", "DOTS"), ui("term/wide.rs", "CELLS")), (DOTS.0, DESK_COLORS.0));
        assert_eq!((ui("input.rs", "EDGE_AT"), ui("input.rs", "INSIDE_AT") + 64), POINTER);
        assert_eq!((ui("input.rs", "TAPE_EDGE"), ui("input.rs", "TAPE_INSIDE") + 64), (TAPE_POINTER, 0x400));
        for file in ["paint.rs", "term/screen.rs"] {
            assert_eq!((ui(file, "KEEP"), ui(file, "KEEP_END")), COVERED, "{file}");
        }
    }

    #[test]
    fn what_does_not_fit() {
        let sprites = Uses { shapes: true, ..Uses::default() };
        let picture = Uses { picture: true, ..Uses::default() };
        let says = |m: Memory, u: Uses| plan(&m, u).problems.join("\n");
        assert_eq!(says(memory(0xC100, 0, 99), Uses::default()), "");
        assert_eq!(says(memory(0xBFFF, 0, 32), sprites), "");
        assert!(says(memory(0xC100, 0, 1), sprites).contains("256 bytes smaller"));
        assert!(says(memory(0x3000, 0, 33), sprites).contains("33 shapes, and the SDK has room for 32"));
        assert_eq!(says(memory(0x3000, 0, 64), Uses { shapes: true, ..picture }), "");
        assert!(says(memory(0x3000, 500, 0), picture).contains("500 bytes"));
        let mut m = memory(0xA100, 0, 0);
        m.symbols.push(Symbol { name: "game::assets::music::_BYTES".into(), address: 0x2000, size: 3002 });
        let p = plan(&m, Uses::default());
        assert!(p.areas.contains(&Area { kind: Kind::Graphics, from: 0xA000, to: 0xA000 + 3000, name: cc_lang::s!("Music: the player and the song") }));
        assert!(p.problems.join("").contains("256 bytes smaller"), "{:?}", p.problems);
        // 10 KB of music: without sprites and pictures it fits, with them it reaches their screen.
        let mut m = memory(0x3000, 0, 0);
        m.symbols.push(Symbol { name: "game::assets::music::_BYTES".into(), address: 0x2000, size: 10_002 });
        assert!(plan(&m, Uses::default()).problems.is_empty());
        let p = plan(&m, Uses { shapes: true, ..Uses::default() });
        assert!(p.problems.join("").contains("$C70F") && p.problems.join("").contains("1808 bytes smaller"), "{:?}", p.problems);
        // The desk draws where under_kernal! puts code; what boxes cover goes into the expansion with use_expansion.
        let desk = Uses { desk: true, ..Uses::default() };
        assert!(says(memory(0x3000, 300, 0), desk).contains("300 bytes of the program are at $E000"));
        assert!(says(memory(0x3000, 300, 0), Uses { terminal: true, ..Uses::default() }).is_empty());
        let covered = cc_lang::s!("What menus and boxes cover, until they close");
        assert!(plan(&memory(0x3000, 0, 0), desk).areas.iter().any(|a| a.name == covered && (a.from, a.to) == (0xD400, 0xE000)));
        assert!(!plan(&memory(0x3000, 0, 0), Uses { covered_in_expansion: true, ..desk }).areas.iter().any(|a| a.name == covered));
        // FLI needs the stack below $C000.
        let fli = Uses { fli: true, ..Uses::default() };
        assert!(says(memory(0x3000, 0, 0), fli).contains("stack_top = 0xC000"));
        let mut m = memory(0x3000, 0, 0);
        // As the tool host reports it: 1 KB below the stack's top.
        (m.stack_top, m.limit) = (0xC000, 0xBC00);
        let p = plan(&m, fli);
        assert!(p.problems.is_empty(), "{:?}", p.problems);
        assert!(p.areas.contains(&Area { kind: Kind::Stack, from: 0xBC00, to: 0xC000, name: cc_lang::s!("Stack: the local variables of functions") }));
        // With c64::main!(start, stack_reserve = 768): the stack has 768 bytes, and the program may end closer to it.
        let mut m = memory(0xCD00, 0, 0);
        m.limit = 0xD000 - 768;
        let p = plan(&m, Uses::default());
        assert!(p.problems.is_empty(), "{:?}", p.problems);
        assert!(p.areas.contains(&Area { kind: Kind::Stack, from: 0xCD00, to: 0xD000, name: cc_lang::s!("Stack: the local variables of functions") }));
    }
}

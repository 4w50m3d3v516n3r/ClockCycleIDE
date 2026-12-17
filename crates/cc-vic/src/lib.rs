//! What the C64's graphics chip can show. The one place that knows its rules.

pub mod bitmap;
pub mod chars;
pub mod convert;
pub mod fli;
pub mod sprite;

use serde::{Deserialize, Serialize};

/// The 16 colours, with the names that the SDK gives them.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Color {
    #[default]
    Black,
    White,
    Red,
    Cyan,
    Purple,
    Green,
    Blue,
    Yellow,
    Orange,
    Brown,
    LightRed,
    DarkGray,
    Gray,
    LightGreen,
    LightBlue,
    LightGray,
}

impl Color {
    pub const ALL: [Color; 16] = [
        Color::Black,
        Color::White,
        Color::Red,
        Color::Cyan,
        Color::Purple,
        Color::Green,
        Color::Blue,
        Color::Yellow,
        Color::Orange,
        Color::Brown,
        Color::LightRed,
        Color::DarkGray,
        Color::Gray,
        Color::LightGreen,
        Color::LightBlue,
        Color::LightGray,
    ];

    /// The lower four bits count, as in the chip's registers.
    pub fn from_nibble(n: u8) -> Color {
        Color::ALL[(n & 15) as usize]
    }

    /// As it is written in Rust.
    /// Its name for a person, as the files write it, or in German.
    pub fn name(self) -> String {
        const NAMES: [cc_lang::Text; 16] = [
            cc_lang::s!("Black"),
            cc_lang::s!("White"),
            cc_lang::s!("Red"),
            cc_lang::s!("Cyan"),
            cc_lang::s!("Purple"),
            cc_lang::s!("Green"),
            cc_lang::s!("Blue"),
            cc_lang::s!("Yellow"),
            cc_lang::s!("Orange"),
            cc_lang::s!("Brown"),
            cc_lang::s!("LightRed"),
            cc_lang::s!("DarkGray"),
            cc_lang::s!("Gray"),
            cc_lang::s!("LightGreen"),
            cc_lang::s!("LightBlue"),
            cc_lang::s!("LightGray"),
        ];
        NAMES[self as usize].get().to_string()
    }

    /// The nearest one to red, green and blue, as the eye sees it.
    pub fn nearest(rgb: [u8; 3], palette: &Palette) -> Color {
        let want = oklab(rgb);
        let far = |c: &Color| oklab(palette[*c as usize]).iter().zip(want).map(|(a, b)| (a - b).powi(2)).sum::<f32>();
        Color::ALL.into_iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or_default()
    }
}

pub type Palette = [[u8; 3]; 16];

const fn palette(c: [u32; 16]) -> Palette {
    let mut p = [[0; 3]; 16];
    let mut i = 0;
    while i < 16 {
        p[i] = [(c[i] >> 16) as u8, (c[i] >> 8) as u8, c[i] as u8];
        i += 1;
    }
    p
}

/// Philip Timmermann's measurement of the PAL chip ("Pepto"). VICE has it as `pepto-pal`.
pub const PEPTO: Palette = palette([
    0x000000, 0xffffff, 0x68372b, 0x70a4b2, 0x6f3d86, 0x588d43, 0x352879, 0xb8c76f, 0x6f4f25, 0x433900, 0x9a6759, 0x444444, 0x6c6c6c, 0x9ad284, 0x6c5eb5,
    0x959595,
]);

/// His newer one, with more colour. VICE has it as `colodore`.
pub const COLODORE: Palette = palette([
    0x000000, 0xffffff, 0x96282e, 0x5bd6ce, 0x9f2dad, 0x41b936, 0x2724c4, 0xeff347, 0x9f4815, 0x5e3500, 0xda5f66, 0x474747, 0x787878, 0x91ff84, 0x6864ff,
    0xaeaeae,
]);

/// A palette file of VICE (`.vpl`): its name from the line `# NAME:`, and the 16 colours. Each colour is a line of
/// red, green and blue in hexadecimal, sometimes with a fourth number that VICE uses for dithering; `#` begins a
/// comment. `None` if it has fewer than 16 colours or is something else.
pub fn read_vpl(text: &str) -> Option<(Option<String>, Palette)> {
    let mut name = None;
    let mut colors = Vec::with_capacity(16);
    for line in text.lines() {
        let line = line.trim();
        if let Some(c) = line.strip_prefix('#') {
            if let Some(n) = c.trim().strip_prefix("NAME:") {
                name = Some(n.trim().to_string()).filter(|n| !n.is_empty());
            }
            continue;
        }
        if line.is_empty() || colors.len() == 16 {
            continue;
        }
        let parts: Vec<u8> = line.split_whitespace().take(3).map(|x| u8::from_str_radix(x, 16)).collect::<Result<_, _>>().ok()?;
        colors.push(<[u8; 3]>::try_from(parts).ok()?);
    }
    Some((name, colors.try_into().ok()?))
}

/// Björn Ottosson's colour space: equal distances look equally far.
pub fn oklab(rgb: [u8; 3]) -> [f32; 3] {
    let linear = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    oklab_linear(rgb.map(linear))
}

/// The same from light that is not yet bent for the screen: red, green and blue from 0 to 1.
pub fn oklab_linear([r, g, b]: [f32; 3]) -> [f32; 3] {
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_colour_is_nearest_to_itself() {
        for p in [PEPTO, COLODORE] {
            for c in Color::ALL {
                assert_eq!(Color::nearest(p[c as usize], &p), c);
            }
        }
        assert_eq!(Color::nearest([140, 30, 40], &COLODORE), Color::Red);
        assert_eq!(Color::from_nibble(0xF6).name(), "Blue");
    }

    #[test]
    fn palette_files_of_vice() {
        let mut text = String::from("#\n# VICE Palette file\n#\n# TYPE:VICII\n# NAME:Some/Body\n\n");
        for c in COLODORE {
            text += &format!("# a colour\n{:02X} {:02X} {:02x} 3\n\n", c[0], c[1], c[2]);
        }
        assert_eq!(read_vpl(&text), Some((Some("Some/Body".into()), COLODORE)));
        // Without a name; and too few colours.
        let plain: String = PEPTO.iter().map(|c| format!("{:02X} {:02X} {:02X}\n", c[0], c[1], c[2])).collect();
        assert_eq!(read_vpl(&plain), Some((None, PEPTO)));
        assert_eq!(read_vpl("00 00 00\nFF FF FF\n"), None);
        assert_eq!(read_vpl("not a palette\n"), None);
    }
}

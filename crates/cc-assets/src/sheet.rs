//! `*.sprites.ron`: sprites with their colours and animations. The dots are written as the SDK
//! writes them (`c64::shape`): `.` is empty, `#` a dot; in multicolour `+`, `o` and `#`.

use std::fmt::Write;

use cc_vic::Color;
use cc_vic::sprite::{self, Shape};
use serde::{Deserialize, Serialize};

use crate::{Problem, is_name};

/// A file with a higher number comes from a newer IDE. 2: a frame can have its own `hold`; files without one stay 1.
pub const FORMAT: u32 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// Only for looking at it in the editor.
    pub background: Color,
    /// These two are the same for all multicolour sprites on the screen.
    pub multicolor0: Color,
    pub multicolor1: Color,
    pub sprites: Vec<Sprite>,
    /// A plan of the screen: which of them are there together. Only for the editor.
    pub stage: Vec<Actor>,
}

/// One sprite on the stage. Places count as in the SDK: 0, 0 is the upper left corner of the screen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Actor {
    pub sprite: String,
    pub x: i16,
    pub y: i16,
}

impl Default for Sheet {
    /// Every ink can be seen on the background.
    fn default() -> Sheet {
        Sheet { background: Color::Black, multicolor0: Color::DarkGray, multicolor1: Color::LightGray, sprites: vec![], stage: vec![] }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sprite {
    pub name: String,
    pub color: Color,
    pub multicolor: bool,
    /// Twice as wide, twice as high.
    pub wide: bool,
    pub tall: bool,
    /// The animation shows each frame for so many pictures of the screen.
    pub hold: u8,
    pub play: Play,
    /// A second sprite in front of it, with normal dots in this colour: for outlines.
    pub overlay: Option<Color>,
    pub frames: Vec<Frame>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Play {
    /// After the last frame the first one comes again.
    #[default]
    Loop,
    /// Forwards and backwards.
    PingPong,
    /// It stops at the last frame.
    Once,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub shape: Shape,
    /// Empty if the sprite has no overlay. It stays when the overlay is switched off.
    pub overlay: Shape,
    /// How many pictures of the screen this frame stays. None: the sprite's `hold`.
    pub hold: Option<u8>,
}

impl Default for Frame {
    fn default() -> Frame {
        Frame { shape: [0; 63], overlay: [0; 63], hold: None }
    }
}

impl Sprite {
    pub fn new(name: String) -> Sprite {
        Sprite {
            name,
            color: Color::White,
            multicolor: false,
            wide: false,
            tall: false,
            hold: 6,
            play: Play::Loop,
            overlay: None,
            frames: vec![Frame::default()],
        }
    }
}

// --- as it is in the file

#[derive(Deserialize)]
struct Head {
    format: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[allow(dead_code)]
    format: u32,
    background: Color,
    multicolor0: Color,
    multicolor1: Color,
    sprites: Vec<FileSprite>,
    #[serde(default)]
    stage: Vec<Actor>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileSprite {
    name: String,
    color: Color,
    multicolor: bool,
    #[serde(default)]
    wide: bool,
    #[serde(default)]
    tall: bool,
    hold: u8,
    play: Play,
    #[serde(default)]
    overlay: Option<Color>,
    frames: Vec<FileFrame>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileFrame {
    #[serde(default)]
    hold: Option<u8>,
    dots: Vec<String>,
    #[serde(default)]
    overlay: Vec<String>,
}

const NORMAL: &[u8] = b".#";
const MULTI: &[u8] = b".+o#";

fn rows_to_shape(rows: &[String], multicolor: bool) -> Result<Shape, String> {
    let (signs, columns) = if multicolor { (MULTI, 12) } else { (NORMAL, 24) };
    if rows.len() != sprite::HEIGHT {
        return Err(cc_lang::t!("a sprite has {} rows, not {}", sprite::HEIGHT, rows.len()));
    }
    let mut dots = Vec::with_capacity(columns * sprite::HEIGHT);
    for r in rows {
        if r.chars().count() != columns {
            return Err(cc_lang::t!("the row \"{r}\" must have {columns} dots"));
        }
        for c in r.bytes() {
            let d = signs
                .iter()
                .position(|s| *s == c)
                .ok_or_else(|| cc_lang::t!("in the row \"{r}\" only these are allowed: {}", String::from_utf8_lossy(signs)))?;
            dots.push(d as u8);
        }
    }
    Ok(sprite::shape(&dots, multicolor))
}

impl Sheet {
    /// An empty file has no sprites yet.
    pub fn read(text: &str) -> Result<Sheet, Problem> {
        if text.trim().is_empty() {
            return Ok(Sheet::default());
        }
        let options = ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
        let wrong = |e: ron::error::SpannedError| Problem { line: e.span.start.line, column: e.span.start.col, text: e.code.to_string() };
        // Else a newer file would only give a riddle about unknown fields.
        if let Ok(h) = options.from_str::<Head>(text)
            && h.format > FORMAT
        {
            return Err(Problem { line: 1, column: 1, text: cc_lang::t!("this file comes from a newer ClockCycleIDE") });
        }
        let f: File = options.from_str(text).map_err(wrong)?;
        // The parser is done: a place can only be found by looking for the name.
        let at = |name: &str, what: String| {
            let line = text.lines().position(|l| l.contains(&format!("\"{name}\""))).map_or(1, |i| i + 1);
            Problem { line, column: 1, text: format!("{name}: {what}") }
        };
        let mut s = Sheet { background: f.background, multicolor0: f.multicolor0, multicolor1: f.multicolor1, sprites: vec![], stage: vec![] };
        for x in f.sprites {
            let mut frames = vec![];
            for (i, r) in x.frames.iter().enumerate() {
                let shape = |rows: &[String], multi| rows_to_shape(rows, multi).map_err(|e| at(&x.name, cc_lang::t!("frame {}: {e}", i + 1)));
                let overlay = if r.overlay.is_empty() { [0; 63] } else { shape(&r.overlay, false)? };
                if r.hold == Some(0) {
                    return Err(at(&x.name, cc_lang::t!("frame {}: hold must be at least 1", i + 1)));
                }
                frames.push(Frame { shape: shape(&r.dots, x.multicolor)?, overlay, hold: r.hold });
            }
            let Some(problem) = (if !is_name(&x.name) {
                Some(cc_lang::t!("a name has capital letters, digits and _, and begins with a letter"))
            } else if s.sprites.iter().any(|o: &Sprite| o.name == x.name) {
                Some(cc_lang::t!("this name is there twice"))
            } else if frames.is_empty() {
                Some(cc_lang::t!("a sprite needs at least one frame"))
            } else if x.hold == 0 {
                Some(cc_lang::t!("hold must be at least 1"))
            } else {
                None
            }) else {
                let FileSprite { name, color, multicolor, wide, tall, hold, play, overlay, .. } = x;
                s.sprites.push(Sprite { name, color, multicolor, wide, tall, hold, play, overlay, frames });
                continue;
            };
            return Err(at(&x.name, problem));
        }
        if let Some(a) = f.stage.iter().find(|a| !s.sprites.iter().any(|x| x.name == a.sprite)) {
            return Err(at(&a.sprite, cc_lang::t!("this sprite is on the stage, but not in the file")));
        }
        s.stage = f.stage;
        Ok(s)
    }

    /// Always the same text for the same sheet, with a line for each thing: good for `git diff`.
    pub fn write(&self) -> String {
        let mut t = String::from("// Sprites for the C64. ClockCycleIDE's sprite editor writes this file.\n(\n");
        let w = &mut t;
        // Writing to a String can't fail.
        // Older IDEs read the file as long as no frame has its own hold.
        let own = self.sprites.iter().any(|s| s.frames.iter().any(|f| f.hold.is_some()));
        let _ = writeln!(w, "    format: {},", if own { FORMAT } else { 1 });
        let _ = writeln!(w, "    background: {:?},", self.background);
        let _ = writeln!(w, "    multicolor0: {:?},", self.multicolor0);
        let _ = writeln!(w, "    multicolor1: {:?},", self.multicolor1);
        w.push_str("    sprites: [\n");
        for s in &self.sprites {
            w.push_str("        (\n");
            let _ = writeln!(w, "            name: \"{}\",", s.name);
            let _ = writeln!(w, "            color: {:?},", s.color);
            let _ = writeln!(w, "            multicolor: {},", s.multicolor);
            let _ = writeln!(w, "            wide: {},", s.wide);
            let _ = writeln!(w, "            tall: {},", s.tall);
            let _ = writeln!(w, "            hold: {},", s.hold);
            let _ = writeln!(w, "            play: {:?},", s.play);
            if let Some(c) = s.overlay {
                let _ = writeln!(w, "            overlay: {c:?},");
            }
            w.push_str("            frames: [\n");
            for f in &s.frames {
                w.push_str("                (\n");
                if let Some(h) = f.hold {
                    let _ = writeln!(w, "                    hold: {h},");
                }
                rows(w, "dots", &f.shape, s.multicolor);
                if s.overlay.is_some() || f.overlay != [0; 63] {
                    rows(w, "overlay", &f.overlay, false);
                }
                w.push_str("                ),\n");
            }
            w.push_str("            ],\n        ),\n");
        }
        w.push_str("    ],\n");
        if !self.stage.is_empty() {
            w.push_str("    stage: [\n");
            for a in &self.stage {
                let _ = writeln!(w, "        (sprite: \"{}\", x: {}, y: {}),", a.sprite, a.x, a.y);
            }
            w.push_str("    ],\n");
        }
        w.push_str(")\n");
        t
    }
}

fn rows(w: &mut String, name: &str, shape: &Shape, multicolor: bool) {
    let signs = if multicolor { MULTI } else { NORMAL };
    let _ = writeln!(w, "                    {name}: [");
    for r in sprite::dots(shape, multicolor).chunks(sprite::columns(multicolor)) {
        let _ = writeln!(w, "                        \"{}\",", r.iter().map(|d| signs[*d as usize] as char).collect::<String>());
    }
    w.push_str("                    ],\n");
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn sample() -> Sheet {
        let shape = |n: usize| std::array::from_fn(|i| (i * n + 7) as u8);
        let mut run = Sprite::new("RUN".into());
        run.multicolor = true;
        run.overlay = Some(Color::Black);
        run.play = Play::PingPong;
        run.frames = (1..4).map(|n| Frame { shape: shape(n), overlay: shape(n + 9), hold: None }).collect();
        let mut ball = Sprite::new("BALL".into());
        (ball.wide, ball.hold, ball.color) = (true, 200, Color::LightRed);
        ball.frames[0].shape = shape(5);
        Sheet {
            background: Color::Blue,
            multicolor0: Color::LightRed,
            multicolor1: Color::Brown,
            sprites: vec![run, ball],
            stage: vec![Actor { sprite: "BALL".into(), x: -5, y: 190 }],
        }
    }

    #[test]
    fn there_and_back() {
        for s in [sample(), Sheet::default()] {
            let t = s.write();
            assert_eq!(Sheet::read(&t), Ok(s));
            assert_eq!(Sheet::read(&t).unwrap().write(), t);
        }
    }

    #[test]
    fn a_frame_can_stay_longer() {
        let mut s = sample();
        assert!(s.write().contains("    format: 1,"), "files without it stay readable for older IDEs");
        s.sprites[0].frames[1].hold = Some(30);
        let t = s.write();
        assert!(t.contains("    format: 2,") && t.contains("                    hold: 30,"), "{t}");
        assert_eq!(Sheet::read(&t), Ok(s));
        assert!(Sheet::read(&t.replace("hold: 30,", "hold: 0,")).unwrap_err().text.contains("frame 2"));
        assert_eq!(Sheet::read(&t.replace("format: 2,", "format: 3,")).unwrap_err().text, "this file comes from a newer ClockCycleIDE");
    }

    #[test]
    fn a_hidden_overlay_is_not_lost() {
        let mut s = sample();
        s.sprites[0].overlay = None;
        assert_eq!(Sheet::read(&s.write()), Ok(s));
    }

    #[test]
    fn mistakes_have_a_place() {
        let t = sample().write();
        let wrong = |from: &str, to: &str| Sheet::read(&t.replacen(from, to, 1)).unwrap_err();
        let line = |what: &str| t.lines().position(|l| l.contains(what)).unwrap() + 1;
        let p = wrong("color: White", "color: Pink");
        assert_eq!(p.line, line("color: White"), "{p:?}");
        assert!(p.text.contains("Pink"), "{p:?}");
        assert_eq!(wrong("\"BALL\"", "\"RUN\"").text, "RUN: this name is there twice");
        assert_eq!(wrong("\"BALL\"", "\"ball\"").line, line("\"BALL\""));
        assert!(wrong("hold: 6", "hold: 0").text.contains("hold"));
        assert!(wrong("hold: 6", "speed: 6").text.contains("speed"));
        assert!(wrong("format: 1", "format: 99").text.contains("newer"));
        let row = t.lines().find(|l| l.trim().starts_with('"')).unwrap();
        assert!(wrong(row, &row.replacen(['+', 'o', '#', '.'], "x", 1)).text.contains("only these"));
        assert!(wrong("sprite: \"BALL\"", "sprite: \"CAT\"").text.contains("on the stage"));
        assert!(wrong(row, "\"..\",").text.contains("12 dots"));
        assert!(wrong(row, "").text.contains("21 rows, not 20"));
        assert!(Sheet::read("(").is_err());
        assert_eq!(Sheet::read(" \n"), Ok(Sheet::default()));
    }
}

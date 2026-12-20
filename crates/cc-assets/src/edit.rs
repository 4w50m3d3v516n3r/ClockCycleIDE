//! Changes to a sheet. Each gives the lines of the file that become others: that is what the
//! window puts into its text, where it can be undone.

use cc_vic::Color;
use cc_vic::sprite::Shape;
use serde::{Deserialize, Serialize};

use crate::sheet::{Actor, Frame, Play, Sheet, Sprite};
use crate::{free_name, is_name};

/// Sprites and frames count from 0.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Edit {
    Colors {
        background: Color,
        multicolor0: Color,
        multicolor1: Color,
    },
    /// Its bytes stay when multicolour goes on or off, as in the C64.
    Sprite {
        sprite: usize,
        look: Look,
    },
    /// Before `at`. With `copy` it begins as that one; with `frames` it has these.
    AddSprite {
        at: usize,
        copy: Option<usize>,
        name: String,
        #[serde(default)]
        frames: Option<Vec<FrameDots>>,
    },
    /// All its frames anew: Clear Sprite, a change of every frame, frames turned by an angle.
    Frames {
        sprite: usize,
        frames: Vec<FrameDots>,
    },
    /// How long a frame stays. None: as long as the sprite's `hold`.
    FrameHold {
        sprite: usize,
        frame: usize,
        hold: Option<u8>,
    },
    /// Edits that are one step: dots of several sprites drawn as one picture. All of them, or none.
    Several {
        edits: Vec<Edit>,
    },
    RemoveSprite {
        sprite: usize,
    },
    MoveSprite {
        from: usize,
        to: usize,
    },
    AddFrame {
        sprite: usize,
        at: usize,
        copy: Option<usize>,
    },
    RemoveFrame {
        sprite: usize,
        frame: usize,
    },
    MoveFrame {
        sprite: usize,
        from: usize,
        to: usize,
    },
    /// Row by row.
    Dots {
        sprite: usize,
        frame: usize,
        overlay: bool,
        dots: Vec<u8>,
    },
    /// The whole plan anew.
    Stage {
        actors: Vec<Actor>,
    },
}

/// A frame as the window has it: a digit for each dot, row by row, as in [`Edit::Dots`].
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct FrameDots {
    pub dots: Vec<u8>,
    /// Empty: none.
    #[serde(default)]
    pub overlay: Vec<u8>,
    #[serde(default)]
    pub hold: Option<u8>,
}

impl FrameDots {
    fn frame(&self, multicolor: bool) -> Result<Frame, String> {
        let wanted = if multicolor { 12 * 21 } else { 24 * 21 };
        if self.dots.len() != wanted || !(self.overlay.is_empty() || self.overlay.len() == 24 * 21) || self.hold == Some(0) {
            return Err(cc_lang::t!("a frame has {wanted} dots and a hold of at least 1"));
        }
        let overlay = if self.overlay.is_empty() { [0; 63] } else { cc_vic::sprite::shape(&self.overlay, false) };
        Ok(Frame { shape: cc_vic::sprite::shape(&self.dots, multicolor), overlay, hold: self.hold })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub name: String,
    pub color: Color,
    pub multicolor: bool,
    pub wide: bool,
    pub tall: bool,
    pub hold: u8,
    pub play: Play,
    pub overlay: Option<Color>,
}

/// The lines `first` up to before `end`, from 0, become `text`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Change {
    pub first: usize,
    pub end: usize,
    pub text: String,
}

fn gone() -> String {
    cc_lang::t!("this sprite isn't there any more")
}

impl Sheet {
    pub fn edit(&mut self, e: Edit) -> Result<(), String> {
        let count = self.sprites.len();
        match e {
            Edit::Colors { background, multicolor0, multicolor1 } => {
                (self.background, self.multicolor0, self.multicolor1) = (background, multicolor0, multicolor1);
            }
            Edit::Sprite { sprite, look } => {
                if !is_name(&look.name) {
                    return Err(cc_lang::t!("A name has capital letters, digits and _, and begins with a letter."));
                }
                if self.sprites.iter().enumerate().any(|(i, s)| i != sprite && s.name == look.name) {
                    return Err(cc_lang::t!("There is a {} already.", look.name));
                }
                let s = self.sprites.get_mut(sprite).ok_or_else(gone)?;
                let Look { name, color, multicolor, wide, tall, hold, play, overlay } = look;
                self.stage.iter_mut().filter(|a| a.sprite == s.name).for_each(|a| a.sprite.clone_from(&name));
                *s = Sprite { name, color, multicolor, wide, tall, hold: hold.max(1), play, overlay, frames: std::mem::take(&mut s.frames) };
            }
            Edit::AddSprite { at, copy, name, frames } => {
                let name = free_name(&name, self.sprites.iter().map(|s| s.name.as_str()));
                if !is_name(&name) {
                    return Err(cc_lang::t!("A name has capital letters, digits and _, and begins with a letter."));
                }
                let mut new = match copy {
                    Some(i) => Sprite { name, ..self.sprites.get(i).ok_or_else(gone)?.clone() },
                    None => Sprite::new(name),
                };
                if let Some(f) = frames {
                    new.frames = f.iter().map(|f| f.frame(new.multicolor)).collect::<Result<_, _>>()?;
                    if new.frames.is_empty() {
                        new.frames.push(Frame::default());
                    }
                }
                self.sprites.insert(at.min(count), new);
            }
            Edit::Frames { sprite, frames } => {
                let s = self.sprites.get_mut(sprite).ok_or_else(gone)?;
                let new: Vec<Frame> = frames.iter().map(|f| f.frame(s.multicolor)).collect::<Result<_, _>>()?;
                s.frames = if new.is_empty() { vec![Frame::default()] } else { new };
            }
            Edit::FrameHold { sprite, frame, hold } => {
                let f = self.sprites.get_mut(sprite).and_then(|s| s.frames.get_mut(frame)).ok_or_else(gone)?;
                f.hold = hold.map(|h| h.max(1));
            }
            Edit::Several { edits } => {
                let mut new = self.clone();
                for e in edits {
                    new.edit(e)?;
                }
                *self = new;
            }
            Edit::RemoveSprite { sprite } if sprite < count => {
                let old = self.sprites.remove(sprite);
                self.stage.retain(|a| a.sprite != old.name);
            }
            Edit::MoveSprite { from, to } if from < count && to < count => {
                let s = self.sprites.remove(from);
                self.sprites.insert(to, s);
            }
            Edit::RemoveSprite { .. } | Edit::MoveSprite { .. } => return Err(gone()),
            Edit::AddFrame { sprite, at, copy } => {
                let s = self.sprites.get_mut(sprite).ok_or_else(gone)?;
                let new = copy.and_then(|i| s.frames.get(i)).cloned().unwrap_or_default();
                s.frames.insert(at.min(s.frames.len()), new);
            }
            Edit::RemoveFrame { sprite, frame } => {
                let s = self.sprites.get_mut(sprite).ok_or_else(gone)?;
                if frame >= s.frames.len() {
                    return Err(gone());
                }
                s.frames.remove(frame);
                // There is always one.
                if s.frames.is_empty() {
                    s.frames.push(Frame::default());
                }
            }
            Edit::MoveFrame { sprite, from, to } => {
                let s = self.sprites.get_mut(sprite).ok_or_else(gone)?;
                if from >= s.frames.len() || to >= s.frames.len() {
                    return Err(gone());
                }
                let f = s.frames.remove(from);
                s.frames.insert(to, f);
            }
            Edit::Dots { sprite, frame, overlay, dots } => {
                let s = self.sprites.get_mut(sprite).ok_or_else(gone)?;
                let multicolor = s.multicolor && !overlay;
                let f = s.frames.get_mut(frame).ok_or_else(gone)?;
                let shape: Shape = cc_vic::sprite::shape(&dots, multicolor);
                *if overlay { &mut f.overlay } else { &mut f.shape } = shape;
            }
            Edit::Stage { actors } => {
                if actors.iter().any(|a| !self.sprites.iter().any(|s| s.name == a.sprite)) {
                    return Err(gone());
                }
                self.stage = actors;
            }
        }
        Ok(())
    }
}

/// What is different between two texts, as one change. None: nothing.
pub fn difference(old: &str, new: &str) -> Option<Change> {
    if old == new {
        return None;
    }
    let (a, b): (Vec<&str>, Vec<&str>) = (old.split_inclusive('\n').collect(), new.split_inclusive('\n').collect());
    let first = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let same = a[first..].iter().rev().zip(b[first..].iter().rev()).take_while(|(x, y)| x == y).count();
    Some(Change { first, end: a.len() - same, text: b[first..b.len() - same].concat() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::tests::sample;

    fn apply(old: &str, c: &Change) -> String {
        let lines: Vec<&str> = old.split_inclusive('\n').collect();
        lines[..c.first].concat() + &c.text + &lines[c.end..].concat()
    }

    fn look(s: &Sprite) -> Look {
        Look { name: s.name.clone(), color: s.color, multicolor: s.multicolor, wide: s.wide, tall: s.tall, hold: s.hold, play: s.play, overlay: s.overlay }
    }

    #[test]
    fn each_change_is_small_and_right() {
        let s = sample();
        let old = s.write();
        let edits = [
            (Edit::Colors { background: Color::Red, multicolor0: s.multicolor0, multicolor1: s.multicolor1 }, 1),
            (Edit::Dots { sprite: 0, frame: 1, overlay: false, dots: vec![0; 252] }, 21),
            (Edit::Dots { sprite: 0, frame: 1, overlay: true, dots: vec![1; 504] }, 21),
            (Edit::Sprite { sprite: 1, look: Look { hold: 3, ..look(&s.sprites[1]) } }, 1),
            (Edit::AddFrame { sprite: 1, at: 1, copy: None }, 25),
            (Edit::RemoveFrame { sprite: 1, frame: 0 }, 21),
        ];
        for (e, most) in edits {
            let mut n = s.clone();
            n.edit(e.clone()).unwrap();
            let new = n.write();
            let c = difference(&old, &new).unwrap();
            assert_eq!(apply(&old, &c), new, "{e:?}");
            assert!(c.text.lines().count() <= most && c.end - c.first <= most, "{e:?}: {c:?}");
        }
        assert_eq!(difference(&old, &old), None);
    }

    #[test]
    fn sprites_and_frames_come_and_go() {
        let mut s = sample();
        s.edit(Edit::AddSprite { at: 9, copy: Some(0), name: "RUN".into(), frames: None }).unwrap();
        assert_eq!((s.sprites[2].name.as_str(), &s.sprites[2].frames), ("RUN_2", &s.sprites[0].frames));
        s.edit(Edit::MoveSprite { from: 2, to: 0 }).unwrap();
        assert_eq!(s.sprites.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["RUN_2", "RUN", "BALL"]);
        s.edit(Edit::RemoveSprite { sprite: 0 }).unwrap();
        assert_eq!(s, sample());
        s.edit(Edit::MoveFrame { sprite: 0, from: 0, to: 2 }).unwrap();
        assert_eq!(s.sprites[0].frames[2], sample().sprites[0].frames[0]);
        s.edit(Edit::RemoveFrame { sprite: 1, frame: 0 }).unwrap();
        assert_eq!(s.sprites[1].frames, [Frame::default()]);
    }

    #[test]
    fn all_frames_at_once() {
        let mut s = sample();
        let blank = |hold| FrameDots { dots: vec![0; 12 * 21], overlay: vec![1; 24 * 21], hold };
        s.edit(Edit::Frames { sprite: 0, frames: vec![blank(None), blank(Some(9))] }).unwrap();
        assert_eq!(s.sprites[0].frames.len(), 2);
        assert_eq!((s.sprites[0].frames[0].shape, s.sprites[0].frames[0].overlay), ([0; 63], [0xFF; 63]));
        assert_eq!(s.sprites[0].frames[1].hold, Some(9));
        s.edit(Edit::FrameHold { sprite: 0, frame: 0, hold: Some(4) }).unwrap();
        assert_eq!(s.sprites[0].frames[0].hold, Some(4));
        // A mirrored copy: a new sprite with frames of its own, in one step.
        s.edit(Edit::AddSprite { at: 1, copy: Some(0), name: "RUN_LEFT".into(), frames: Some(vec![blank(None)]) }).unwrap();
        assert_eq!((s.sprites[1].name.as_str(), s.sprites[1].frames.len(), s.sprites[1].multicolor), ("RUN_LEFT", 1, true));
        s.edit(Edit::Several { edits: vec![Edit::RemoveSprite { sprite: 1 }, Edit::Dots { sprite: 1, frame: 0, overlay: false, dots: vec![1; 24 * 21] }] })
            .unwrap();
        assert_eq!((s.sprites.len(), s.sprites[1].frames[0].shape), (2, [0xFF; 63]));
    }

    #[test]
    fn multicolour_keeps_the_bytes() {
        let mut s = sample();
        let off = Look { multicolor: false, ..look(&s.sprites[0]) };
        s.edit(Edit::Sprite { sprite: 0, look: off }).unwrap();
        assert_eq!(s.sprites[0].frames, sample().sprites[0].frames);
        assert_eq!(Sheet::read(&s.write()), Ok(s));
    }

    #[test]
    fn what_is_not_there_cannot_change() {
        let mut s = sample();
        let name = |name: &str| Look { name: name.into(), ..look(&sample().sprites[0]) };
        for e in [
            Edit::Sprite { sprite: 0, look: name("BALL") },
            Edit::Sprite { sprite: 0, look: name("a b") },
            Edit::Sprite { sprite: 7, look: name("X") },
            Edit::AddSprite { at: 0, copy: Some(7), name: "X".into(), frames: None },
            Edit::AddSprite { at: 0, copy: None, name: "x".into(), frames: None },
            Edit::Frames { sprite: 0, frames: vec![FrameDots { dots: vec![0; 10], overlay: vec![], hold: None }] },
            Edit::FrameHold { sprite: 1, frame: 3, hold: None },
            // The second fails: the first must not stay.
            Edit::Several { edits: vec![Edit::RemoveSprite { sprite: 0 }, Edit::RemoveSprite { sprite: 5 }] },
            Edit::RemoveSprite { sprite: 2 },
            Edit::MoveSprite { from: 0, to: 2 },
            Edit::RemoveFrame { sprite: 1, frame: 1 },
            Edit::MoveFrame { sprite: 1, from: 0, to: 1 },
            Edit::Dots { sprite: 1, frame: 1, overlay: false, dots: vec![] },
        ] {
            assert!(s.edit(e.clone()).is_err(), "{e:?}");
        }
        assert_eq!(s, sample());
    }
}

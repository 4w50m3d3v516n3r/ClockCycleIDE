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
    /// Before `at`. With `copy` it begins as that one.
    AddSprite {
        at: usize,
        copy: Option<usize>,
        name: String,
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
            Edit::AddSprite { at, copy, name } => {
                let name = free_name(&name, self.sprites.iter().map(|s| s.name.as_str()));
                if !is_name(&name) {
                    return Err(cc_lang::t!("A name has capital letters, digits and _, and begins with a letter."));
                }
                let new = match copy {
                    Some(i) => Sprite { name, ..self.sprites.get(i).ok_or_else(gone)?.clone() },
                    None => Sprite::new(name),
                };
                self.sprites.insert(at.min(count), new);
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
        s.edit(Edit::AddSprite { at: 9, copy: Some(0), name: "RUN".into() }).unwrap();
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
            Edit::AddSprite { at: 0, copy: Some(7), name: "X".into() },
            Edit::AddSprite { at: 0, copy: None, name: "x".into() },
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

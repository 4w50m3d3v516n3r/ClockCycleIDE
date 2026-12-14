//! The editors' engine in the window, as WebAssembly. One function: a question and an answer,
//! both JSON. Nothing is remembered here; the file's text is in the window.

use cc_assets::edit::{Change, Edit, difference};
use cc_assets::sheet::{Sheet, Sprite};
use cc_paint::{Picture, Point, Tool, Turn};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "ask", rename_all = "camelCase")]
enum Question {
    /// What is in a file?
    Read {
        text: String,
    },
    /// Which lines change?
    Edit {
        text: String,
        edit: Edit,
    },
    Draw {
        width: usize,
        dots: String,
        tool: Tool,
        points: Vec<Point>,
        dot: u8,
    },
    Turn {
        width: usize,
        dots: String,
        turn: Turn,
        wide: usize,
    },
    Name {
        text: String,
    },
}

/// Dots go over the border as digits: short, and quick to read.
fn digits(dots: &[u8]) -> String {
    dots.iter().map(|d| (b'0' + d.min(&9)) as char).collect()
}

fn dots(digits: &str) -> Vec<u8> {
    digits.bytes().map(|b| b.saturating_sub(b'0')).collect()
}

#[derive(Serialize)]
struct Shown {
    name: String,
    color: u8,
    multicolor: bool,
    wide: bool,
    tall: bool,
    hold: u8,
    play: cc_assets::sheet::Play,
    overlay: Option<u8>,
    frames: Vec<[String; 2]>,
}

fn shown(s: &Sprite) -> Shown {
    use cc_vic::sprite::dots;
    let frames = s.frames.iter().map(|f| [digits(&dots(&f.shape, s.multicolor)), digits(&dots(&f.overlay, false))]).collect();
    Shown {
        name: s.name.clone(),
        color: s.color as u8,
        multicolor: s.multicolor,
        wide: s.wide,
        tall: s.tall,
        hold: s.hold,
        play: s.play,
        overlay: s.overlay.map(|c| c as u8),
        frames,
    }
}

fn change(old: &str, new: &Sheet) -> Option<Change> {
    difference(old, &new.write())
}

fn answer(q: Question) -> Result<Value, Value> {
    let read = |t: &str| Sheet::read(t).map_err(|p| json!({ "text": p.text, "line": p.line, "column": p.column }));
    Ok(match q {
        Question::Read { text } => {
            let s = read(&text)?;
            json!({
                "background": s.background as u8,
                "multicolor0": s.multicolor0 as u8,
                "multicolor1": s.multicolor1 as u8,
                "sprites": s.sprites.iter().map(shown).collect::<Vec<_>>(),
                "stage": s.stage,
                "needed": cc_assets::stage::needed(&s),
                "crowded": cc_assets::stage::crowded(&s),
            })
        }
        Question::Edit { text, edit } => {
            let mut s = read(&text)?;
            s.edit(edit).map_err(|e| json!({ "text": e }))?;
            json!(change(&text, &s))
        }
        Question::Draw { width, dots: d, tool, points, dot } => {
            let mut p = Picture::new(width, dots(&d));
            p.draw(tool, &points, dot);
            json!(digits(&p.dots))
        }
        Question::Turn { width, dots: d, turn, wide } => {
            let mut p = Picture::new(width, dots(&d));
            p.turn(turn, wide);
            json!(digits(&p.dots))
        }
        Question::Name { text } => json!(cc_assets::to_name(&text)),
    })
}

/// `{"ok": …}` or `{"error": {"text", "line", "column"}}`.
pub fn ask(question: &[u8]) -> Vec<u8> {
    let a = serde_json::from_slice(question).map_err(|e| json!({ "text": e.to_string() })).and_then(answer);
    match a {
        Ok(v) => json!({ "ok": v }),
        Err(e) => json!({ "error": e }),
    }
    .to_string()
    .into_bytes()
}

/// Room for a question of so many bytes. The window writes it there and calls [`answer_to`].
#[unsafe(no_mangle)]
pub extern "C" fn room(bytes: usize) -> *mut u8 {
    Box::into_raw(vec![0_u8; bytes].into_boxed_slice()).cast()
}

/// Takes the question back and gives the answer: where it is in the upper half, its length in
/// the lower. The window gives it back with [`done`].
///
/// # Safety
/// `at` comes from [`room`] with the same number of bytes, and is used once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn answer_to(at: *mut u8, bytes: usize) -> u64 {
    // SAFETY: as promised above.
    let question = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, bytes)) };
    let a = ask(&question).into_boxed_slice();
    let n = a.len() as u64;
    (Box::into_raw(a).cast::<u8>() as u64) << 32 | n
}

/// # Safety
/// `at` and `bytes` come from [`answer_to`], and are used once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn done(at: *mut u8, bytes: usize) {
    // SAFETY: as promised above.
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, bytes)) });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(q: Value) -> Value {
        serde_json::from_slice(&ask(q.to_string().as_bytes())).unwrap()
    }

    #[test]
    fn questions_and_answers() {
        let empty = Sheet::default().write();
        let c = get(json!({ "ask": "edit", "text": empty, "edit": { "op": "addSprite", "at": 0, "copy": null, "name": "SHIP" } }));
        let (first, new) = (c["ok"]["first"].as_u64().unwrap() as usize, c["ok"]["text"].as_str().unwrap());
        let mut lines: Vec<&str> = empty.split_inclusive('\n').collect();
        lines.insert(first, new);
        let s = get(json!({ "ask": "read", "text": lines.concat() }));
        assert_eq!(s["ok"]["sprites"][0]["name"], "SHIP");
        assert_eq!(s["ok"]["sprites"][0]["frames"][0][0].as_str().unwrap().len(), 504);
        assert_eq!(get(json!({ "ask": "draw", "width": 3, "dots": "000", "tool": "line", "points": [[0, 0], [1, 0]], "dot": 2 })), json!({ "ok": "220" }));
        assert_eq!(get(json!({ "ask": "turn", "width": 3, "dots": "120", "turn": "right", "wide": 1 })), json!({ "ok": "012" }));
        assert_eq!(get(json!({ "ask": "read", "text": "(" }))["error"]["line"], 1);
        assert!(get(json!({ "ask": "what" }))["error"]["text"].is_string());
    }
}

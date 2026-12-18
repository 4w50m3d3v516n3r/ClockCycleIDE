//! Cargo's messages, made into ours.

use std::path::Path;

use cc_proto::{Diagnostic, Level, Place};
use serde_json::Value;

/// A line from `cargo build --message-format json`. None: nothing the person needs to see.
/// `root`: the folder that paths are seen from.
pub fn diagnostic(line: &Value, root: &Path) -> Option<Diagnostic> {
    if line["reason"] != "compiler-message" {
        return None;
    }
    let m = &line["message"];
    let text = m["message"].as_str()?;
    let level = match m["level"].as_str()? {
        l if l.starts_with("error") => Level::Error,
        "warning" => Level::Warning,
        _ => Level::Note,
    };
    // The SDK switches an option on that the compiler knows but doesn't list; and sums of
    // messages help nobody.
    let noise = (level == Level::Warning && text.contains("feature specified for `-Ctarget-feature`: `static-stack`"))
        || text.starts_with("aborting due to")
        || text.starts_with("For more information about")
        || text.starts_with("Some errors have detailed explanations")
        || (level == Level::Warning && text.ends_with("emitted"));
    if noise {
        return None;
    }
    Some(Diagnostic {
        level,
        message: text.into(),
        code: m["code"]["code"].as_str().map(String::from),
        rendered: m["rendered"].as_str().unwrap_or("").into(),
        place: place(m, root),
    })
}

/// Where the person can do something about it: an error inside of a macro of the SDK belongs
/// to the line that uses the macro.
fn place(m: &Value, root: &Path) -> Option<Place> {
    let spans = m["spans"].as_array()?;
    let mut s = spans.iter().find(|s| s["is_primary"] == true)?;
    while !s["expansion"].is_null() && !s["expansion"]["span"].is_null() {
        s = &s["expansion"]["span"];
    }
    let n = |k: &str| s[k].as_u64().and_then(|v| u32::try_from(v).ok());
    Some(Place {
        file: slashes(&root.join(s["file_name"].as_str()?).display().to_string()),
        line: n("line_start")?,
        column: n("column_start")?,
        end_line: n("line_end")?,
        end_column: n("column_end")?,
    })
}

/// As the IDE writes paths: with `/` also on Windows, where the compiler writes `src\\main.rs`.
pub fn slashes(p: &str) -> String {
    if cfg!(windows) { p.replace('\\', "/") } else { p.to_string() }
}

pub fn base64(data: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { ABC[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn message(level: &str, text: &str, spans: Value) -> Value {
        json!({"reason": "compiler-message", "message": {"level": level, "message": text, "code": {"code": "E0425"}, "rendered": "r", "spans": spans}})
    }

    fn span(file: &str, line: u32, primary: bool, expansion: Value) -> Value {
        json!({"file_name": file, "line_start": line, "line_end": line, "column_start": 5, "column_end": 9, "is_primary": primary, "expansion": expansion})
    }

    #[test]
    fn errors_have_a_place() {
        let m = message("error", "cannot find value", json!([span("src/b.rs", 1, false, Value::Null), span("src/main.rs", 7, true, Value::Null)]));
        let d = diagnostic(&m, Path::new("/p")).unwrap();
        assert_eq!((d.level, d.code.as_deref()), (Level::Error, Some("E0425")));
        assert_eq!(d.place.unwrap(), Place { file: "/p/src/main.rs".into(), line: 7, column: 5, end_line: 7, end_column: 9 });
    }

    #[test]
    fn errors_in_macros_belong_to_the_caller() {
        let inner = span("/sdk/c64/src/lib.rs", 90, true, json!({"span": span("src/main.rs", 12, false, Value::Null)}));
        assert_eq!(diagnostic(&message("error", "x", json!([inner])), Path::new("/p")).unwrap().place.unwrap().line, 12);
    }

    #[test]
    fn noise_is_left_out() {
        let d = |l, t| diagnostic(&message(l, t, json!([])), Path::new("/p"));
        assert!(d("warning", "unknown and unstable feature specified for `-Ctarget-feature`: `static-stack`").is_none());
        assert!(d("error", "aborting due to 2 previous errors").is_none());
        assert!(d("warning", "1 warning emitted").is_none());
        assert!(d("warning", "unused variable: `x`").unwrap().place.is_none());
        assert!(diagnostic(&json!({"reason": "build-finished"}), Path::new("/p")).is_none());
    }

    #[test]
    fn base_64() {
        assert_eq!(["", "f", "fo", "foo", "foob"].map(|s| base64(s.as_bytes())), ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]);
    }
}

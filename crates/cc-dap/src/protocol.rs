//! Messages: a header with the length, then JSON. And base64, which memory is sent in.

use std::io::{BufRead, Error, Result, Write};

use serde_json::Value;

/// None: the other side has closed.
pub fn read(r: &mut impl BufRead) -> Result<Option<Value>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if r.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse::<usize>().ok();
        }
    }
    let n = length.filter(|n| *n <= 64 << 20).ok_or_else(|| Error::other("a message without its length"))?;
    let mut b = vec![0; n];
    r.read_exact(&mut b)?;
    serde_json::from_slice(&b).map(Some).map_err(Error::other)
}

pub fn write(w: &mut impl Write, m: &Value) -> Result<()> {
    let b = m.to_string();
    write!(w, "Content-Length: {}\r\n\r\n{b}", b.len())?;
    w.flush()
}

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn to_base64(b: &[u8]) -> String {
    let mut t = String::new();
    for c in b.chunks(3) {
        let n = c.iter().enumerate().fold(0_u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            t.push(if i <= c.len() { LETTERS[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    t
}

pub fn from_base64(t: &str) -> Option<Vec<u8>> {
    let t = t.trim_end_matches('=').as_bytes();
    let mut v = Vec::new();
    for c in t.chunks(4) {
        let mut n = 0_u32;
        for (i, x) in c.iter().enumerate() {
            n |= (LETTERS.iter().position(|l| l == x)? as u32) << (18 - 6 * i);
        }
        // Two letters are one byte, three are two.
        v.extend_from_slice(&n.to_be_bytes()[1..c.len()]);
    }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back() {
        let m = serde_json::json!({ "seq": 1, "text": "grün\n" });
        let mut b = Vec::new();
        write(&mut b, &m).unwrap();
        write(&mut b, &Value::Null).unwrap();
        let mut r = &b[..];
        assert_eq!(read(&mut r).unwrap(), Some(m));
        assert_eq!(read(&mut r).unwrap(), Some(Value::Null));
        assert_eq!(read(&mut r).unwrap(), None);
        assert!(read(&mut &b"Content-Type: x\r\n\r\n{}"[..]).is_err());
    }

    #[test]
    fn base_64() {
        for (a, b) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg==")] {
            assert_eq!(to_base64(a.as_bytes()), b);
            assert_eq!(from_base64(b).unwrap(), a.as_bytes());
        }
        assert_eq!(from_base64("a b!"), None);
    }
}

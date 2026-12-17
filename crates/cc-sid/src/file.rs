//! SID files: PSID and RSID, versions 1 to 4. A header that says where the tune goes and how it is called, and the
//! tune itself: machine code with its music.

use crate::{Model, Video};

/// Where the data begins in version 1, and from version 2 on.
const HEADER_1: usize = 0x76;
const HEADER_2: usize = 0x7C;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidFile {
    /// RSID: it needs a real C64, with interrupts; PSID: init and play are called.
    pub rsid: bool,
    pub version: u16,
    pub load: u16,
    pub init: u16,
    /// 0: the tune sets up its own interrupt.
    pub play: u16,
    pub songs: u16,
    /// From 1.
    pub start: u16,
    /// Bit n for song n + 1 (bit 31 for all after 32): 1, the timer of CIA 1 calls play; 0, the picture does.
    pub speed: u32,
    pub name: String,
    pub author: String,
    pub released: String,
    /// Version 2 and later: 1 the player is for Compute!'s Sidplayer, 2 C64 BASIC or PlaySID's samples, clock in bits
    /// 2 and 3, the SID in 4 and 5, and the second and third SID in 6 to 9.
    pub flags: u16,
    /// Free memory for a player of the tune: its first page and how many. 0, 0: nothing known; $FF: none.
    pub start_page: u8,
    pub pages: u8,
    /// Versions 3 and 4: the second and third SID, as the middle byte of their address ($42 is $D420). 0: none.
    pub second_sid: u8,
    pub third_sid: u8,
    /// The tune, without the load address.
    pub data: Vec<u8>,
}

/// Text in the header: ISO 8859-1, up to 32 bytes, ending with 0 if shorter.
fn text(bytes: &[u8]) -> String {
    bytes.iter().take_while(|&&b| b != 0).map(|&b| b as char).collect()
}

fn put_text(out: &mut Vec<u8>, s: &str) {
    let mut b: Vec<u8> = s.chars().map(|c| if (c as u32) < 256 { c as u8 } else { b'?' }).take(32).collect();
    b.resize(32, 0);
    out.extend(b);
}

impl SidFile {
    pub fn read(bytes: &[u8]) -> Result<SidFile, String> {
        if bytes.len() < HEADER_1 + 2 {
            return Err(cc_lang::t!("this is too short for a SID file"));
        }
        let rsid = match &bytes[0..4] {
            b"PSID" => false,
            b"RSID" => true,
            _ => return Err(cc_lang::t!("this isn't a SID file: it doesn't begin with PSID or RSID")),
        };
        let word = |at: usize| u16::from_be_bytes([bytes[at], bytes[at + 1]]);
        let version = word(4);
        if !(1..=4).contains(&version) || (rsid && version == 1) {
            return Err(cc_lang::t!("version {version} of SID files is unknown"));
        }
        let offset = word(6) as usize;
        if offset != HEADER_1 && offset != HEADER_2 || offset > bytes.len() {
            return Err(cc_lang::t!("the header's length, {offset}, is wrong"));
        }
        let mut load = word(8);
        let mut data = &bytes[offset..];
        if load == 0 {
            if data.len() < 2 {
                return Err(cc_lang::t!("the tune is missing"));
            }
            load = u16::from_le_bytes([data[0], data[1]]);
            data = &data[2..];
        } else if rsid {
            return Err(cc_lang::t!("an RSID file must have its load address in the data"));
        }
        if data.is_empty() || load as usize + data.len() > 0x10000 {
            return Err(cc_lang::t!("the tune doesn't fit into the C64's memory"));
        }
        let init = match word(10) {
            0 => load,
            a => a,
        };
        let songs = word(14);
        if songs == 0 || songs > 256 {
            return Err(cc_lang::t!("{songs} songs: a SID file has 1 to 256"));
        }
        let start = word(16).clamp(1, songs);
        let speed = u32::from_be_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]);
        let v2 = offset == HEADER_2;
        let byte = |at: usize| if v2 { bytes[at] } else { 0 };
        Ok(SidFile {
            rsid,
            version,
            load,
            init,
            play: word(12),
            songs,
            start,
            speed,
            name: text(&bytes[22..54]),
            author: text(&bytes[54..86]),
            released: text(&bytes[86..118]),
            flags: if v2 { word(0x76) } else { 0 },
            start_page: byte(0x78),
            pages: byte(0x79),
            second_sid: if version >= 3 { byte(0x7A) } else { 0 },
            third_sid: if version >= 4 { byte(0x7B) } else { 0 },
            data: data.to_vec(),
        })
    }

    /// The file: version 2 (with a second or third SID 3 or 4), as "PSID v2NG" describes it, with the load address in
    /// the data.
    pub fn write(&self) -> Vec<u8> {
        let version = if self.third_sid != 0 {
            4
        } else if self.second_sid != 0 {
            3
        } else {
            self.version.max(2)
        };
        let mut out = Vec::with_capacity(HEADER_2 + 2 + self.data.len());
        out.extend(if self.rsid { b"RSID" } else { b"PSID" });
        for w in [version, HEADER_2 as u16, 0, if self.rsid { 0 } else { self.init }, self.play, self.songs, self.start] {
            out.extend(w.to_be_bytes());
        }
        out.extend(self.speed.to_be_bytes());
        put_text(&mut out, &self.name);
        put_text(&mut out, &self.author);
        put_text(&mut out, &self.released);
        out.extend(self.flags.to_be_bytes());
        out.extend([self.start_page, self.pages, self.second_sid, self.third_sid]);
        out.extend(self.load.to_le_bytes());
        out.extend(&self.data);
        out
    }

    /// The C64 it was made for, if the file says.
    pub fn video(&self) -> Option<Video> {
        match self.flags >> 2 & 3 {
            1 => Some(Video::Pal),
            2 => Some(Video::Ntsc),
            _ => None,
        }
    }

    pub fn model(&self) -> Option<Model> {
        match self.flags >> 4 & 3 {
            1 => Some(Model::Mos6581),
            2 => Some(Model::Mos8580),
            _ => None,
        }
    }

    /// Needs C64 BASIC (RSID), which isn't here.
    pub fn basic(&self) -> bool {
        self.rsid && self.flags & 2 != 0
    }

    /// For Compute!'s Sidplayer: data, not a program.
    pub fn mus(&self) -> bool {
        self.flags & 1 != 0
    }

    /// The timer of CIA 1 sets the speed of song `song` (from 1).
    pub fn timer(&self, song: u16) -> bool {
        self.rsid || self.speed >> (song.clamp(1, 32) - 1) & 1 != 0
    }

    /// The flags for a clock and a SID.
    pub fn flags_for(video: Video, model: Model) -> u16 {
        let clock = match video {
            Video::Pal => 1,
            Video::Ntsc => 2,
        };
        let chip = match model {
            Model::Mos6581 => 1,
            Model::Mos8580 => 2,
        };
        clock << 2 | chip << 4
    }

    /// The end of the tune in memory, after its last byte.
    pub fn end(&self) -> u32 {
        self.load as u32 + self.data.len() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> SidFile {
        SidFile {
            rsid: false,
            version: 2,
            load: 0x1000,
            init: 0x1000,
            play: 0x1003,
            songs: 3,
            start: 2,
            speed: 0b100,
            name: "Über".into(),
            author: "Somebody".into(),
            released: "2026 Nobody".into(),
            flags: SidFile::flags_for(Video::Pal, Model::Mos8580),
            start_page: 0x04,
            pages: 0x0C,
            second_sid: 0,
            third_sid: 0,
            data: vec![0x4C, 0x00, 0x10, 0x60],
        }
    }

    #[test]
    fn there_and_back() {
        let f = sample();
        let bytes = f.write();
        assert_eq!(&bytes[0..8], b"PSID\x00\x02\x00\x7C");
        assert_eq!(bytes.len(), 0x7C + 2 + 4);
        assert_eq!(bytes[22], 0xDC, "ISO 8859-1");
        let back = SidFile::read(&bytes).unwrap();
        assert_eq!(back, f);
        assert_eq!((back.video(), back.model(), back.timer(1), back.timer(3)), (Some(Video::Pal), Some(Model::Mos8580), false, true));
    }

    #[test]
    fn versions_and_mistakes() {
        let mut v1 = sample().write();
        v1[5] = 1;
        v1[7] = 0x76;
        v1.drain(0x76..0x7C);
        let f = SidFile::read(&v1).unwrap();
        assert_eq!((f.version, f.flags, f.data.len()), (1, 0, 4));
        assert!(SidFile::read(b"MUS!").is_err());
        let mut no_songs = sample().write();
        no_songs[15] = 0;
        assert!(SidFile::read(&no_songs).unwrap_err().contains("songs"));
        let mut too_long = sample();
        too_long.load = 0xFFFE;
        assert!(SidFile::read(&too_long.write()).unwrap_err().contains("fit"));
    }
}

//! Stage scheduler `data/stage/<id>/scr/<id>_00.sdl` — which scenery models the game draws.
//!
//! Header: `"SDL\0"`, u16 version 0x17, u16 entry count @6, u32 string table @0x14; 28-byte
//! entries from 0x18: `u16 kind, u16, u32 parent, u32 name (strtab off), u32 class hash, u32 keys,
//! u32 frames off, u32 values off`. kind 2 = object (class `uScrModel` 0x54A9C99C), followed by
//! its tracks: `mpModel` (value = strtab off of `u32 rModel hash` + path), `mDrawMode`, `mLightGroup`.
//!
//! `mDrawMode` bit 0 = draw. Every scenery model the game keeps hidden has it clear: s1200
//! `ustanak` (4, the closed doors / roof panels), s0101 `kagemodel` (8) and `env` (0x10), s1201
//! `env` (0x812) and `shadowcast` (0x200), s1202 `kanban_env` (0x10). See docs/STAGE_SCHEDULE.md.

use std::collections::HashMap;

pub const USCRMODEL: u32 = 0x54A9_C99C;

/// Model file stem (`s1200_ustanak`) → frame-0 `mDrawMode` for every `uScrModel` in the schedule.
pub fn draw_modes(d: &[u8]) -> HashMap<String, u32> {
    let u16_at = |o: usize| d.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let u32_at = |o: usize| d.get(o..o + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    let mut out = HashMap::new();
    if d.get(..4) != Some(b"SDL\0") {
        return out;
    }
    let (Some(n), Some(st)) = (u16_at(6), u32_at(0x14)) else { return out };
    let st = st as usize;
    let s = |o: u32| {
        let a = st + o as usize;
        let e = d.get(a..)?.iter().position(|&c| c == 0)?;
        Some(&d[a..a + e])
    };
    let (mut model, mut mode) = (None::<String>, None::<u32>);
    let mut flush = |model: &mut Option<String>, mode: &mut Option<u32>| {
        if let (Some(m), Some(v)) = (model.take(), mode.take()) {
            out.insert(m, v);
        }
        *model = None;
        *mode = None;
    };
    for i in 0..n as usize {
        let o = 0x18 + i * 28;
        let (Some(kind), Some(name), Some(class), Some(vo)) = (u16_at(o), u32_at(o + 8), u32_at(o + 12), u32_at(o + 24)) else { break };
        if kind == 2 {
            flush(&mut model, &mut mode);
            if class != USCRMODEL {
                continue;
            }
        }
        match s(name) {
            Some(b"mpModel") => {
                // value → strtab string `u32 rModel hash` + `data\stage\...\<stem>`
                model = u32_at(vo as usize)
                    .and_then(|v| s(v))
                    .and_then(|p| p.get(4..))
                    .and_then(|p| p.rsplit(|&c| c == b'\\').next())
                    .map(|b| String::from_utf8_lossy(b).into_owned())
                    .filter(|m| !m.is_empty());
            }
            Some(b"mDrawMode") => mode = u32_at(vo as usize),
            _ => {}
        }
    }
    flush(&mut model, &mut mode);
    out
}

/// `mDrawMode` bit 0: the model is rendered.
pub fn is_drawn(mode: u32) -> bool {
    mode & 1 != 0
}

#[cfg(test)]
mod tests {
    #[test]
    fn s1200_schedule_hides_ustanak() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets/s1200Scr/data/stage/s1200/scr/s1200_00.sdl");
        let Ok(d) = std::fs::read(p) else { return };
        let m = super::draw_modes(&d);
        assert_eq!(m.len(), 25);
        assert_eq!(m["s1200_ustanak"], 4);
        assert_eq!(m["s1200_train2GL"], 5);
        assert_eq!(m.values().filter(|&&v| !super::is_drawn(v)).count(), 1);
    }
}

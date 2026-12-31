//! MT Framework `.lmt` animation parser (RE6 PC, version 67, little-endian).
//!
//! An LMT holds many animation *blocks* (one per move/emote). Each block is a set of per-bone
//! *tracks*; each track is a stream of keyframes in one of several quantized encodings, selected by
//! a `buffer_type`. This module only PARSES into plain decoded keyframes (quaternion rotations /
//! vec3 positions-scales); mapping them onto the skeleton rig lives in the viewer / bevy_bridge.
//!
//! Ported from the MT Framework Blender importer `lmt_format.py` (itself a port of the MaxScript
//! "MT Framework (LMT, MOD).ms"). Scope is deliberately RE6-PC: **version 67, 32-bit, little-endian
//! only**, and the buffer types that occur in RE6 PC (1-7, 9, 11-15 — the full set across all 5482 LMTs in
//! the game, `examples/probe_all_lmts.rs`). The big-endian path, 64-bit pointers, `ver>90` header variants, and the legacy
//! `ver<=55` decoders (polar/quadratic/quat3) are intentionally omitted (YAGNI) — `Track::decode`
//! returns `None` for any unhandled buffer type rather than guessing.
//!
//! Layout (LE):
//! ```text
//! LMTHeader:   magic 'LMT\0' u32 (0x00544D4C) | version u16 | num_blocks u16 | ptr[num_blocks] u32
//!              (each ptr is an absolute file offset to a block header; 0 = empty slot, skipped)
//! BlockHeader: tracks_offset u32 | bone_count u32 | frame_count u32 | loop_frame i32
//! TrackDef (36 B): buffer_type u8 | usage u8 | joint_type u8 | bone_id u8 | weight f32 |
//!              buffer_size u32 | buffer_offset u32 | reference f32[4] | bounds_offset u32
//! Bounds (32 B @ bounds_offset): addin f32[4] | offset f32[4]   (maps a normalized value to range)
//! ```

use crate::{f32_le, u16_le, u32_le};

const LMT_MAGIC_LE: u32 = 0x0054_4D4C; // "LMT\0" little-endian
const TRACK_DEF_SIZE: usize = 36;

/// Decoded keyframe value. Type follows *usage*, not the encoding: rotation tracks (usage 0/3) hold
/// a quaternion `[w, x, y, z]`; position/scale tracks (usage 1/2/4) hold a `[x, y, z]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrackValue {
    /// Quaternion `[w, x, y, z]`.
    Quat([f32; 4]),
    /// Vector3 `[x, y, z]` (position or scale).
    Vec3([f32; 3]),
}

/// One keyframe: its absolute frame time within the block and the decoded value.
#[derive(Debug, Clone, Copy)]
pub struct KeyFrame {
    pub time: u32,
    pub value: TrackValue,
}

/// `addin`/`offset` point4 used to de-quantize a normalized value back into its real range.
#[derive(Debug, Clone, Copy)]
struct Bounds {
    addin: [f32; 4],
    offset: [f32; 4],
}

impl Bounds {
    fn read(d: &[u8], off: usize) -> Bounds {
        let f = |i: usize| f32_le(d, off + i * 4);
        Bounds {
            addin: [f(0), f(1), f(2), f(3)],
            offset: [f(4), f(5), f(6), f(7)],
        }
    }
    /// Map a normalized vec3 into range: `offset[i] + frac[i]*addin[i]`.
    fn lerp3(&self, frac: [f32; 3]) -> [f32; 3] {
        [
            self.offset[0] + frac[0] * self.addin[0],
            self.offset[1] + frac[1] * self.addin[1],
            self.offset[2] + frac[2] * self.addin[2],
        ]
    }
    /// Map a normalized quaternion `[w,x,y,z]` into range (component-wise offset + q*addin).
    fn lerpq(&self, q: [f32; 4]) -> [f32; 4] {
        [
            self.offset[3] + q[0] * self.addin[3], // w
            self.offset[0] + q[1] * self.addin[0], // x
            self.offset[1] + q[2] * self.addin[1], // y
            self.offset[2] + q[3] * self.addin[2], // z
        ]
    }
}

/// One bone's animation track within a block.
#[derive(Debug, Clone)]
pub struct Track {
    /// LMT bone id (resolve to a skeleton bone via the model's remap table, or directly).
    pub bone_id: u8,
    /// 0/3 = rotation (quaternion), 1 = local position, 4 = world/root position, 2 = scale.
    pub usage: u8,
    /// Quantization encoding selector.
    pub buffer_type: u8,
    /// TrackDef byte 2 (MT Framework "joint type").
    pub joint_type: u8,
    pub weight: f32,
    /// Fallback single-pose value used when the track has no keyframe buffer.
    pub reference: [f32; 4],
    pub frames: Vec<KeyFrame>,
}

impl Track {
    /// Sample this track at (possibly fractional) frame time `t`.
    ///
    /// Native: the key-list evaluator `FUN_01213fa0` (dispatched per buffer type by the record
    /// table at `0x017adbe8` = `[keyStride, timeFn, evalFn]`) takes **only the two bracketing keys**
    /// — `FUN_012161a0` (buffer type 14, quaternion) is a plain nlerp with a hemisphere flip,
    /// `FUN_01214440` (type 4, vec3) a plain 1/65536-scaled linear lerp — and the motion blend node
    /// `FUN_00fad1c0` renormalizes the accumulated quaternion after mixing. There are no tangents,
    /// no squad, no Catmull-Rom anywhere in the native sampler: the curve is C0 per segment, so a
    /// key whose neighbour spacing differs produces a *velocity step*, exactly as retail does.
    /// (The earlier Catmull-Rom/squad here over-smoothed and overshot keys the game never overshoots.)
    /// Clamps outside the keyed range. Returns `None` only for an empty track (never happens: the
    /// parser always leaves a fallback key).
    pub fn sample(&self, t: f32) -> Option<TrackValue> {
        let f = &self.frames;
        let first = f.first()?;
        if t <= first.time as f32 || f.len() == 1 {
            return Some(first.value);
        }
        let last = f.last().unwrap();
        if t >= last.time as f32 {
            return Some(last.value);
        }
        // Bracketing pair [a, b] with a.time <= t < b.time — the only two keys native reads.
        let hi = f.iter().position(|k| k.time as f32 > t).unwrap();
        let (a, b) = (&f[hi - 1], &f[hi]);
        let span = (b.time - a.time) as f32;
        let u = if span > 0.0 { (t - a.time as f32) / span } else { 0.0 };
        Some(match (a.value, b.value) {
            (TrackValue::Vec3(pa), TrackValue::Vec3(pb)) => TrackValue::Vec3([
                lerp(pa[0], pb[0], u),
                lerp(pa[1], pb[1], u),
                lerp(pa[2], pb[2], u),
            ]),
            (TrackValue::Quat(qa), TrackValue::Quat(qb)) => TrackValue::Quat(nlerp(qa, qb, u)),
            // Mixed types never occur within one track (usage fixes the type); hold `a`.
            _ => a.value,
        })
    }
}

fn lerp(a: f32, b: f32, u: f32) -> f32 {
    a + (b - a) * u
}

/// nlerp of two `[w,x,y,z]` quats along the short arc.
fn nlerp(a: [f32; 4], mut b: [f32; 4], u: f32) -> [f32; 4] {
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if dot < 0.0 {
        b = [-b[0], -b[1], -b[2], -b[3]];
    }
    let mut q = [lerp(a[0], b[0], u), lerp(a[1], b[1], u), lerp(a[2], b[2], u), lerp(a[3], b[3], u)];
    let mag = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if mag > 1e-8 {
        for c in &mut q {
            *c /= mag;
        }
    }
    q
}

/// One animation (move/emote): a bank of per-bone tracks over `frame_count` frames.
#[derive(Debug, Clone)]
pub struct AnimBlock {
    /// 0-based index into the header offset table (the animation's id).
    pub id: usize,
    pub bone_count: u32,
    pub frame_count: u32,
    /// Frame to loop back to, or `-1` for a one-shot animation.
    pub loop_frame: i32,
    pub tracks: Vec<Track>,
    /// Camera requests of this block (event collection 2 bits 0/1), if any.
    pub camera: Option<CameraEvents>,
    /// [`Lmt::clip`]: camera requests of the merged odd upper sibling (native layer 2).
    pub upper_camera: Option<CameraEvents>,
    /// Event collection 0 as `(end_frame_exclusive, bits)` runs (native `FUN_005e17d0(bit, 0, layer)`
    /// on layer 0): e.g. bit 30 → `player+0x4e68` bit 29 window, bit 31 = action cancel event.
    pub events0: Vec<(u32, u32)>,
}

/// LMT event collection 2, bits 0/1: player camera entry numbers (`mCameraList` index).
/// `BlockHeader+0x34` → 4 collections × 0x48 B (`u16 remap[32]`, `u32 count`, `u32 offset` →
/// `count × {u32 bits, u32 duration}` run-length). Native `FUN_00acb4d0` requests `remap[0]` while
/// bit 0 is set, else `remap[1]` while bit 1 is set (`FUN_00611d40`). Verified: slide BhA 200 → 32.
#[derive(Debug, Clone, PartialEq)]
pub struct CameraEvents {
    pub remap: [u16; 2],
    /// `(end_frame_exclusive, bits & 3)` runs in frame order.
    pub runs: Vec<(u32, u8)>,
}

/// Collection-0 runs of the block at `block` (see [`AnimBlock::events0`]).
fn parse_events0(d: &[u8], block: usize) -> Vec<(u32, u32)> {
    let ep = u32_le(d, block + 0x34) as usize;
    if ep == 0 || ep + 0x48 > d.len() {
        return Vec::new();
    }
    let (count, off) = (u32_le(d, ep + 0x40) as usize, u32_le(d, ep + 0x44) as usize);
    if off + count * 8 > d.len() {
        return Vec::new();
    }
    let mut end = 0;
    (0..count)
        .map(|r| {
            end += u32_le(d, off + r * 8 + 4);
            (end, u32_le(d, off + r * 8))
        })
        .collect()
}

impl AnimBlock {
    /// Collection-0 bits at `frame` (past the last run the final run holds).
    pub fn events0_at(&self, frame: f32) -> u32 {
        self.events0.iter().find(|r| frame < r.0 as f32).or(self.events0.last()).map_or(0, |r| r.1)
    }
}

impl CameraEvents {
    fn parse(d: &[u8], block: usize) -> Option<CameraEvents> {
        let ep = u32_le(d, block + 0x34) as usize;
        let c = ep.checked_add(2 * 0x48)?;
        if ep == 0 || c + 0x48 > d.len() {
            return None;
        }
        let (count, off) = (u32_le(d, c + 0x40) as usize, u32_le(d, c + 0x44) as usize);
        if off + count * 8 > d.len() {
            return None;
        }
        let mut end = 0;
        let runs: Vec<(u32, u8)> = (0..count)
            .map(|r| {
                end += u32_le(d, off + r * 8 + 4);
                (end, (u32_le(d, off + r * 8) & 3) as u8)
            })
            .collect();
        runs.iter()
            .any(|r| r.1 != 0)
            .then(|| CameraEvents { remap: [u16_le(d, c), u16_le(d, c + 2)], runs })
    }

    /// Camera entry requested at `frame` (bit 0 wins over bit 1), `None` when neither bit is set.
    /// Past the last run the final run holds.
    pub fn entry_at(&self, frame: f32) -> Option<u16> {
        let bits = self.runs.iter().find(|r| frame < r.0 as f32).or(self.runs.last())?.1;
        if bits & 1 != 0 {
            Some(self.remap[0])
        } else if bits & 2 != 0 {
            Some(self.remap[1])
        } else {
            None
        }
    }
}

impl AnimBlock {
    /// Map an unbounded playback time (frames) onto this clip's timeline, honoring `loop_frame`.
    ///
    /// The last key sits at `frame_count - 1` on every block (`examples/probe_loop.rs`), so that is
    /// the end of the timeline. If `looping` is set, time past the end wraps into the loop region
    /// `[loop_frame, end)`: the intro `[0, loop_frame)` plays once, then the tail repeats. FaA:
    /// the pose at `loop_frame` matches the last frame (id 4 loops at 103 with a 4.5° seam vs 14.2°
    /// to frame 0). A one-shot (`loop_frame == -1`, every PeA block, 23-135° seams) wraps to 0 when
    /// `looping` is forced on. Otherwise it holds the last frame. Negative time clamps to 0.
    pub fn play_time(&self, t: f32, looping: bool) -> f32 {
        let end = self.frame_count.saturating_sub(1) as f32;
        if t <= end {
            return t.max(0.0);
        }
        if !looping || end <= 0.0 {
            return end;
        }
        let start = if self.loop_frame >= 0 && (self.loop_frame as f32) < end { self.loop_frame as f32 } else { 0.0 };
        start + (t - start).rem_euclid(end - start)
    }
}

/// LMT type hash in `.arc` entry tables (`re6_type_map.cfg`: `76820D81 .lmt rMotionList`).
pub const LMT_TYPE_HASH: u32 = 0x7682_0D81;

/// Every LMT bank in `path`: a loose `.lmt` file, or every LMT entry of a `.arc` (read in memory).
/// Returns `(short name, parse result)`. The name is the file stem or the entry's last path segment,
/// e.g. `pl0000AcA`. `Err` only if the file itself can't be read or isn't an archive.
pub fn load_banks(path: &std::path::Path) -> Result<Vec<(String, Result<Lmt, String>)>, String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    if path.extension().is_some_and(|x| x == "arc") {
        let arc = crate::Arc::parse(&data).map_err(|e| e.to_string())?;
        Ok(arc
            .entries
            .iter()
            .filter(|e| e.type_hash.0 == LMT_TYPE_HASH)
            .map(|e| {
                let name = e.name.rsplit(['\\', '/']).next().unwrap_or(&e.name).to_string();
                let lmt = arc.read_entry(e).map_err(|e| e.to_string()).and_then(|b| Lmt::parse(&b).map_err(|e| e.to_string()));
                (name, lmt)
            })
            .collect())
    } else {
        let name = path.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
        Ok(vec![(name, Lmt::parse(&data).map_err(|e| e.to_string()))])
    }
}

/// A parsed LMT file: every non-empty animation block, in offset-table order.
#[derive(Debug, Clone)]
pub struct Lmt {
    pub version: u16,
    pub blocks: Vec<AnimBlock>,
}

#[derive(Debug)]
pub enum LmtError {
    BadMagic(u32),
    Truncated { need: usize, have: usize },
}

impl std::fmt::Display for LmtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LmtError::BadMagic(m) => write!(f, "bad LMT magic: {m:#x} (expected {LMT_MAGIC_LE:#x})"),
            LmtError::Truncated { need, have } => {
                write!(f, "truncated LMT: need {need} bytes, have {have}")
            }
        }
    }
}
impl std::error::Error for LmtError {}

impl Lmt {
    /// Parse an in-memory LMT image (RE6-PC: version 67, 32-bit, little-endian).
    pub fn parse(d: &[u8]) -> Result<Lmt, LmtError> {
        if d.len() < 8 {
            return Err(LmtError::Truncated { need: 8, have: d.len() });
        }
        let magic = u32_le(d, 0);
        if magic != LMT_MAGIC_LE {
            return Err(LmtError::BadMagic(magic));
        }
        let version = u16_le(d, 4);
        let num_blocks = u16_le(d, 6) as usize;
        // ver>90 inserts an extra pointer before the table; RE6 is ver 67 so the table starts at 8.
        let table = 8;
        let end = table + num_blocks * 4;
        if d.len() < end {
            return Err(LmtError::Truncated { need: end, have: d.len() });
        }

        let mut blocks = Vec::new();
        for i in 0..num_blocks {
            let off = u32_le(d, table + i * 4) as usize;
            if off == 0 || off + 16 > d.len() {
                continue; // empty slot
            }
            if let Some(block) = parse_block(d, i, off) {
                blocks.push(block);
            }
        }
        Ok(Lmt { version, blocks })
    }
}

impl Lmt {
    /// The full-body clip containing `blocks[i]`: that block's tracks merged with its **layer
    /// sibling**. RE6 splits each motion into two adjacent slots that must play together: the even
    /// slot holds the lower body (root id 255, pelvis 15, legs 16-23; 12 tracks) and the odd slot
    /// `id ^ 1` the upper body (spine 1-4, shoulders/arms 5-14; 20-26 tracks), with identical
    /// `frame_count` and disjoint bone sets (`examples/probe_blocks.rs`: 56/57, 68/69, 156/157 ...
    /// on pl0000PeA). Playing one slot alone leaves the other half frozen at bind — the "upper
    /// body stuck in T-pose" bug. Merges only when the sibling exists with the same frame count and
    /// no shared (bone_id, usage) track; otherwise returns the block unchanged.
    /// Indices of every playable clip: non-empty blocks, minus odd upper-body layers that
    /// [`Lmt::clip`] already merges into their even partner. Feed each to `clip()`.
    pub fn clip_starts(&self) -> Vec<usize> {
        let merged = |b: &AnimBlock| {
            b.id & 1 == 1
                && self.blocks.iter().any(|s| s.id == b.id ^ 1 && s.frame_count == b.frame_count && !s.tracks.is_empty())
        };
        (0..self.blocks.len()).filter(|&i| !self.blocks[i].tracks.is_empty() && !merged(&self.blocks[i])).collect()
    }

    pub fn clip(&self, i: usize) -> Option<AnimBlock> {
        let b = self.blocks.get(i)?;
        let mut out = b.clone();
        let keys = |blk: &AnimBlock| blk.tracks.iter().map(|t| (t.bone_id, t.usage)).collect::<Vec<_>>();
        if let Some(sib) = self.blocks.iter().find(|s| s.id == b.id ^ 1 && s.frame_count == b.frame_count) {
            let mine = keys(b);
            if keys(sib).iter().all(|k| !mine.contains(k)) {
                out.tracks.extend(sib.tracks.iter().cloned());
                out.upper_camera = sib.camera.clone();
                out.bone_count += sib.bone_count;
            }
        }
        Some(out)
    }
}

fn parse_block(d: &[u8], id: usize, off: usize) -> Option<AnimBlock> {
    let tracks_off = u32_le(d, off) as usize;
    let bone_count = u32_le(d, off + 4);
    let frame_count = u32_le(d, off + 8);
    let loop_frame = i32::from_le_bytes([d[off + 12], d[off + 13], d[off + 14], d[off + 15]]);

    let mut tracks = Vec::with_capacity(bone_count as usize);
    for b in 0..bone_count as usize {
        let p = tracks_off + b * TRACK_DEF_SIZE;
        if p + TRACK_DEF_SIZE > d.len() {
            break;
        }
        tracks.push(parse_track(d, p));
    }
    let camera = CameraEvents::parse(d, off);
    let events0 = parse_events0(d, off);
    Some(AnimBlock { id, bone_count, frame_count, loop_frame, tracks, camera, upper_camera: None, events0 })
}

fn parse_track(d: &[u8], p: usize) -> Track {
    let buffer_type = d[p];
    let usage = d[p + 1];
    let joint_type = d[p + 2];
    let bone_id = d[p + 3];
    let weight = f32_le(d, p + 4);
    let buffer_size = u32_le(d, p + 8) as usize;
    let buffer_offset = u32_le(d, p + 12) as usize;
    let reference = [f32_le(d, p + 16), f32_le(d, p + 20), f32_le(d, p + 24), f32_le(d, p + 28)];
    let bounds_offset = u32_le(d, p + 32) as usize;

    let bounds = (bounds_offset > 0 && bounds_offset + 32 <= d.len())
        .then(|| Bounds::read(d, bounds_offset));

    let frames = if buffer_size > 0 && buffer_offset + buffer_size <= d.len() {
        decode_buffer(d, buffer_offset, buffer_size, buffer_type, usage, bounds.as_ref())
    } else {
        // No buffer: a single reference-frame key held for the whole animation.
        let value = if usage == 0 || usage == 3 {
            TrackValue::Quat([reference[3], reference[0], reference[1], reference[2]])
        } else {
            TrackValue::Vec3([reference[0], reference[1], reference[2]])
        };
        vec![KeyFrame { time: 0, value }]
    };

    Track { bone_id, usage, buffer_type, joint_type, weight, reference, frames }
}

/// Walk a track's keyframe buffer, decoding one key at a time and accumulating frame times.
fn decode_buffer(
    d: &[u8],
    start: usize,
    size: usize,
    buffer_type: u8,
    _usage: u8,
    bounds: Option<&Bounds>,
) -> Vec<KeyFrame> {
    let buf_end = start + size;
    let mut frames = Vec::new();
    let mut cur = start;
    let mut cur_frame = 0u32;
    let mut cur_size = 0usize;
    while cur_size < size {
        let Some((value, relframe, consumed)) =
            decode_one(d, cur, buf_end, buffer_type, bounds)
        else {
            break;
        };
        frames.push(KeyFrame { time: cur_frame, value });
        cur_frame += relframe;
        cur += consumed;
        cur_size += consumed;
    }
    frames
}

/// Decode a single keyframe. Returns `(value, relframe, bytes_consumed)`, or `None` for an
/// unhandled buffer type. `relframe` is the number of frames until the next key.
fn decode_one(
    d: &[u8],
    o: usize,
    buf_end: usize,
    buffer_type: u8,
    bounds: Option<&Bounds>,
) -> Option<(TrackValue, u32, usize)> {
    match buffer_type {
        // Uncompressed vec3, one frame per key.
        1 => Some((TrackValue::Vec3([f32_le(d, o), f32_le(d, o + 4), f32_le(d, o + 8)]), 1, 12)),
        // Vec3 with optional trailing relframe when another key still fits in the buffer.
        // Type 3 (LinearVector3, f32[3] + u32 relframe, 16 B; 0.4% of tracks game-wide, all usage 1,
        // e.g. cutscene/menu positions) shares the layout (`examples/probe_all_lmts.rs`).
        2 | 3 | 9 => {
            let v = TrackValue::Vec3([f32_le(d, o), f32_le(d, o + 4), f32_le(d, o + 8)]);
            if o + 12 < buf_end {
                Some((v, u32_le(d, o + 12), 16))
            } else {
                Some((v, 0, 12))
            }
        }
        // Quatized16Vec3: three u16/65535 normalized, bounds-expanded, + u16 relframe.
        4 => {
            let n = |i: usize| u16_le(d, o + i * 2) as f32 / 65535.0;
            let v = [n(0), n(1), n(2)];
            let relframe = u16_le(d, o + 6) as u32;
            let v = bounds.map_or(v, |b| b.lerp3(v));
            Some((TrackValue::Vec3(v), relframe, 8))
        }
        // Quatized8Vec3: three u8*(1/255) normalized, bounds-expanded, + u8 relframe.
        5 => {
            let n = |i: usize| d[o + i] as f32 * 0.003_921_568_6;
            let v = [n(0), n(1), n(2)];
            let relframe = d[o + 3] as u32;
            let v = bounds.map_or(v, |b| b.lerp3(v));
            Some((TrackValue::Vec3(v), relframe, 4))
        }
        // QuatFrame v14: four signed 14-bit components across two u32, 8-bit relframe (face rigs).
        6 => Some(decode_quat14(d, o)),
        // Quatized32Quat: four 7-bit components in a u32, 4-bit relframe, bounds-expanded.
        7 => Some(decode_quatized7(d, o, bounds)),
        // Axis+W quaternions: one packed axis + w in 14 bits each, 4-bit relframe.
        11 => Some(decode_axis_w_quat(d, o, bounds, Axis::X)),
        12 => Some(decode_axis_w_quat(d, o, bounds, Axis::Y)),
        13 => Some(decode_axis_w_quat(d, o, bounds, Axis::Z)),
        // Quatized11Quat: 11 bits per component across 3 u16, 4-bit relframe.
        14 => Some(decode_quatized11(d, o, bounds)),
        // Quatized9Quat: 9 bits per component across 5 bytes, 4-bit relframe.
        15 => Some(decode_quatized9(d, o, bounds)),
        _ => None,
    }
}

enum Axis {
    X,
    Y,
    Z,
}

/// XW/YW/ZW quaternion (buffer types 11/12/13): the chosen axis + W are packed in 14 bits each in a
/// u32, with a 4-bit relframe in the top nibble. All files seen here carry bounds, so we take the
/// bounds branch (component * 0.000061039 then `lerpq`); the other two axes stay 0.
fn decode_axis_w_quat(d: &[u8], o: usize, bounds: Option<&Bounds>, axis: Axis) -> (TrackValue, u32, usize) {
    const BITMASK: u32 = 0x3FFF;
    let iv = u32_le(d, o);
    let axis_raw = iv & BITMASK;
    let w_raw = (iv & (BITMASK << 14)) >> 14;
    let relframe = (iv & 0xF000_0000) >> 28;

    let mut q = [0.0f32; 4]; // w,x,y,z
    match bounds {
        Some(b) => {
            let a = axis_raw as f32 * 0.000_061_039;
            q[0] = w_raw as f32 * 0.000_061_039;
            match axis {
                Axis::X => q[1] = a,
                Axis::Y => q[2] = a,
                Axis::Z => q[3] = a,
            }
            q = b.lerpq(q);
        }
        None => {
            q[0] = w_raw as f32 * 0.000_244_141;
            let mut a = axis_raw as f32;
            if a > BITMASK as f32 * 0.5 {
                a = -(BITMASK as f32 - a);
            }
            let a = a * 0.000_122_085;
            match axis {
                Axis::X => q[1] = a,
                Axis::Y => q[2] = a,
                Axis::Z => q[3] = a,
            }
        }
    }
    (TrackValue::Quat(q), relframe, 4)
}

/// QuatFrame v14 (buffer type 6, `ver > 50`): w, z, y, x as signed (centred) 14-bit ints across
/// two LE u32 — y straddles the words (4 low bits in iv1, 10 high bits in iv2) — and an 8-bit
/// relframe in iv2's top byte. Scale 0.000244156 (`lmt_format.py` `LMTQuatFramev14`).
fn decode_quat14(d: &[u8], o: usize) -> (TrackValue, u32, usize) {
    const BM: u32 = 0x3FFF;
    let (iv1, iv2) = (u32_le(d, o), u32_le(d, o + 4));
    let w = iv1 & BM;
    let z = (iv1 >> 14) & BM;
    let y = (iv1 >> 28) | ((iv2 & (BM >> 4)) << 4);
    let x = (iv2 >> 10) & BM;
    let relframe = iv2 >> 24;
    let f = |v: u32| {
        let v = v as f32;
        (if v > BM as f32 * 0.5 { -(BM as f32 - v) } else { v }) * 0.000_244_156
    };
    (TrackValue::Quat([f(w), f(x), f(y), f(z)]), relframe, 8)
}

/// Quatized32Quat (buffer type 7): w, z, y, x as 7-bit values in one u32 (`(v - 8) / 112`),
/// 4-bit relframe in the top nibble, then bounds-expanded (`LMTQuatized32Quat`).
fn decode_quatized7(d: &[u8], o: usize, bounds: Option<&Bounds>) -> (TrackValue, u32, usize) {
    let iv = u32_le(d, o);
    let c = |sh: u32| (((iv >> sh) & 0x7F) as f32 - 8.0) * 0.008_928_571_8;
    let q = [c(0), c(21), c(14), c(7)];
    let q = bounds.map_or(q, |b| b.lerpq(q));
    (TrackValue::Quat(q), iv >> 28, 4)
}

/// Quatized11Quat (buffer type 14): 11 bits per component packed across three u16, 4-bit relframe.
fn decode_quatized11(d: &[u8], o: usize, bounds: Option<&Bounds>) -> (TrackValue, u32, usize) {
    let iv1 = u16_le(d, o) as u32;
    let iv2 = u16_le(d, o + 2) as u32;
    let iv3 = u16_le(d, o + 4) as u32;
    let x = iv1 & 0x7FF;
    let y = (iv2 & 0x3F) | ((iv1 & 0xF800) >> 5);
    let z = (iv3 & 1) | ((iv2 & 0xFFC0) >> 5);
    let w = (iv3 & (0x7FF << 1)) >> 1;
    let relframe = (iv3 & 0xF000) >> 12;
    let s = 0.000_488_52;
    let q = [w as f32 * s, x as f32 * s, y as f32 * s, z as f32 * s];
    let q = bounds.map_or(q, |b| b.lerpq(q));
    (TrackValue::Quat(q), relframe, 6)
}

/// Quatized9Quat (buffer type 15): 9 bits per component packed across five bytes, 4-bit relframe.
fn decode_quatized9(d: &[u8], o: usize, bounds: Option<&Bounds>) -> (TrackValue, u32, usize) {
    let (iv1, iv2, iv3, iv4, iv5) =
        (d[o] as u32, d[o + 1] as u32, d[o + 2] as u32, d[o + 3] as u32, d[o + 4] as u32);
    let x = (iv2 & 1) | (iv1 << 1);
    let y = (iv3 & 3) | ((iv2 & 0xFE) << 1);
    let z = (iv4 & 7) | ((iv3 & 0xF8) << 1);
    let w = (iv5 & 0xF) | ((iv4 & 0xE0) << 1);
    let relframe = (iv5 & 0xF0) >> 4;
    let s = 0.001_956_95;
    let q = [w as f32 * s, x as f32 * s, y as f32 * s, z as f32 * s];
    let q = bounds.map_or(q, |b| b.lerpq(q));
    (TrackValue::Quat(q), relframe, 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEON_LMT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets/uPl00LeonUsa/soft/chara/pl/pl0000/motsoft/pl0000PeA.lmt");

    #[test]
    fn parse_leon_lmt() {
        let Ok(d) = std::fs::read(LEON_LMT) else { return };
        let lmt = Lmt::parse(&d).expect("parse LMT");
        assert_eq!(lmt.version, 67, "RE6 LMT is version 67");
        // 12 non-empty animation blocks (probed).
        assert_eq!(lmt.blocks.len(), 12, "12 non-empty blocks");

        let mut quat_keys = 0usize;
        let mut vec_keys = 0usize;
        for block in &lmt.blocks {
            assert_eq!(block.tracks.len(), block.bone_count as usize, "all tracks parsed");
            assert!(block.frame_count > 0, "block has frames");
            for t in &block.tracks {
                assert!(!t.frames.is_empty(), "track has at least one key (reference fallback)");
                // Key times must be non-decreasing and stay within the block length.
                let mut last = 0u32;
                for k in &t.frames {
                    assert!(k.time >= last, "frame times non-decreasing");
                    last = k.time;
                    match k.value {
                        TrackValue::Quat(q) => {
                            quat_keys += 1;
                            let mag = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
                            // Quantized quats de-quantize to ~unit length (bounds-expanded).
                            assert!((0.5..=1.5).contains(&mag), "quat |q|={mag} not ~unit (usage {})", t.usage);
                            assert!(q.iter().all(|c| c.is_finite()), "finite quat");
                        }
                        TrackValue::Vec3(v) => {
                            vec_keys += 1;
                            assert!(v.iter().all(|c| c.is_finite()), "finite vec3");
                        }
                    }
                }
                // Usage/value-type agreement.
                if t.usage == 0 || t.usage == 3 {
                    assert!(matches!(t.frames[0].value, TrackValue::Quat(_)), "rotation track => quat");
                } else {
                    assert!(matches!(t.frames[0].value, TrackValue::Vec3(_)), "pos/scale track => vec3");
                }
            }
        }
        assert!(quat_keys > 0 && vec_keys > 0, "decoded both rotation and position/scale keys");
    }

    fn vec_track(frames: &[(u32, [f32; 3])]) -> Track {
        Track {
            bone_id: 0,
            usage: 1,
            buffer_type: 0, joint_type: 0,
            weight: 1.0,
            reference: [0.0; 4],
            frames: frames.iter().map(|&(time, v)| KeyFrame { time, value: TrackValue::Vec3(v) }).collect(),
        }
    }

    #[test]
    fn sample_lerps_and_clamps() {
        let tr = vec_track(&[(0, [0.0, 0.0, 0.0]), (10, [10.0, -20.0, 5.0])]);
        // Midpoint interpolation.
        let Some(TrackValue::Vec3(m)) = tr.sample(5.0) else { panic!("vec") };
        assert_eq!(m, [5.0, -10.0, 2.5]);
        // Clamp below first / above last key.
        assert!(matches!(tr.sample(-3.0), Some(TrackValue::Vec3(v)) if v == [0.0; 3]));
        assert!(matches!(tr.sample(99.0), Some(TrackValue::Vec3(v)) if v == [10.0, -20.0, 5.0]));
    }

    #[test]
    fn sample_quat_nlerp_is_unit() {
        let tr = Track {
            bone_id: 0, usage: 0, buffer_type: 0, joint_type: 0, weight: 1.0, reference: [0.0; 4],
            frames: vec![
                KeyFrame { time: 0, value: TrackValue::Quat([1.0, 0.0, 0.0, 0.0]) },
                // 90 deg about X, stored [w,x,y,z].
                KeyFrame { time: 10, value: TrackValue::Quat([0.707_106_77, 0.707_106_77, 0.0, 0.0]) },
            ],
        };
        let Some(TrackValue::Quat(q)) = tr.sample(5.0) else { panic!("quat") };
        let mag = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
        assert!((mag - 1.0).abs() < 1e-5, "squad result stays unit length, got {mag}");
    }

    fn quat_about_x(deg: f32) -> [f32; 4] {
        let h = deg.to_radians() * 0.5;
        [h.cos(), h.sin(), 0.0, 0.0]
    }

    #[test]
    fn sample_passes_through_every_key() {
        // Three rotation keys about X: nlerp must pass through each key exactly and never leave
        // the unit sphere (a non-unit quat would scale the mesh).
        let tr = Track {
            bone_id: 0, usage: 0, buffer_type: 0, joint_type: 0, weight: 1.0, reference: [0.0; 4],
            frames: vec![
                KeyFrame { time: 0, value: TrackValue::Quat(quat_about_x(0.0)) },
                KeyFrame { time: 10, value: TrackValue::Quat(quat_about_x(45.0)) },
                KeyFrame { time: 20, value: TrackValue::Quat(quat_about_x(120.0)) },
            ],
        };
        for (t, deg) in [(0.0, 0.0), (10.0, 45.0), (20.0, 120.0)] {
            let Some(TrackValue::Quat(q)) = tr.sample(t) else { panic!("quat") };
            let want = quat_about_x(deg);
            let d = (q[0] * want[0] + q[1] * want[1] + q[2] * want[2] + q[3] * want[3]).abs();
            assert!((d - 1.0).abs() < 1e-4, "key {t}: not coincident (dot {d})");
        }
        // Dense sweep: every sample stays unit length.
        for i in 0..=200 {
            let t = i as f32 * 0.1;
            let Some(TrackValue::Quat(q)) = tr.sample(t) else { panic!("quat") };
            let mag = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
            assert!((mag - 1.0).abs() < 1e-3, "t={t} not unit: {mag}");
        }
    }

    #[test]
    fn sample_is_per_segment_linear_with_no_smoothing() {
        // Native `FUN_01213fa0` reads only the bracketing key pair (nlerp for quats, lerp for
        // vec3), so a segment is a straight nlerp between its own endpoints: midway through the
        // uneven 45°→120° segment the sample is exactly 82.5°, and a flat neighbour segment does
        // not bend (no overshoot) the one being sampled.
        let rot = Track {
            bone_id: 0, usage: 0, buffer_type: 0, joint_type: 0, weight: 1.0, reference: [0.0; 4],
            frames: vec![
                KeyFrame { time: 0, value: TrackValue::Quat(quat_about_x(0.0)) },
                KeyFrame { time: 10, value: TrackValue::Quat(quat_about_x(45.0)) },
                KeyFrame { time: 20, value: TrackValue::Quat(quat_about_x(120.0)) },
            ],
        };
        let Some(TrackValue::Quat(q)) = rot.sample(15.0) else { panic!("quat") };
        let want = quat_about_x(82.5);
        let d = (q[0] * want[0] + q[1] * want[1] + q[2] * want[2] + q[3] * want[3]).abs();
        assert!((d - 1.0).abs() < 1e-3, "mid-segment should be the nlerp midpoint, dot {d}");

        // A duplicated trailing key used to make Catmull-Rom bulge past x = 10 in the middle
        // segment; linear sampling cannot leave [a, b].
        let pos = vec_track(&[(0, [0.0, 0.0, 0.0]), (10, [10.0, 0.0, 0.0]), (20, [10.0, 0.0, 0.0])]);
        for i in 0..=20 {
            let Some(TrackValue::Vec3(v)) = pos.sample(i as f32) else { panic!("vec") };
            assert!((0.0..=10.0).contains(&v[0]), "t={i}: {} overshoots the keys", v[0]);
        }
    }

    /// Every clip merges its layer sibling into one full-body track set: lower (pelvis 15, legs)
    /// + upper (spine 1-4, both arms 6-8 / 11-13), so shoulders/arms are animated.
    #[test]
    fn clip_merges_upper_and_lower_layers() {
        let Ok(d) = std::fs::read(LEON_LMT) else { return };
        let lmt = Lmt::parse(&d).unwrap();
        for i in 0..lmt.blocks.len() {
            let c = lmt.clip(i).unwrap();
            let rot = |id: u8| c.tracks.iter().any(|t| t.bone_id == id && (t.usage == 0 || t.usage == 3));
            for id in [1, 2, 6, 7, 8, 11, 12, 13, 15, 16, 20] {
                assert!(rot(id), "block {} clip missing rotation for bone id {id}", c.id);
            }
        }
    }

    /// The 12 blocks are 6 layer pairs → 6 distinct clips, each starting at the even (lower) slot.
    #[test]
    fn clip_starts_lists_each_pair_once() {
        let Ok(d) = std::fs::read(LEON_LMT) else { return };
        let lmt = Lmt::parse(&d).unwrap();
        let starts = lmt.clip_starts();
        let ids: Vec<usize> = starts.iter().map(|&i| lmt.blocks[i].id).collect();
        assert_eq!(ids, [56, 68, 156, 168, 188, 254]);
    }

    #[test]
    fn play_time_honors_loop_frame() {
        let blk = |frame_count, loop_frame| AnimBlock { id: 0, bone_count: 0, frame_count, loop_frame, tracks: vec![], camera: None, upper_camera: None, events0: vec![] };
        let face = blk(225, 103); // FaA id 4: intro 0..103, loop 103..224
        assert_eq!(face.play_time(50.0, true), 50.0); // intro plays normally
        assert_eq!(face.play_time(224.0, true), 224.0); // last key
        assert!((face.play_time(225.0, true) - 104.0).abs() < 1e-4); // wraps into loop region, not 0
        assert!((face.play_time(224.0 + 121.0 * 3.0 + 10.0, true) - 113.0).abs() < 1e-3);
        assert_eq!(face.play_time(300.0, false), 224.0); // looping off: hold last frame
        let shot = blk(105, -1); // PeA one-shot
        assert_eq!(shot.play_time(200.0, false), 104.0);
        assert!((shot.play_time(110.0, true) - 6.0).abs() < 1e-4); // forced loop restarts at 0
        assert_eq!(shot.play_time(-3.0, true), 0.0);
    }

}

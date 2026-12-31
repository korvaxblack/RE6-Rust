//! Facial animation layer for a head part (`ANIMATION_FORMAT.md` §4.4).
//!
//! The head package ships its own bank (`<pkg>/soft/chara/pl/<c>/motsoft/<c>FaA.lmt`) whose
//! standalone blocks drive only the head's part-only joints (ids 100-122: brows, lids, lips, eye
//! rotations 117/118); the shared neck/head joints stay on the body. Shared by `viewer` and `play`.
//!
//! Block choice is data-driven: `FACE_BLOCK=<index>` overrides, else the first non-empty block
//! that has a loop point (`loop_frame >= 0`) — Leon/Helena block 0 (663 f, loops at 0). The native
//! per-state face selector is not decoded yet (`[PARTIAL]`); swapping the selection is a one-field
//! change (`block`). Time base: blocks are 30 fps, so a 60 Hz update advances half a frame.
use std::path::{Path, PathBuf};

use bevy::math::{Mat4, Vec3};
use bevy::prelude::{Entity, Transform};

use crate::bevy_bridge::{build_rig, pose_at};
use crate::lmt::Lmt;
use crate::model::Model;

/// LMT playback rate (frames per second) shared with the body clips.
const FPS: f32 = 30.0;

pub struct FaceLayer {
    model: Model,
    bind_locals: Vec<Mat4>,
    parents: Vec<Option<usize>>,
    /// Parallel to the part skeleton: `Some` for part-only joints (written), `None` for body-shared.
    joints: Vec<Option<Entity>>,
    pub lmt: Lmt,
    pub block: usize,
    pub cursor: f32,
    /// `FACE_POKE=<lmt bone id>:<dx>,<dy>,<dz>` — offset one joint after posing. Diagnostic used by
    /// `scripts/face_joint_sweep.sh` to map LMT ids to mesh regions without guessing rig semantics.
    poke: Option<(usize, Vec3)>,
    /// Upper-lid skeleton indices (LMT ids 121/122) and their bind-local (open) y.
    lids: Vec<(usize, f32)>,
    /// Seconds since the last procedural blink started; `next` = delay until the next one.
    blink_t: f32,
    blink_next: f32,
    blink_seed: u32,
    /// True when `FACE_BLOCK` env override locks the block against dynamic state switching.
    locked: bool,
    /// Outgoing face pose for smooth crossfade when switching `FaA` expression blocks.
    blend_from: Vec<Transform>,
    blend_t: f32,
    blend_dur: f32,
}

/// Procedural blink ([INFERRED], see ANIMATION_FORMAT.md §4.4 "Blink overlay"): the authored FaA
/// lid dips are partial (0.25–0.62 u) and ~1 per 10 s, and no native blink driver exists in the
/// head class (`uPlHead` vt 0x15c4c30 only runs neck constraints + eye look-at). A 1.0 u lid drop
/// closes the eye fully. Timing: 0.1 s close, 0.05 s hold, 0.15 s open, every 2–6 s.
// ponytail: fixed-envelope blink, replace with the native face selector once it is decoded.
const BLINK_CLOSE: f32 = 1.0;
const BLINK_TIMES: [f32; 3] = [0.10, 0.15, 0.30];
const BLINK_FIRST: f32 = 2.0;

/// Lid closure 0..1 at `t` seconds into a blink.
fn blink_env(t: f32) -> f32 {
    let [c, h, o] = BLINK_TIMES;
    let s = if t < c { t / c } else if t < h { 1.0 } else if t < o { 1.0 - (t - h) / (o - h) } else { 0.0 };
    s.clamp(0.0, 1.0)
}

impl FaceLayer {
    /// Load the face bank beside `part_path` for a head part. `None` if the part has no own joints,
    /// no packaged `.lmt`, or `NO_FACE` is set.
    pub fn load(part_path: &Path, part_data: &[u8], joints: Vec<Option<Entity>>) -> Option<Self> {
        if std::env::var("NO_FACE").is_ok() || joints.iter().all(Option::is_none) {
            return None;
        }
        let model = Model::parse(part_data).ok()?;
        // Native head table (BH6.exe 0x015c3ca8..): each head model is paired with exactly one
        // `soft\chara\pl\<c>\motsoft\<c>FaA` bank; other motsoft banks (PeA, Bh*) are body motion.
        let lmt = part_lmts(part_path).iter()
            .filter(|p| p.file_stem().is_some_and(|s| s.to_string_lossy().ends_with("FaA")))
            .find_map(|p| Lmt::parse(&std::fs::read(p).ok()?).ok())?;
        let looping = |b: &&crate::lmt::AnimBlock| !b.tracks.is_empty() && b.loop_frame >= 0;
        let default = lmt.blocks.iter().position(|b| looping(&b))
            .or_else(|| lmt.blocks.iter().position(|b| !b.tracks.is_empty()))?;
        let env_block = std::env::var("FACE_BLOCK").ok().and_then(|s| s.parse().ok());
        let locked = env_block.is_some();
        let block = env_block.unwrap_or(default).min(lmt.blocks.len() - 1);
        let poke = std::env::var("FACE_POKE").ok().and_then(|spec| {
            let (id, d) = spec.split_once(':')?;
            let v: Vec<f32> = d.split(',').filter_map(|s| s.trim().parse().ok()).collect();
            let idx = model.resolve_lmt_bone(id.trim().parse().ok()?)?;
            (v.len() == 3).then(|| (idx, Vec3::new(v[0], v[1], v[2])))
        });
        let r = build_rig(&model.bones);
        let lids = if std::env::var("NO_BLINK").is_ok() { vec![] } else {
            [121, 122].into_iter().filter_map(|id| model.resolve_lmt_bone(id))
                .map(|i| (i, r.locals[i].w_axis.y)).collect()
        };
        Some(Self { model, bind_locals: r.locals, parents: r.parents, joints, lmt, block, cursor: 0.0, poke,
            lids, blink_t: 1.0, blink_next: BLINK_FIRST, blink_seed: 0x9e37_79b9,
            locked, blend_from: Vec::new(), blend_t: 0.0, blend_dur: 0.0 })
    }

    /// Select block `b` (wrapping, skipping empty blocks) and restart it.
    pub fn select(&mut self, b: usize) {
        let n = self.lmt.blocks.len();
        self.block = (0..n).map(|k| (b + k) % n).find(|&k| !self.lmt.blocks[k].tracks.is_empty()).unwrap_or(0);
        self.cursor = 0.0;
        self.blend_dur = 0.0;
    }

    /// Smoothly transition to the `FaA` block with LMT slot `block_id` over `blend_secs`.
    /// No-op if `FACE_BLOCK` locked the layer, the block is already active, or `block_id` is absent.
    pub fn transition_to_id(&mut self, block_id: usize, blend_secs: f32) {
        if self.locked {
            return;
        }
        let Some(idx) = self
            .lmt
            .blocks
            .iter()
            .position(|b| b.id == block_id && !b.tracks.is_empty())
        else {
            return;
        };
        if idx == self.block {
            return;
        }
        let cur_block = &self.lmt.blocks[self.block];
        self.blend_from = pose_at(cur_block, &self.model, &self.bind_locals, &self.parents, self.cursor, false);
        self.blend_t = 0.0;
        self.blend_dur = blend_secs.max(0.01);
        self.block = idx;
        self.cursor = 0.0;
    }

    /// Advance by `dt` seconds (looping) and return the part-only joint poses to write.
    pub fn tick(&mut self, dt: f32) -> Vec<(Entity, Transform)> {
        let block = &self.lmt.blocks[self.block];
        self.cursor = block.play_time(self.cursor + dt * FPS, true);
        let mut pose = pose_at(block, &self.model, &self.bind_locals, &self.parents, self.cursor, false);
        if self.blend_dur > 0.0 && self.blend_t < self.blend_dur && self.blend_from.len() == pose.len() {
            self.blend_t = (self.blend_t + dt).min(self.blend_dur);
            let w = (self.blend_t / self.blend_dur).clamp(0.0, 1.0);
            for (dst, src) in pose.iter_mut().zip(&self.blend_from) {
                dst.translation = src.translation.lerp(dst.translation, w);
                dst.rotation = src.rotation.slerp(dst.rotation, w);
                dst.scale = src.scale.lerp(dst.scale, w);
            }
            if w >= 1.0 {
                self.blend_dur = 0.0;
            }
        }
        self.blink_t += dt;
        self.blink_next -= dt;
        if self.blink_next <= 0.0 {
            self.blink_t = -self.blink_next;
            self.blink_seed = self.blink_seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            self.blink_next += 2.0 + 4.0 * (self.blink_seed >> 8) as f32 / (1u32 << 24) as f32;
        }
        let k = blink_env(self.blink_t);
        for &(i, open) in &self.lids {
            if let Some(p) = pose.get_mut(i) {
                // Blend toward the closed lid so an authored dip in progress never overshoots.
                p.translation.y += (open - BLINK_CLOSE - p.translation.y).min(0.0) * k;
            }
        }
        if let Some((i, d)) = self.poke {
            if let Some(p) = pose.get_mut(i) {
                p.translation += d;
            }
        }
        self.joints.iter().zip(pose).filter_map(|(e, p)| Some(((*e)?, p))).collect()
    }
}

/// `<root>/<pkg>/data/<x>/model/<m>.mod` → every `.lmt` in `<root>/<pkg>/soft/<x>/motsoft/`, sorted.
pub fn part_lmts(part_path: &Path) -> Vec<PathBuf> {
    let s = part_path.to_string_lossy();
    if !s.contains("/data/") {
        return vec![];
    }
    let Some(dir) = part_path.parent().map(|d| d.to_string_lossy().replace("/data/", "/soft/")) else { return vec![] };
    let dir = PathBuf::from(dir).with_file_name("motsoft");
    let mut v: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "lmt")).collect();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lid local y after a zero-length tick (re-poses at the current cursor/blink time).
    fn pose_y(f: &mut FaceLayer, i: usize) -> f32 {
        let j = f.joints.iter().take(i + 1).filter(|e| e.is_some()).count() - 1;
        f.tick(0.0)[j].1.translation.y
    }

    /// Leon's and Helena's head banks: the default face block loops and moves the face joints.
    #[test]
    fn default_face_block_animates() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
        for head in ["uPl00HeadLeonUsa/data/chara/pl/pl0000/model/pl0003.mod", "uPl01HeadHelenaUsa/data/chara/pl/pl0100/model/pl0103.mod"] {
            let head = assets.join(head);
            let Ok(data) = std::fs::read(&head) else { continue }; // assets not extracted: skip
            let n = Model::parse(&data).unwrap().bones.len();
            assert!(FaceLayer::load(&head, &data, vec![None; n]).is_none(), "no own joints → no layer");
            let mut f = FaceLayer::load(&head, &data, vec![Some(Entity::PLACEHOLDER); n]).expect("face bank");
            assert!(f.lmt.blocks[f.block].loop_frame >= 0);
            let (lo, hi) = (0..f.lmt.blocks[f.block].frame_count).fold((f32::MAX, f32::MIN), |(lo, hi), _| {
                let y: f32 = f.tick(1.0 / FPS).into_iter().map(|(_, t)| t.translation.y).sum();
                (lo.min(y), hi.max(y))
            });
            assert!(hi - lo > 0.05, "{}: face joints static: {lo}..{hi}", head.display());
            // Procedural blink: lids fully closed (≥ BLINK_CLOSE below bind) mid-blink.
            assert_eq!(f.lids.len(), 2);
            let mut f = FaceLayer::load(&head, &data, vec![Some(Entity::PLACEHOLDER); n]).unwrap();
            f.tick(BLINK_FIRST + 0.12);
            let (i, open) = f.lids[0];
            let y = pose_y(&mut f, i);
            assert!(y <= open - BLINK_CLOSE + 1e-3, "{}: lid not closed: {y} vs open {open}", head.display());
            f.tick(0.5);
            assert!(pose_y(&mut f, i) > open - 0.7, "lid reopened");
            // Smooth expression transition between FaA blocks (0 -> 4 -> 0).
            f.transition_to_id(4, 0.20);
            assert_eq!(f.lmt.blocks[f.block].id, 4);
            assert!(f.blend_dur > 0.0);
            let _ = f.tick(0.10);
            assert!(f.blend_t >= 0.09 && f.blend_dur > 0.0);
            let _ = f.tick(0.15);
            assert_eq!(f.blend_dur, 0.0);
        }
    }
}

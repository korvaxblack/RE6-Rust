//! Game modes. Engine-agnostic (no Bevy): stage data + rules state that a frontend
//! (`examples/play.rs`) drives. See `GAME_MODES.md`.
//!
//! Mercenaries stages are `s1200`–`s1209` (geometry in `sNNNNScr`, collision/layout in `sNNNN`,
//! enemy/item/prop sets + wave scripts in `sNNNNSoft`); `s1210`–`s1219` are Soft-only variants
//! of the same ten maps (alternate enemy sets, e.g. No Mercy — unconfirmed).

use crate::collision::CollisionWorld;
use crate::fsm::Fsm;
use crate::lot::{Layout, LotInstance};
use crate::sbc::Sbc;
use crate::stage::StageFiles;
use crate::stp::StartPos;
use crate::xfs::Value;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    /// Timed arcade survival on a standalone map: kill for score, extend the clock.
    Mercenaries,
}

impl GameMode {
    /// Map a stage id to the mode it belongs to (`None` = campaign / unknown).
    pub fn for_stage(id: &str) -> Option<GameMode> {
        let n: u32 = id.trim_start_matches(['s', 'S']).parse().ok()?;
        (1200..=1219).contains(&n).then_some(GameMode::Mercenaries)
    }
}

/// Everything needed to start a Mercenaries round on one map.
#[derive(Debug)]
pub struct MercenariesStage {
    pub files: StageFiles,
    /// `<id>_emNN.lot` — enemy spawn sets (`cSetInfoEmNNNN`), in file order.
    pub enemy_sets: Vec<(String, Layout)>,
    /// `<id>_itNN.lot` — weapon/ammo/time pickups (`cSetInfoItem`).
    pub items: Vec<LotInstance>,
    /// `<id>_kNN.lot` — interactive props (cover points, item boxes, …).
    pub props: Vec<LotInstance>,
    /// Authentic player starts from `<id>.stp` (`rStartPos`); empty if `Stp.arc` is not unpacked.
    pub starts: Vec<StartPos>,
    /// Parsed wave/enemy scripts from `<id>Soft/.../fsm` (`rAIFSM`), in path order.
    pub wave_scripts: Vec<(String, Fsm)>,
    /// Fallback start when `starts` is empty: derived open floor point (see `load`).
    pub derived_spawn: [f32; 3],
}

impl MercenariesStage {
    pub fn load(assets_root: &Path, id: &str) -> Result<Self, String> {
        let files = StageFiles::discover(assets_root, id);
        if files.collision.is_empty() { return Err(format!("{id}: no .sbc (unpack {id}.arc)")) }
        let (mut enemy_sets, mut items, mut props, mut wave_scripts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for p in &files.soft_layouts {
            let name = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let l = Layout::parse(&std::fs::read(p).map_err(|e| e.to_string())?).map_err(|e| format!("{name}: {e:?}"))?;
            match name.rsplit('_').next().unwrap_or("") {
                s if s.starts_with("em") => enemy_sets.push((name, l)),
                s if s.starts_with("it") => items.extend(l.instances),
                s if s.starts_with('k') => props.extend(l.instances),
                _ => {}
            }
        }
        for p in &files.fsm {
            let name = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let f = Fsm::parse(&std::fs::read(p).map_err(|e| e.to_string())?).map_err(|e| format!("{name}: {e:?}"))?;
            wave_scripts.push((name, f));
        }
        let sbc = Sbc::parse(&std::fs::read(&files.collision[0]).map_err(|e| e.to_string())?).map_err(|e| format!("{e:?}"))?;
        let world = CollisionWorld::from_sbc(&sbc);
        let starts = match &files.start_pos {
            Some(p) => crate::stp::parse(&std::fs::read(p).map_err(|e| e.to_string())?).map_err(|e| format!("{}: {e:?}", p.display()))?,
            None => Vec::new(),
        };
        // Fallback only (no `.stp`): nearest-to-centre point that is on h_scr floor and
        // has 150 cm of clearance in 8 directions. Candidates: pickups first (designer-placed on
        // reachable floor — but some sit inside crates/pillars, hence the clearance test), then
        // every walkable triangle centroid.
        let c = [(sbc.min[0] + sbc.max[0]) / 2.0, (sbc.min[2] + sbc.max[2]) / 2.0];
        let d2 = |p: &[f32; 3]| (p[0] - c[0]).powi(2) + (p[2] - c[1]).powi(2);
        let by_centre = |mut v: Vec<[f32; 3]>| { v.sort_by(|a, b| d2(a).total_cmp(&d2(b))); v };
        let floor_tris = sbc.tris.iter().filter(|t| t.normal[1] > 0.9).map(|t| {
            let k = sbc.corners(t);
            [(k[0][0] + k[1][0] + k[2][0]) / 3.0, (k[0][1] + k[1][1] + k[2][1]) / 3.0, (k[0][2] + k[1][2] + k[2][2]) / 3.0]
        }).collect();
        let open = |p: [f32; 3]| (0..8).all(|i| {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            let o = [p[0], p[1] + 100.0, p[2]];
            world.wall(o, [o[0] + a.cos() * 150.0, o[1], o[2] + a.sin() * 150.0]).is_none()
        });
        let derived_spawn = by_centre(items.iter().map(|i| i.position).collect()).into_iter().chain(by_centre(floor_tris))
            .filter_map(|p| world.ground(p[0], p[2], p[1] - 300.0, p[1] + 50.0).map(|y| [p[0], y, p[2]]))
            .find(|&p| open(p))
            .unwrap_or([c[0], sbc.max[1], c[1]]);
        Ok(MercenariesStage { files, enemy_sets, items, props, starts, wave_scripts, derived_spawn })
    }

    /// Pickup placements in `items` and `props` (`cSetInfoItem`, `cSetInfoSmTimeBonus`,
    /// `cSetInfoSmComboBonus`). Wood boxes/covers stay in `props` for their mesh/logic data.
    pub fn pickups(&self) -> Vec<MercenariesPickup> {
        let mut out = Vec::new();
        for p in &self.props {
            let kind = match p.info_class.as_str() {
                "cSetInfoSmTimeBonus" => MercenariesPickupKind::TimeBonus,
                "cSetInfoSmComboBonus" => MercenariesPickupKind::ComboBonus,
                _ => continue,
            };
            let seconds = match p.info.first("mBonus") {
                Some(Value::F32(v)) => *v,
                Some(Value::Int(v)) => *v as f32,
                _ => 0.0,
            };
            out.push(MercenariesPickup {
                kind, name: p.name.clone(), position: p.position, angle: p.angle,
                scale: p.scale, order: p.order, seconds,
            });
        }
        for i in &self.items {
            if i.info_class != "cSetInfoItem" { continue }
            out.push(MercenariesPickup {
                kind: MercenariesPickupKind::Item, name: i.name.clone(), position: i.position,
                angle: i.angle, scale: i.scale, order: i.order, seconds: 0.0,
            });
        }
        out
    }

    /// Enemy placements from the `<id>_emNN.lot` sets (`cSetInfoEm*`). `set` matches the file stem
    /// suffix/name (e.g. `em00`); `None` returns every set.
    pub fn enemies(&self, set: Option<&str>) -> Vec<MercenariesEnemy> {
        let mut out = Vec::new();
        for (name, layout) in &self.enemy_sets {
            if let Some(tag) = set {
                if name != tag && !name.ends_with(&format!("_{tag}")) { continue }
            }
            let set_index = name
                .rsplit('_')
                .next()
                .and_then(|s| s.strip_prefix("em"))
                .and_then(|n| n.parse::<u8>().ok());
            for i in &layout.instances {
                if !i.info_class.starts_with("cSetInfoEm") { continue }
                let health = match i.info.first("mLife") {
                    Some(Value::Int(v)) => *v as f32,
                    Some(Value::F32(v)) => *v,
                    _ => 700.0,
                };
                let weapon_id = match i.info.first("mWeaponId") {
                    Some(Value::Int(v)) => *v as u32,
                    _ => 0,
                };
                let montage_no = match i.info.first("mMontageNo") {
                    Some(Value::Int(v)) => *v as u32,
                    _ => u32::MAX,
                };
                out.push(MercenariesEnemy {
                    name: i.name.clone(), unit_class: i.unit_class.clone(), position: i.position,
                    angle: i.angle, scale: i.scale, order: i.order, health, set_index,
                    weapon_id, montage_no,
                });
            }
        }
        out
    }

    /// Extract native `EnemyAdd` wave stages from `EmSet*.fsm` (e.g. `EmSet1200.fsm`), ordered by
    /// increasing `min_enemy_count` / `stock_group` progression.
    pub fn wave_stages(&self) -> Vec<MercenariesWaveStage> {
        let mut out = Vec::new();
        for (name, fsm) in &self.wave_scripts {
            if !name.starts_with("EmSet") { continue }
            for node in &fsm.root_cluster.nodes {
                for proc in &node.processes {
                    if let crate::fsm::ProcessKind::EnemyAdd(add) = &proc.kind {
                        let min_active = add.min_enemy_count.unwrap_or(4).max(1) as usize;
                        let add_count = add.add_enemy_count.unwrap_or(1).max(1) as usize;
                        let wait_timer = add.wait_timer.unwrap_or(0.75).max(0.1);
                        let stock_group = add.stock_group.unwrap_or(0) as u64;
                        out.push(MercenariesWaveStage {
                            name: node.name.clone().unwrap_or_default(),
                            min_active,
                            add_count,
                            wait_timer,
                            stock_group,
                        });
                    }
                }
            }
        }
        // Order from opening wave (`Em_Add0`, smallest min_active / stock_group) to late-game (`Em_Add10-`).
        out.sort_by_key(|s| (s.min_active, s.stock_group.count_ones(), s.stock_group));
        out
    }

    /// Player start for character slot `char_id` (wraps): (position cm, facing yaw rad).
    /// The 8 `.stp` entries are per character slot ([`MERCENARIES_CHARACTERS`] order; the
    /// 2-entry maps only carry slots 0/1). Slot→entry is the identity — from external research,
    /// not yet confirmed against `mStartPosIdx` in the exe.
    pub fn spawn_point(&self, char_id: usize) -> ([f32; 3], f32) {
        match self.starts.len() {
            0 => (self.derived_spawn, 0.0),
            n => { let s = &self.starts[char_id % n]; (s.pos, s.ang) }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MercenariesEnemy {
    pub name: String,
    pub unit_class: String,
    pub position: [f32; 3],
    pub angle: [f32; 3],
    pub scale: [f32; 3],
    pub order: u8,
    /// `cSetInfoEm*.mLife` (native 700 for Em1000).
    pub health: f32,
    /// `<id>_emNN.lot` numeric index `NN` (`bit NN` in `EmSet*.fsm` `mStockGroup`).
    pub set_index: Option<u8>,
    /// `cSetInfoEm1000.mWeaponId` (e.g. `0x70100` unarmed, `0x70150`/`0x70156` melee/combat).
    pub weapon_id: u32,
    /// `cSetInfoEm1000.mMontageNo` (`0xFFFFFFFF` = random outfit preset).
    pub montage_no: u32,
}

/// One parsed `EnemyAdd` wave stage from `EmSet*.fsm` (e.g. `EmSet1200.fsm`).
#[derive(Debug, Clone, PartialEq)]
pub struct MercenariesWaveStage {
    pub name: String,
    /// `mMinEmNum`: minimum concurrent active enemies to maintain in this stage.
    pub min_active: usize,
    /// `mAddEmNum`: enemies spawned per reinforcement pulse.
    pub add_count: usize,
    /// `mWaitTimer`: seconds between reinforcement pulses.
    pub wait_timer: f32,
    /// `mStockGroup`: bitmask of eligible `emNN.lot` set indices (`bit i = em{i:02}`).
    pub stock_group: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MercenariesPickupKind { TimeBonus, ComboBonus, Item }

#[derive(Debug, Clone, PartialEq)]
pub struct MercenariesPickup {
    pub kind: MercenariesPickupKind,
    pub name: String,
    pub position: [f32; 3],
    pub angle: [f32; 3],
    pub scale: [f32; 3],
    pub order: u8,
    /// `cSetInfoSmTimeBonus.mBonus` seconds (0 for other kinds).
    pub seconds: f32,
}

/// Mercenaries character slots, index = `.stp` start entry (see [`MercenariesStage::spawn_point`]).
pub const MERCENARIES_CHARACTERS: [&str; 8] = ["Leon", "Helena", "Chris", "Piers", "Jake", "Sherry", "Ada", "Agent"];

/// Native RE6 Mercenaries end-of-round rank (`FUN_0055afd0`, threshold table `0x017987ac`,
/// per-rank skill-point award table `0x0179880c`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MercenariesRank {
    D,
    C,
    B,
    A,
    S,
    SS,
}

impl MercenariesRank {
    /// Solo (`0x017987ac` row 0) and Duo (`0x017987ac` row 1) score thresholds.
    pub fn from_score(score: u32, duo: bool) -> Self {
        let t = if duo {
            [220_000, 180_000, 120_000, 90_000, 60_000]
        } else {
            [140_000, 100_000, 80_000, 60_000, 40_000]
        };
        if score >= t[0] {
            Self::SS
        } else if score >= t[1] {
            Self::S
        } else if score >= t[2] {
            Self::A
        } else if score >= t[3] {
            Self::B
        } else if score >= t[4] {
            Self::C
        } else {
            Self::D
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::SS => "SS",
            Self::S => "S",
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
        }
    }

    /// Native per-rank award (`0x0179880c`: 5000, 3000, 1500, 1000, 600, 200).
    pub const fn skill_points(self) -> u32 {
        match self {
            Self::SS => 5000,
            Self::S => 3000,
            Self::A => 1500,
            Self::B => 1000,
            Self::C => 600,
            Self::D => 200,
        }
    }
}

/// Round state: clock, score, combo. Constants/mechanics extracted from BH6.exe:
/// `FUN_00551180` (120 s clock), `FUN_00553470` (15 s combo window),
/// `FUN_0055c110`/`FUN_00553590` (base score + pending combo bonus), `FUN_0055ce60`
/// (commit pending bonus when the combo expires), `FUN_005586e0` (30 s combo-bonus buff).
#[derive(Debug, Clone, PartialEq)]
pub struct MercenariesRound {
    pub time_left: f32,
    pub score: u32,
    /// Total kills this round.
    pub kills: u32,
    /// Kills in the current combo chain (native sGameMan +0x4268 per-player).
    pub combo: u32,
    /// Highest combo chain achieved during this round.
    pub max_combo: u32,
    /// Seconds left to extend the combo; 0 = combo broken.
    pub combo_timer: f32,
    /// Combo bonus points waiting for the combo timer to expire (native +0x4280).
    pub combo_bonus_pending: u32,
    /// Seconds left on a combo-bonus pickup buff (native +0x4278); 0 = inactive.
    pub combo_bonus_timer: f32,
    /// Native Mercenaries stage-clear kill quota (`+0xa34`: 150 standard, 300 No Mercy).
    pub kill_quota: u32,
    /// True once `kills >= kill_quota` clears the stage early and commits the remaining time bonus.
    pub cleared: bool,
}

impl MercenariesRound {
    pub const START_TIME: f32 = 120.0;
    pub const COMBO_WINDOW: f32 = 15.0;
    /// Combo-bonus pickup duration (`DAT_017984ac`).
    pub const COMBO_BONUS_DURATION: f32 = 30.0;
    pub const SCORE_CAP: u32 = 9_999_999;
    /// Native Standard Mercenaries clear quota (`+0xa34`).
    pub const KILL_QUOTA: u32 = 150;
    /// Time-up bonus is `remaining_seconds * 200`, rounded down to 100.
    pub const TIME_BONUS_RATE: f32 = 200.0;

    pub fn new() -> Self {
        Self::for_quota(Self::KILL_QUOTA)
    }

    pub fn for_quota(kill_quota: u32) -> Self {
        Self {
            time_left: Self::START_TIME,
            score: 0,
            kills: 0,
            combo: 0,
            max_combo: 0,
            combo_timer: 0.0,
            combo_bonus_pending: 0,
            combo_bonus_timer: 0.0,
            kill_quota,
            cleared: false,
        }
    }
    pub fn is_over(&self) -> bool { self.time_left <= 0.0 || self.cleared }

    pub fn rank_solo(&self) -> MercenariesRank {
        MercenariesRank::from_score(self.score, false)
    }

    pub fn rank_duo(&self) -> MercenariesRank {
        MercenariesRank::from_score(self.score, true)
    }

    pub fn tick(&mut self, dt: f32) {
        if self.cleared {
            return;
        }
        self.time_left = (self.time_left - dt).max(0.0);
        if self.time_left == 0.0 && (self.combo_bonus_pending > 0 || self.combo > 0) {
            // Native `FUN_0055afd0`: commit pending combo bonus into final score at time-up.
            self.commit_combo();
            self.combo_timer = 0.0;
        }
        if self.combo_timer > 0.0 {
            self.combo_timer = (self.combo_timer - dt).max(0.0);
            if self.combo_timer == 0.0 { self.commit_combo() }
        }
        if self.combo_bonus_timer > 0.0 {
            self.combo_bonus_timer = (self.combo_bonus_timer - dt).max(0.0);
        }
    }

    /// Register a kill worth `base` points. Base score is awarded immediately; the
    /// table-driven combo bonus is committed when the combo window expires.
    pub fn kill(&mut self, base: u32) { self.kill_scored(base, 0) }

    /// `bonus_type` is the fourth field of the native enemy score row (0/1) selecting
    /// the combo-bonus column (`FUN_0055c110` -> `FUN_00553590`).
    pub fn kill_scored(&mut self, base: u32, bonus_type: u8) {
        if self.is_over() { return }
        self.kills += 1;
        self.combo += 1;
        self.max_combo = self.max_combo.max(self.combo);
        self.combo_timer = Self::COMBO_WINDOW;
        self.score = self.score.saturating_add(base).min(Self::SCORE_CAP);
        let mut bonus = combo_bonus_points(self.combo, bonus_type);
        if self.combo_bonus_timer > 0.0 { bonus = bonus.max(1000) }
        self.combo_bonus_pending = self.combo_bonus_pending.saturating_add(bonus).min(Self::SCORE_CAP);
        if self.kill_quota > 0 && self.kills >= self.kill_quota {
            self.cleared = true;
            self.commit_combo();
            let tb = self.time_bonus();
            self.score = self.score.saturating_add(tb).min(Self::SCORE_CAP);
        }
    }

    fn commit_combo(&mut self) {
        self.score = self.score.saturating_add(self.combo_bonus_pending).min(Self::SCORE_CAP);
        self.combo_bonus_pending = 0;
        self.combo = 0;
    }

    /// Time pickup / combo bonus. `add_time` extends the clock.
    pub fn add_time(&mut self, secs: f32) { if !self.is_over() { self.time_left += secs } }

    /// Apply a combo-bonus pickup (native `FUN_005586e0`).
    pub fn apply_combo_bonus(&mut self) { if !self.is_over() { self.combo_bonus_timer = Self::COMBO_BONUS_DURATION } }

    /// Deterministic part of the end-of-round time bonus (native adds `rng % 9 + 1`).
    pub fn time_bonus(&self) -> u32 {
        ((self.time_left * Self::TIME_BONUS_RATE) as u32 / 100) * 100
    }
}

/// Mercenaries combo-bonus tiers `(min_combo_kills, bonus_type0, bonus_type1)` from
/// `0x0179858c` (rows 1..=24; see `FUN_00553590`).
const COMBO_BONUS: &[(u32, u32, u32)] = &[
    (1, 0, 0), (2, 40, 750), (3, 100, 1500), (4, 200, 2250), (5, 400, 3000),
    (6, 500, 3750), (7, 600, 4500), (8, 700, 5250), (9, 800, 6000), (10, 1000, 6750),
    (20, 1200, 7500), (30, 1400, 8250), (40, 1700, 9000), (50, 2000, 10500),
    (60, 2400, 12000), (70, 2800, 15000), (80, 3400, 18000), (90, 4000, 22500),
    (100, 6000, 30000), (110, 8000, 45000), (120, 12000, 60000), (130, 20000, 75000),
    (140, 30000, 90000), (150, 60000, 150000),
];

fn combo_bonus_points(combo: u32, bonus_type: u8) -> u32 {
    let row = COMBO_BONUS.iter().rev().find(|r| combo >= r.0).copied().unwrap_or((1, 0, 0));
    if bonus_type == 0 { row.1 } else { row.2 }
}

impl Default for MercenariesRound { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_ids_map_to_mercenaries() {
        assert_eq!(GameMode::for_stage("s1200"), Some(GameMode::Mercenaries));
        assert_eq!(GameMode::for_stage("s1219"), Some(GameMode::Mercenaries));
        assert_eq!(GameMode::for_stage("s0101"), None);
    }

    #[test]
    fn rank_thresholds_skill_points_and_time_up_combo_commit() {
        assert_eq!(MercenariesRank::from_score(0, false), MercenariesRank::D);
        assert_eq!(MercenariesRank::from_score(39_999, false), MercenariesRank::D);
        assert_eq!(MercenariesRank::from_score(40_000, false), MercenariesRank::C);
        assert_eq!(MercenariesRank::from_score(60_000, false), MercenariesRank::B);
        assert_eq!(MercenariesRank::from_score(80_000, false), MercenariesRank::A);
        assert_eq!(MercenariesRank::from_score(100_000, false), MercenariesRank::S);
        assert_eq!(MercenariesRank::from_score(140_000, false), MercenariesRank::SS);
        assert_eq!(MercenariesRank::from_score(219_999, true), MercenariesRank::S);
        assert_eq!(MercenariesRank::from_score(220_000, true), MercenariesRank::SS);
        assert_eq!(MercenariesRank::SS.skill_points(), 5000);
        assert_eq!(MercenariesRank::D.skill_points(), 200);

        let mut r = MercenariesRound::new();
        r.time_left = 2.0;
        r.kill(300);
        r.kill(300);
        assert_eq!(r.max_combo, 2);
        assert_eq!(r.combo_bonus_pending, 40);
        // Time expires while combo is still active -> commits pending bonus immediately.
        r.tick(2.5);
        assert!(r.is_over());
        assert_eq!(r.combo, 0);
        assert_eq!(r.combo_bonus_pending, 0);
        assert_eq!(r.score, 640);
        assert_eq!(r.max_combo, 2);
        assert_eq!(r.rank_solo(), MercenariesRank::D);
    }

    #[test]
    fn kill_quota_clears_round_and_awards_time_and_combo_bonus() {
        let mut r = MercenariesRound::for_quota(3);
        r.time_left = 50.0; // time_bonus = 50 * 200 = 10_000
        r.kill(300);
        r.kill(300);
        assert!(!r.cleared && !r.is_over());
        r.kill(300);
        assert!(r.cleared && r.is_over());
        // 3*300 base (900) + combo bonuses (0 + 40 + 100 = 140) + time bonus (10_000) = 11_040
        assert_eq!(r.score, 11_040);
        assert_eq!(r.combo_bonus_pending, 0);
        // Clock freezes once cleared.
        r.tick(5.0);
        assert_eq!(r.time_left, 50.0);
    }

    #[test]
    fn character_slots_pick_stp_entries() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
        let Ok(m) = MercenariesStage::load(&root, "s1200") else { return }; // assets not unpacked
        assert_eq!(m.starts.len(), 8);
        for c in 0..MERCENARIES_CHARACTERS.len() {
            assert_eq!(m.spawn_point(c), (m.starts[c].pos, m.starts[c].ang));
        }
        assert_eq!(m.spawn_point(8), m.spawn_point(0), "wraps");
    }

    #[test]
    fn s1200_loads_wave_scripts() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
        let Ok(m) = MercenariesStage::load(&root, "s1200") else { return };
        assert_eq!(m.wave_scripts.len(), 9);
        let emset = m.wave_scripts.iter().find(|(n, _)| n == "EmSet1200").expect("EmSet1200.fsm");
        assert_eq!(emset.1.root_cluster.nodes.len(), 8);
    }

    #[test]
    fn s1200_pickups_cover_time_combo_and_items() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
        let Ok(m) = MercenariesStage::load(&root, "s1200") else { return };
        let p = m.pickups();
        let times: Vec<f32> = p.iter().filter(|p| p.kind == MercenariesPickupKind::TimeBonus).map(|p| p.seconds).collect();
        assert_eq!(times.len(), 6);
        assert!(times.contains(&60.0) && times.contains(&90.0));
        assert_eq!(p.iter().filter(|p| p.kind == MercenariesPickupKind::ComboBonus).count(), 3);
        assert_eq!(p.iter().filter(|p| p.kind == MercenariesPickupKind::Item).count(), 25);
    }

    #[test]
    fn s1200_enemy_sets_parse_placements() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
        let Ok(m) = MercenariesStage::load(&root, "s1200") else { return };
        let em00 = m.enemies(Some("em00"));
        assert_eq!(em00.len(), 11);
        assert!(em00.iter().all(|e| e.unit_class == "uEm1000" && e.health == 700.0));
        assert_eq!(m.enemies(Some("em20")).len(), 1);
        assert_eq!(m.enemies(None).len(), 153);
    }

    #[test]
    fn round_combo_and_clock() {
        let mut r = MercenariesRound::new();
        assert_eq!(r.time_left, 120.0);
        r.kill(100);
        assert_eq!((r.kills, r.combo, r.score, r.combo_bonus_pending), (1, 1, 100, 0));
        r.kill(100);
        assert_eq!((r.kills, r.combo, r.score, r.combo_bonus_pending), (2, 2, 200, 40));
        r.tick(14.0);
        assert_eq!((r.combo, r.combo_bonus_pending), (2, 40));
        r.tick(1.0);
        assert_eq!((r.combo, r.score, r.combo_bonus_pending), (0, 240, 0));
        r.kill_scored(100, 1);
        r.kill_scored(100, 1);
        assert_eq!(r.combo_bonus_pending, 750, "bonus_type 1 column at 2 kills");
        r.tick(MercenariesRound::COMBO_WINDOW);
        assert_eq!((r.combo, r.score), (0, 1190));
        r.tick(1000.0);
        assert!(r.is_over());
        r.kill(100);
        assert_eq!(r.kills, 4, "no scoring after time-up");
    }

    #[test]
    fn combo_bonus_buff_floor_and_tiers() {
        let mut r = MercenariesRound::new();
        r.apply_combo_bonus();
        r.kill(100);
        assert_eq!(r.combo_bonus_pending, 1000, "active buff floors bonus at 1000");
        assert_eq!(combo_bonus_points(10, 0), 1000);
        assert_eq!(combo_bonus_points(10, 1), 6750);
        assert_eq!(combo_bonus_points(150, 0), 60000);
        r.tick(MercenariesRound::COMBO_BONUS_DURATION);
        assert_eq!(r.combo_bonus_timer, 0.0);
        assert_eq!(r.combo, 0);
        assert_eq!(r.score, 1100);
    }
}

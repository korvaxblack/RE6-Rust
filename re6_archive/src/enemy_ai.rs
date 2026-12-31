//! Tactical enemy AI, Mercenaries `AttackRights` token coordinator, and `EmSet1200.fsm` wave
//! spawner for `uEm1000` (J'avo).
//!
//! Grounded in `BH6.exe` + `s1200Soft` FSMs:
//! - `Attack_Control_0-20 / 21-40 / 41-80 / 81-120 / 121-150.fsm`: limits simultaneous melee
//!   attackers (`AttackRights`) based on Mercenaries kill band while non-holders circle/strafe.
//! - `EmSet1200.fsm` (`EnemyAdd`): `min_enemy_count = 7`, `add_enemy_count = 1`, `wait_timer = 0.75s`.
//! - `s1200.nav` (`NavMesh`): polygon-graph A* pathfinding around walls, pillars, and platforms.

use std::collections::VecDeque;

use crate::game_mode::MercenariesWaveStage;
use crate::nav::NavMesh;

/// Mercenaries intensity preset: Standard (`EmSet*.fsm` native counts) vs PC No Mercy horde mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MercenariesMode {
    /// Native `EmSet1200.fsm` schedule (`min_enemy_count` 4 -> 6 -> 7 -> 8 -> 9, AttackRights 2..=4).
    #[default]
    Standard,
    /// PC-exclusive Mercenaries No Mercy scaling (16 -> 20 -> 24 concurrent enemies, 0.35s cadence,
    /// AttackRights 3..=5).
    NoMercy,
}

/// Mercenaries `AttackRights` token coordinator (matches `Attack_Control_*.fsm` kill bands).
#[derive(Clone, Debug, Default)]
pub struct AttackRights {
    holders: Vec<u64>,
    pub mode: MercenariesMode,
    /// Global post-hit grace timer (seconds) preventing chain-stunlocks; verified against real RE6
    /// Rail Yard (`s1200`) No Mercy trace (first hit t=7.7s, second hit t=23.8s).
    pub global_cd: f32,
}

impl AttackRights {
    /// Advance the global post-hit grace timer.
    pub fn tick(&mut self, dt: f32) {
        self.global_cd = (self.global_cd - dt).max(0.0);
    }

    /// Trigger post-hit grace window after an enemy lands a hit on the player, releasing all
    /// current attack tokens so surrounding enemies circle/taunt instead of chain-hitting.
    pub fn on_player_hit(&mut self) {
        self.holders.clear();
        self.global_cd = match self.mode {
            MercenariesMode::Standard => 5.5,
            MercenariesMode::NoMercy => 4.5,
        };
    }

    /// Max simultaneous melee attackers for the current kill count (Standard Mercenaries).
    pub fn capacity_for_kills(kills: u32) -> usize {
        Self::capacity_for_kills_mode(kills, MercenariesMode::Standard)
    }

    /// Max simultaneous melee attackers for the current kill count and Mercenaries mode.
    /// Paced to match RE6 Mercenaries / No Mercy: opening wave lets 1-2 attack while the rest
    /// stalk, taunt, and encircle rather than dogpiling simultaneously.
    pub fn capacity_for_kills_mode(kills: u32, mode: MercenariesMode) -> usize {
        match mode {
            MercenariesMode::Standard => match kills {
                0..=10 => 1,
                11..=40 => 2,
                41..=80 => 3,
                _ => 4,
            },
            MercenariesMode::NoMercy => match kills {
                0..=20 => 2,
                21..=60 => 3,
                _ => 4,
            },
        }
    }

    pub fn holds(&self, id: u64) -> bool {
        self.holders.contains(&id)
    }

    /// Try to acquire an attack token for `id`. Returns true if already held or newly granted.
    pub fn try_acquire(&mut self, id: u64, kills: u32) -> bool {
        self.try_acquire_mode(id, kills, self.mode)
    }

    /// Try to acquire an attack token for `id` under `mode`.
    pub fn try_acquire_mode(&mut self, id: u64, kills: u32, mode: MercenariesMode) -> bool {
        if self.global_cd > 0.0 {
            return false;
        }
        if self.holders.contains(&id) {
            return true;
        }
        if self.holders.len() < Self::capacity_for_kills_mode(kills, mode) {
            self.holders.push(id);
            return true;
        }
        false
    }

    pub fn release(&mut self, id: u64) {
        self.holders.retain(|&h| h != id);
    }

    pub fn retain_alive<F: Fn(u64) -> bool>(&mut self, is_alive: F) {
        self.holders.retain(|&h| is_alive(h));
    }

    pub fn count(&self) -> usize {
        self.holders.len()
    }
}

/// High-level tactical decision emitted by [`EnemyAi::think`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AiIntent {
    Idle,
    Walk,
    Run,
    BackStep,
    StepL,
    StepR,
    /// Forward combat roll (`cEm1000ActRollF`, `BH6.exe 0x699f80`, `ghga` 16/17 + `gcca` 17).
    RollF,
    /// Lateral combat rolls (`cEm1000ActRollL`/`RollR`, `BH6.exe 0x69a080`/`0x69a410`, `ghga` 18/20).
    RollL,
    RollR,
    /// Blade guard stance (`cEm1000ActAtkOneHandGuard`, `BH6.exe 0x6a6680`, `gcca` 112/113).
    Guard,
    Taunt,
    RangedFire,
    /// Run-and-gun SMG burst (`cEm1000ActAtkMachineRunFire`, `BH6.exe 0x6a84e0`, `ghga 4 + 95`).
    RunFire,
    Attack { variant: u8 },
    /// Running blade lunge (`cEm1000ActAtkOneHandDash`, `BH6.exe 0x6a6480`, `gcca` slot 98).
    DashAttack,
}

/// High-level weapon class carried by an enemy, driving reach, hand grip, and ranged vs melee AI.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum EnemyWeaponClass {
    /// Unarmed brawler (`155 cm` melee reach).
    Unarmed,
    /// Machete / kama / stun rod / blade (`185 cm` melee reach).
    #[default]
    MeleeBlade,
    /// Handgun / assault rifle (`380..1500 cm` ranged burst, falls back to melee `< 260 cm`).
    Firearm,
}

/// Stage-specific AI tuning profile reflecting how Mercenaries arenas shape enemy behavior:
/// tight subway corridors (`s1200`), open industrial catwalks (`s1201`), or wide street blocks
/// (`s1202` Urban Chaos).
#[derive(Clone, Copy, Debug)]
pub struct StageAiProfile {
    /// Multiplier on stalking-ring min/max distances.
    pub ring_scale: f32,
    /// Sight awareness radius (cm).
    pub sight_dist: f32,
    /// Base cooldown between intimidation taunts (seconds).
    pub taunt_cd_base: f32,
    /// Multiplier on attack-ring engagement distance.
    pub aggro_scale: f32,
}

impl Default for StageAiProfile {
    fn default() -> Self {
        Self::for_stage("s1200")
    }
}

impl StageAiProfile {
    pub fn for_stage(stage_id: &str) -> Self {
        match stage_id.to_ascii_lowercase().as_str() {
            // Rail Yard (s1200): tight subway platforms & corridors, balanced taunts.
            "s1200" | "s1210" => Self {
                ring_scale: 0.92,
                sight_dist: 1950.0,
                taunt_cd_base: 5.2,
                aggro_scale: 1.05,
            },
            // Steel Beast: open multi-tier industrial walkways, wider flanking arcs & longer sightlines.
            "s1201" | "s1211" => Self {
                ring_scale: 1.15,
                sight_dist: 2450.0,
                taunt_cd_base: 6.8,
                aggro_scale: 0.95,
            },
            // Urban Chaos: open street with vehicles & buildings, wide encirclement & frequent street taunts.
            "s1202" | "s1212" => Self {
                ring_scale: 1.10,
                sight_dist: 2350.0,
                taunt_cd_base: 4.8,
                aggro_scale: 1.08,
            },
            _ => Self {
                ring_scale: 1.0,
                sight_dist: 2000.0,
                taunt_cd_base: 6.0,
                aggro_scale: 1.0,
            },
        }
    }
}

/// Output of one AI tick: desired locomotion/attack intent plus world-space facing & steer target.
#[derive(Clone, Copy, Debug)]
pub struct AiDecision {
    pub intent: AiIntent,
    /// World-space target yaw (radians, `+Z` forward, `dx.atan2(dz)`).
    pub target_yaw: f32,
    /// Optional lateral strafe velocity (cm/s, world XZ) when circling without an attack token.
    pub strafe_xz: [f32; 2],
}

/// Combat archetype derived from `cSetInfoEm1000.mWeaponId` and `mLife`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum EnemyArchetype {
    /// Fast, aggressive closer (`mWeaponId == 0x70100` or light `mLife <= 500`).
    Brawler,
    /// Balanced stalker/flanker (`mWeaponId == 0x70150` / `0x70156`).
    #[default]
    Skirmisher,
    /// Armored veteran (`mWeaponId == 0x70151/0x70152/0x70154` or `mLife >= 750`): higher poise & slower pace.
    Heavy,
}

impl EnemyArchetype {
    pub fn from_lot(weapon_id: u32, health: f32) -> Self {
        match weapon_id {
            0x70151 | 0x70152 | 0x70154 => Self::Heavy,
            0x70100 => Self::Brawler,
            _ if health >= 750.0 => Self::Heavy,
            _ if health <= 500.0 => Self::Brawler,
            _ => Self::Skirmisher,
        }
    }

    /// Poise threshold before knockdown.
    pub fn knockdown_poise(self) -> f32 {
        match self {
            Self::Brawler => 480.0,
            Self::Skirmisher => 550.0,
            Self::Heavy => 760.0,
        }
    }
}

/// Per-enemy tactical AI state (`uEm1000Intel`-inspired state machine + nav path).
#[derive(Clone, Debug)]
pub struct EnemyAi {
    pub aware: bool,
    pub archetype: EnemyArchetype,
    pub weapon_class: EnemyWeaponClass,
    pub stage_profile: StageAiProfile,
    /// Individual locomotion speed multiplier (`0.83..1.08`) so packs don't move in lockstep.
    pub speed_scale: f32,
    /// Cooldown before this enemy can perform another intimidation taunt (seconds).
    pub taunt_cd: f32,
    /// Cooldown before this enemy can perform another lateral combat dodge (`StepL`/`StepR`).
    pub evade_cd: f32,
    /// Cooldown before this enemy can raise blade `Guard` again (prevents guard-spam).
    pub guard_cd: f32,
    /// Brief gunfire-suppression timer (`2.2 s` on `on_hit`) keeping shooters moving/evading.
    pub suppression_t: f32,
    /// True when this enemy is currently outside the player's forward camera cone (flank ambush).
    pub behind_player: bool,
    pub waypoints: Vec<[f32; 3]>,
    pub repath_cd: f32,
    pub strafe_dir: f32,
    pub strafe_timer: f32,
    /// Alternates between active walking flank (`true`) and brief menacing stance pause (`false`).
    pub flanking: bool,
    pub attack_variant: u8,
    pub stagger_cd: f32,
    pub poise_damage: f32,
    /// Seconds spent holding an `AttackRights` token without landing a swing (prevents token deadlock).
    pub token_hold_t: f32,
    /// Stuck detector: last sampled XZ position, elapsed check timer, and tangential unstick timer.
    pub last_check_pos: [f32; 3],
    pub stuck_check_t: f32,
    pub unstick_t: f32,
}

impl EnemyAi {
    pub fn new(seed: u64) -> Self {
        Self::with_archetype(seed, EnemyArchetype::Skirmisher)
    }

    pub fn with_archetype(seed: u64, archetype: EnemyArchetype) -> Self {
        Self::with_profile(seed, archetype, StageAiProfile::default())
    }

    pub fn with_profile(seed: u64, archetype: EnemyArchetype, stage_profile: StageAiProfile) -> Self {
        Self::with_loadout(seed, archetype, EnemyWeaponClass::MeleeBlade, stage_profile)
    }

    pub fn with_loadout(
        seed: u64,
        archetype: EnemyArchetype,
        weapon_class: EnemyWeaponClass,
        stage_profile: StageAiProfile,
    ) -> Self {
        let jitter = ((seed.wrapping_mul(2654435761) >> 16) % 9) as f32 * 0.015; // 0.00..0.12
        let speed_scale = match archetype {
            EnemyArchetype::Brawler => 0.98 + jitter * 0.85,
            EnemyArchetype::Skirmisher => 0.89 + jitter * 0.85,
            EnemyArchetype::Heavy => 0.83 + jitter * 0.70,
        };
        Self {
            aware: false,
            archetype,
            weapon_class,
            stage_profile,
            speed_scale,
            taunt_cd: 2.2 + ((seed.wrapping_mul(13) % 7) as f32) * 0.65,
            evade_cd: 0.0,
            guard_cd: 0.0,
            suppression_t: 0.0,
            behind_player: false,
            waypoints: Vec::new(),
            repath_cd: (seed % 7) as f32 * 0.08,
            strafe_dir: if seed % 2 == 0 { 1.0 } else { -1.0 },
            strafe_timer: 1.8 + (seed % 5) as f32 * 0.40,
            flanking: seed % 3 != 0,
            attack_variant: (seed % 2) as u8,
            stagger_cd: 0.0,
            poise_damage: 0.0,
            token_hold_t: 0.0,
            last_check_pos: [0.0; 3],
            stuck_check_t: 0.0,
            unstick_t: 0.0,
        }
    }

    /// Alert this enemy (e.g. player entered sight/proximity, enemy took damage, or ally shouted).
    pub fn alert(&mut self) {
        self.aware = true;
    }

    /// Evaluate whether an incoming hit triggers knockdown, stagger, or super-armor ignore.
    /// Returns `Some(true)` for knockdown, `Some(false)` for normal stagger, `None` for super-armor.
    pub fn on_hit(&mut self, dmg: f32, headshot: bool) -> Option<bool> {
        self.aware = true;
        self.suppression_t = 2.2;
        self.poise_damage += if headshot { dmg * 1.35 } else { dmg };
        if self.poise_damage >= self.archetype.knockdown_poise() {
            self.poise_damage = 0.0;
            self.stagger_cd = 2.2;
            return Some(true); // Knockdown
        }
        if self.stagger_cd <= 0.0 || headshot {
            self.stagger_cd = 1.1;
            return Some(false); // Head/Body stagger
        }
        None
    }

    /// Tick timers and compute the tactical decision for this frame (default perception: clear LOS,
    /// not aimed at, zero ring repulsion).
    #[allow(clippy::too_many_arguments)]
    pub fn think(
        &mut self,
        id: u64,
        pos: [f32; 3],
        facing_yaw: f32,
        player_pos: [f32; 3],
        dt: f32,
        attack_cd: f32,
        kills: u32,
        nav: Option<&NavMesh>,
        rights: &mut AttackRights,
    ) -> AiDecision {
        self.think_tactical(id, pos, facing_yaw, player_pos, dt, attack_cd, kills, nav, rights, true, false, 0.0)
    }

    /// Tick timers and compute the tactical decision with live combat perception:
    /// - `has_los`: clear line-of-sight to player (gates `RangedFire` so gun J'avo flank around cover)
    /// - `aimed_at`: player is actively aiming a firearm at this enemy (triggers evasive flank juke)
    /// - `ring_repulsion`: angular pressure `[-1..+1]` from nearby allies around the player so packs
    ///   spread into a 360° encirclement instead of clumping on one side.
    #[allow(clippy::too_many_arguments)]
    pub fn think_tactical(
        &mut self,
        id: u64,
        pos: [f32; 3],
        facing_yaw: f32,
        player_pos: [f32; 3],
        dt: f32,
        attack_cd: f32,
        kills: u32,
        nav: Option<&NavMesh>,
        rights: &mut AttackRights,
        has_los: bool,
        aimed_at: bool,
        ring_repulsion: f32,
    ) -> AiDecision {
        self.think_combat(
            id,
            pos,
            facing_yaw,
            player_pos,
            dt,
            attack_cd,
            kills,
            nav,
            rights,
            has_los,
            aimed_at,
            ring_repulsion,
            false,
        )
    }

    /// Full combat AI tick with live perception plus `player_vulnerable` (true while the player is
    /// reloading, using a consumable, or downed in `dying`), suppressing idle taunts and sharpening
    /// token pressure.
    #[allow(clippy::too_many_arguments)]
    pub fn think_combat(
        &mut self,
        id: u64,
        pos: [f32; 3],
        facing_yaw: f32,
        player_pos: [f32; 3],
        dt: f32,
        attack_cd: f32,
        kills: u32,
        nav: Option<&NavMesh>,
        rights: &mut AttackRights,
        has_los: bool,
        aimed_at: bool,
        ring_repulsion: f32,
        player_vulnerable: bool,
    ) -> AiDecision {
        self.repath_cd = (self.repath_cd - dt).max(0.0);
        self.stagger_cd = (self.stagger_cd - dt).max(0.0);
        self.taunt_cd = (self.taunt_cd - dt).max(0.0);
        self.evade_cd = (self.evade_cd - dt).max(0.0);
        self.guard_cd = (self.guard_cd - dt).max(0.0);
        self.suppression_t = (self.suppression_t - dt).max(0.0);
        self.poise_damage = (self.poise_damage - dt * 65.0).max(0.0);
        self.unstick_t = (self.unstick_t - dt).max(0.0);
        self.strafe_timer -= dt;
        if self.strafe_timer <= 0.0 {
            self.flanking = !self.flanking;
            if self.flanking {
                self.strafe_dir = -self.strafe_dir;
                self.strafe_timer = 1.8 + ((id.wrapping_mul(31) % 7) as f32) * 0.25;
            } else {
                // Brief menacing stand-off pause before flanking again.
                self.strafe_timer = 0.65 + ((id.wrapping_mul(17) % 5) as f32) * 0.15;
            }
        }

        let dx = player_pos[0] - pos[0];
        let dy = player_pos[1] - pos[1];
        let dz = player_pos[2] - pos[2];
        let dist_xz = (dx * dx + dz * dz).sqrt();
        let yaw_to_player = dx.atan2(dz);

        // Sight / proximity awareness check.
        if !self.aware {
            let fwd_x = facing_yaw.sin();
            let fwd_z = facing_yaw.cos();
            let cos_fov = if dist_xz > 1e-3 { (dx * fwd_x + dz * fwd_z) / dist_xz } else { 1.0 };
            let in_sight = dist_xz < self.stage_profile.sight_dist && dy.abs() < 350.0 && cos_fov > 0.25;
            let in_proximity = dist_xz < 550.0 && dy.abs() < 260.0;
            if in_sight || in_proximity {
                self.aware = true;
            } else {
                rights.release(id);
                self.token_hold_t = 0.0;
                return AiDecision { intent: AiIntent::Idle, target_yaw: facing_yaw, strafe_xz: [0.0, 0.0] };
            }
        }

        // Stuck detection: if trying to advance from range and barely moving over 0.65 s,
        // force a fresh navmesh repath and apply a short tangential sidestep around the snag.
        if dist_xz > 190.0 {
            self.stuck_check_t += dt;
            if self.stuck_check_t >= 0.65 {
                let mdx = pos[0] - self.last_check_pos[0];
                let mdz = pos[2] - self.last_check_pos[2];
                if self.last_check_pos != [0.0; 3] && mdx * mdx + mdz * mdz < 22.0 * 22.0 {
                    self.repath_cd = 0.0;
                    self.unstick_t = 0.55;
                    self.strafe_dir = -self.strafe_dir;
                }
                self.last_check_pos = pos;
                self.stuck_check_t = 0.0;
            }
        } else {
            self.stuck_check_t = 0.0;
            self.last_check_pos = pos;
        }

        // Refresh navmesh path periodically when outside direct close-quarters range.
        if let Some(mesh) = nav {
            if self.repath_cd <= 0.0 && (dist_xz > 200.0 || dy.abs() > 90.0) {
                self.waypoints = mesh.find_path(pos, player_pos);
                self.repath_cd = 0.55;
            }
        }
        // Advance reached waypoints (strict 55 cm vertical tolerance so an enemy on the subway
        // tracks at y=0 never pops a y=100 platform climb-up waypoint before climbing onto it!).
        while let Some(&wp) = self.waypoints.first() {
            let wdx = wp[0] - pos[0];
            let wdz = wp[2] - pos[2];
            if wdx * wdx + wdz * wdz < 75.0 * 75.0 && (wp[1] - pos[1]).abs() < 55.0 {
                self.waypoints.remove(0);
            } else {
                break;
            }
        }

        // Steering target: next nav waypoint if far/different floor, else player directly.
        let steer_target = if dist_xz > 185.0 || dy.abs() > 90.0 {
            self.waypoints.first().copied().unwrap_or(player_pos)
        } else {
            player_pos
        };
        let sdx = steer_target[0] - pos[0];
        let sdz = steer_target[2] - pos[2];
        let mut steer_yaw = if sdx * sdx + sdz * sdz > 1.0 { sdx.atan2(sdz) } else { yaw_to_player };
        if self.unstick_t > 0.0 {
            steer_yaw += self.strafe_dir * 0.95;
        }

        // Ranged firearm engagement: gun-equipped J'avo stop at mid-range (`260..1500 cm`)
        // ONLY when line-of-sight is clear, firing bursts when holding an `AttackRights` token;
        // between bursts (or while waiting for a token) they hold their firing band instead of
        // suicidally marching into shotgun range, stepping back if crowded (`220..360 cm`),
        // flanking around cover when `!has_los`, and falling back to `cEm1000ActAtkGunBlow` when
        // rushed inside `< 220 cm`.
        if self.weapon_class == EnemyWeaponClass::Firearm && has_los && dy.abs() < 220.0 {
            if (260.0..=1500.0).contains(&dist_xz)
                && attack_cd <= 0.0
                && rights.try_acquire(id, kills)
            {
                self.token_hold_t = 0.0;
                // Native `cEm1000ActAtkMachineRunFire` (`BH6.exe 0x6a84e0`): agile Skirmisher
                // firearm J'avo (SMG) closing in at 340..760 cm can spray while advancing!
                if self.archetype != EnemyArchetype::Heavy
                    && (340.0..=760.0).contains(&dist_xz)
                    && id % 3 == 0
                {
                    return AiDecision {
                        intent: AiIntent::RunFire,
                        target_yaw: yaw_to_player,
                        strafe_xz: [0.0, 0.0],
                    };
                }
                return AiDecision {
                    intent: AiIntent::RangedFire,
                    target_yaw: yaw_to_player,
                    strafe_xz: [0.0, 0.0],
                };
            }
            let gun_hold_max = 1150.0 * self.stage_profile.ring_scale;
            if (220.0..=gun_hold_max).contains(&dist_xz) {
                if dist_xz < 360.0 {
                    return AiDecision {
                        intent: AiIntent::BackStep,
                        target_yaw: yaw_to_player,
                        strafe_xz: [0.0, 0.0],
                    };
                }
                if aimed_at && !rights.holds(id) {
                    self.flanking = true;
                    if ring_repulsion.abs() > 0.15 {
                        self.strafe_dir = ring_repulsion.signum();
                    }
                    if self.evade_cd <= 0.0 {
                        self.evade_cd = 3.2 + ((id.wrapping_mul(23) % 5) as f32) * 0.45;
                        let step = if self.strafe_dir >= 0.0 { AiIntent::StepL } else { AiIntent::StepR };
                        return AiDecision {
                            intent: step,
                            target_yaw: yaw_to_player,
                            strafe_xz: [0.0, 0.0],
                        };
                    }
                    let juke_yaw = yaw_to_player + self.strafe_dir * 1.18;
                    return AiDecision {
                        intent: AiIntent::Walk,
                        target_yaw: juke_yaw,
                        strafe_xz: [0.0, 0.0],
                    };
                }
                let spread_dir = if ring_repulsion.abs() > 0.20 {
                    ring_repulsion.signum()
                } else {
                    self.strafe_dir
                };
                if self.flanking || ring_repulsion.abs() > 0.25 || self.suppression_t > 0.0 {
                    let gun_mid = 680.0 * self.stage_profile.ring_scale;
                    let radial_bias = ((dist_xz - gun_mid) / 220.0).clamp(-0.30, 0.30);
                    let flank_yaw = yaw_to_player + spread_dir * (1.32 - radial_bias);
                    return AiDecision {
                        intent: AiIntent::Walk,
                        target_yaw: flank_yaw,
                        strafe_xz: [0.0, 0.0],
                    };
                }
                return AiDecision {
                    intent: AiIntent::Idle,
                    target_yaw: yaw_to_player,
                    strafe_xz: [0.0, 0.0],
                };
            }
        }

        // Attack token & melee engagement (only when on roughly the same floor).
        // Non-attackers hold a wider stalking ring (`250..460 cm`) and mostly *walk* menacingly
        // rather than all sprinting nonstop like 28 Days Later sprinters.
        let (attack_reach, lunge_reach) = match self.weapon_class {
            EnemyWeaponClass::MeleeBlade => (170.0, 188.0),
            EnemyWeaponClass::Unarmed | EnemyWeaponClass::Firearm => (148.0, 165.0),
        };
        let (base_min, base_max, base_run) = match self.archetype {
            EnemyArchetype::Brawler => (220.0, 380.0, 820.0),
            EnemyArchetype::Skirmisher => (260.0, 450.0, 1050.0),
            EnemyArchetype::Heavy => (250.0, 430.0, 1350.0),
        };
        let ring_min = base_min * self.stage_profile.ring_scale;
        let ring_max = base_max * self.stage_profile.ring_scale;
        let run_dist = base_run * self.stage_profile.ring_scale;
        let engage_dist = (ring_max + 40.0) * self.stage_profile.aggro_scale;

        if dy.abs() < 150.0 && dist_xz <= engage_dist && attack_cd <= 0.0 {
            let has_token = rights.try_acquire(id, kills);
            if has_token {
                self.token_hold_t += dt;
                // Distance-aware melee selection: fast close strike (`variant 1` / `Attack2`) inside
                // 125 cm, wider lunge/sweep (`variant 0` / `Attack`) at 125..lunge_reach.
                let reach = if dist_xz < 125.0 { attack_reach } else { lunge_reach };
                if dist_xz <= reach {
                    let variant = if dist_xz < 125.0 { 1 } else { self.attack_variant };
                    self.attack_variant = self.attack_variant.wrapping_add(1) % 2;
                    self.token_hold_t = 0.0;
                    return AiDecision {
                        intent: AiIntent::Attack { variant },
                        target_yaw: yaw_to_player,
                        strafe_xz: [0.0, 0.0],
                    };
                }
                // Running blade lunge (`cEm1000ActAtkOneHandDash`, `BH6.exe 0x6a6480`): when a
                // token-holding MeleeBlade J'avo is closing in at 195..285 cm with clear LOS,
                // commit to a lunging dash-slash instead of jogging the last meter.
                if self.weapon_class == EnemyWeaponClass::MeleeBlade
                    && has_los
                    && (195.0..=285.0).contains(&dist_xz)
                {
                    self.token_hold_t = 0.0;
                    return AiDecision {
                        intent: AiIntent::DashAttack,
                        target_yaw: yaw_to_player,
                        strafe_xz: [0.0, 0.0],
                    };
                }
                // Release stale token early (`1.4 s`) if still far (`> 360 cm`) or blocked for
                // `3.2 s`, so closer pack members (`< 220 cm`) immediately rotate in and strike.
                let base_hold = if dist_xz > 360.0 { 1.4 } else { 3.2 };
                let hold_limit = if player_vulnerable { base_hold * 0.75 } else { base_hold };
                if self.token_hold_t > hold_limit {
                    rights.release(id);
                    self.token_hold_t = 0.0;
                } else {
                    // Token holders sprint aggressively (`> 210 cm`, `> 185 cm` when player is
                    // vulnerable, or `> 160 cm` when flanking behind the player's camera cone).
                    let run_thresh = if self.behind_player {
                        160.0
                    } else if player_vulnerable {
                        185.0
                    } else {
                        210.0
                    };
                    return AiDecision {
                        intent: if dist_xz > run_thresh { AiIntent::Run } else { AiIntent::Walk },
                        target_yaw: steer_yaw,
                        strafe_xz: [0.0, 0.0],
                    };
                }
            }
        } else if dist_xz > ring_max + 80.0 || attack_cd > 0.0 || dy.abs() >= 150.0 {
            rights.release(id);
            self.token_hold_t = 0.0;
        }

        // Intelligent J'avo aim-evade: if the player aims directly at a non-token J'avo at
        // close-mid range, trigger an authentic `StepL`/`StepR` combat sidestep when off cooldown
        // (matching `cEm1000ActStepL`/`StepR`), otherwise juke laterally while walking.
        if aimed_at && dy.abs() < 150.0 && (210.0..=720.0).contains(&dist_xz) && !rights.holds(id) {
            self.flanking = true;
            if ring_repulsion.abs() > 0.15 {
                self.strafe_dir = ring_repulsion.signum();
            }
            if self.evade_cd <= 0.0 {
                self.evade_cd = 3.2 + ((id.wrapping_mul(23) % 5) as f32) * 0.45;
                // Native `cEm1000ActAtkOneHandGuard` (`BH6.exe 0x6a6680`, `gcca 112/113`): blade
                // J'avo aimed at in close-mid range can raise their weapon to deflect body shots.
                if self.weapon_class == EnemyWeaponClass::MeleeBlade
                    && self.guard_cd <= 0.0
                    && has_los
                    && (220.0..=520.0).contains(&dist_xz)
                    && id % 4 == 1
                {
                    self.guard_cd = 6.5;
                    return AiDecision {
                        intent: AiIntent::Guard,
                        target_yaw: yaw_to_player,
                        strafe_xz: [0.0, 0.0],
                    };
                }
                // Native `cEm1000ActRollF` (`BH6.exe 0x699f80`, `ghga 16/17` + `gcca 17`): agile
                // melee J'avo aimed at in mid-close range (`300..520 cm`) can roll diagonally
                // forward to close distance evasively instead of always side-stepping.
                if self.weapon_class != EnemyWeaponClass::Firearm
                    && self.archetype != EnemyArchetype::Heavy
                    && has_los
                    && (300.0..=520.0).contains(&dist_xz)
                    && id % 3 == 0
                {
                    return AiDecision {
                        intent: AiIntent::RollF,
                        target_yaw: yaw_to_player + self.strafe_dir * 0.45,
                        strafe_xz: [0.0, 0.0],
                    };
                }
                // Native `cEm1000ActRollL`/`RollR` (`0x69a080`/`0x69a410`, `ghga 18/20`): agile
                // J'avo mix full lateral combat rolls with `StepL`/`StepR` sidesteps.
                if self.archetype != EnemyArchetype::Heavy
                    && (240.0..=620.0).contains(&dist_xz)
                    && id % 2 == 0
                {
                    let roll = if self.strafe_dir >= 0.0 { AiIntent::RollL } else { AiIntent::RollR };
                    return AiDecision {
                        intent: roll,
                        target_yaw: yaw_to_player,
                        strafe_xz: [0.0, 0.0],
                    };
                }
                let step = if self.strafe_dir >= 0.0 { AiIntent::StepL } else { AiIntent::StepR };
                return AiDecision {
                    intent: step,
                    target_yaw: yaw_to_player,
                    strafe_xz: [0.0, 0.0],
                };
            }
            let juke_yaw = yaw_to_player + self.strafe_dir * 1.18;
            return AiDecision {
                intent: AiIntent::Walk,
                target_yaw: juke_yaw,
                strafe_xz: [0.0, 0.0],
            };
        }

        // Non-attacker inside combat ring: maintain spacing and actively walk along a flank arc
        // (never ice-skating sideways in Idle), alternating with brief menacing pauses & taunts.
        if dy.abs() < 150.0 && dist_xz <= ring_max {
            let eff_ring_min = if self.behind_player { ring_min * 0.85 } else { ring_min };
            if dist_xz < eff_ring_min {
                return AiDecision {
                    intent: AiIntent::BackStep,
                    target_yaw: yaw_to_player,
                    strafe_xz: [0.0, 0.0],
                };
            }
            // Angular encirclement: if allies are crowded on one side, actively walk toward the
            // open flank around the player to form a 360° ring.
            let spread_dir = if ring_repulsion.abs() > 0.20 {
                ring_repulsion.signum()
            } else {
                self.strafe_dir
            };
            if self.flanking || ring_repulsion.abs() > 0.35 {
                // Tangential orbit with gentle radial centering toward mid-ring.
                let mid = (eff_ring_min + ring_max) * 0.5;
                let radial_bias = ((dist_xz - mid) / 140.0).clamp(-0.35, 0.35);
                let flank_yaw = yaw_to_player + spread_dir * (1.28 - radial_bias);
                return AiDecision {
                    intent: AiIntent::Walk,
                    target_yaw: flank_yaw,
                    strafe_xz: [0.0, 0.0],
                };
            }
            // Non-attacker pausing inside the combat ring: periodically taunt/threaten the player
            // (suppressed when the player is vulnerable or facing away).
            if self.taunt_cd <= 0.0 && !player_vulnerable && !self.behind_player {
                self.taunt_cd = self.stage_profile.taunt_cd_base + ((id.wrapping_mul(29) % 7) as f32) * 0.65;
                return AiDecision {
                    intent: AiIntent::Taunt,
                    target_yaw: yaw_to_player,
                    strafe_xz: [0.0, 0.0],
                };
            }
            return AiDecision {
                intent: AiIntent::Idle,
                target_yaw: yaw_to_player,
                strafe_xz: [0.0, 0.0],
            };
        }

        // Mid-range intimidation taunt before closing in (non-token holders only).
        if dy.abs() < 120.0
            && dist_xz > ring_max
            && dist_xz < ring_max + 240.0
            && self.taunt_cd <= 0.0
            && !rights.holds(id)
            && !player_vulnerable
        {
            self.taunt_cd = self.stage_profile.taunt_cd_base + 2.0 + ((id.wrapping_mul(19) % 5) as f32) * 0.7;
            return AiDecision {
                intent: AiIntent::Taunt,
                target_yaw: yaw_to_player,
                strafe_xz: [0.0, 0.0],
            };
        }

        // Approach via navmesh: only sprint when genuinely far (`> run_dist`) or on another floor;
        // inside mid-range, stalk forward at a menacing RE6 Walk pace!
        let intent = if dist_xz > run_dist || dy.abs() > 180.0 {
            AiIntent::Run
        } else {
            AiIntent::Walk
        };
        AiDecision { intent, target_yaw: steer_yaw, strafe_xz: [0.0, 0.0] }
    }
}

/// Candidate enemy spawn from a Mercenaries `.lot` set.
#[derive(Clone, Debug)]
pub struct WaveSpawnEntry {
    pub position: [f32; 3],
    pub angle: [f32; 3],
    pub order: u8,
    pub scale: [f32; 3],
    pub health: f32,
    pub stem: String,
    /// Bitmask of `<id>_emNN.lot` set indices sharing this spawn point (`1 << NN`, or `0` if unknown).
    pub set_mask: u64,
    /// Native `cSetInfoEm1000.mWeaponId` (`0x70100`, `0x70150`, `0x70156`, etc.).
    pub weapon_id: u32,
    /// Native `cSetInfoEm1000.mMontageNo` (`u32::MAX` = random).
    pub montage_no: u32,
}

/// Mercenaries wave spawner driven by `EmSet*.fsm`'s `EnemyAdd` stages (`min_enemy_count`,
/// `wait_timer`, `stock_group` bitmask over `emNN.lot`), with spatial deduplication, navmesh
/// reachability + path-distance scoring, recent-spawn cooldowns, enemy-separation checks, angular
/// spread, and Standard vs No Mercy mode scaling.
#[derive(Clone, Debug)]
pub struct WaveDirector {
    pub pool: Vec<WaveSpawnEntry>,
    pub stages: Vec<MercenariesWaveStage>,
    pub mode: MercenariesMode,
    pub cursor: usize,
    pub spawn_timer: f32,
    pub total_spawned: usize,
    pub elapsed: f32,
    recent_spawns: VecDeque<([f32; 3], f32)>,
}

impl WaveDirector {
    pub fn new(pool: Vec<WaveSpawnEntry>) -> Self {
        Self::with_stages(pool, Vec::new(), MercenariesMode::Standard)
    }

    pub fn with_stages(
        pool: Vec<WaveSpawnEntry>,
        stages: Vec<MercenariesWaveStage>,
        mode: MercenariesMode,
    ) -> Self {
        // Deduplicate near-identical `.lot` placements (within 100 cm) while merging their
        // `set_mask` bits so stacked sets stay eligible under every `stock_group` without
        // biasing spawn selection toward a single coordinate.
        let mut unique: Vec<WaveSpawnEntry> = Vec::with_capacity(pool.len());
        for entry in pool {
            if let Some(existing) = unique.iter_mut().find(|u| {
                let dx = u.position[0] - entry.position[0];
                let dy = u.position[1] - entry.position[1];
                let dz = u.position[2] - entry.position[2];
                dx * dx + dz * dz < 100.0 * 100.0 && dy.abs() < 80.0 && u.stem == entry.stem
            }) {
                existing.set_mask |= entry.set_mask;
            } else {
                unique.push(entry);
            }
        }
        Self {
            pool: unique,
            stages,
            mode,
            cursor: 0,
            spawn_timer: 0.0,
            total_spawned: 0,
            elapsed: 0.0,
            recent_spawns: VecDeque::new(),
        }
    }

    /// Active `EmSet*.fsm` wave stage for the current kill count and elapsed round time.
    pub fn active_stage(&self, kills: u32) -> Option<&MercenariesWaveStage> {
        if self.stages.is_empty() {
            return None;
        }
        let idx = if kills == 0 && self.elapsed < 3.0 {
            0
        } else if kills < 5 {
            1
        } else if kills < 15 {
            2
        } else if kills < 30 {
            3
        } else if kills < 55 {
            4
        } else {
            5
        };
        Some(&self.stages[idx.min(self.stages.len() - 1)])
    }

    /// Target live enemy count for the current kill count and mode.
    /// Standard Mercenaries follows `EmSet1200.fsm` (`4 -> 6 -> 7 -> 8 -> 9`, scaling up to 12);
    /// No Mercy ramps smoothly from 10 -> 20 concurrent active enemies as kills build.
    pub fn target_active_for(&self, kills: u32) -> usize {
        let base = self
            .active_stage(kills)
            .map(|s| s.min_active)
            .unwrap_or_else(|| Self::target_active(kills));
        match self.mode {
            MercenariesMode::Standard => (base + (kills / 30) as usize).min(12),
            MercenariesMode::NoMercy => (base + 6 + (kills / 12) as usize).min(20),
        }
    }

    /// Initial enemy count to seed on round start (calm opening wave; reinforcements trickle in).
    pub fn initial_spawn_count(&self) -> usize {
        match self.mode {
            MercenariesMode::Standard => self.stages.first().map_or(4, |s| s.min_active.clamp(4, 5)),
            MercenariesMode::NoMercy => 8,
        }
    }

    /// Fallback target live enemy count when no `EmSet*.fsm` stages are loaded.
    pub fn target_active(kills: u32) -> usize {
        (7 + (kills / 15) as usize).min(12)
    }

    /// Pick the best spatially diverse, navmesh-reachable spawn point given current player
    /// position, player forward direction (XZ unit vector), currently alive enemy positions,
    /// optional `EmSet*.fsm` `stock_group` bitmask, and optional stage [`NavMesh`].
    pub fn pick_spawn(
        &mut self,
        player_pos: [f32; 3],
        player_fwd: [f32; 2],
        active_positions: &[[f32; 3]],
        stock_group: u64,
        nav: Option<&NavMesh>,
    ) -> Option<WaveSpawnEntry> {
        if self.pool.is_empty() {
            return None;
        }
        // Expire recent spawn cooldowns older than 14 seconds.
        while self.recent_spawns.front().is_some_and(|(_, t)| self.elapsed - *t > 14.0) {
            self.recent_spawns.pop_front();
        }
        let n = self.pool.len();
        let min_sep = if self.mode == MercenariesMode::NoMercy { 180.0 } else { 260.0 };

        // Try filtering by `stock_group` first; if no reachable candidate matches near the player
        // (e.g. player spawned far from `em00`), widen to all sets so the arena never starves.
        let passes: &[bool] = if stock_group != 0 { &[true, false] } else { &[false] };
        let mut best: Option<(usize, f32)> = None;
        for &filter_group in passes {
            for step in 0..n {
                let idx = (self.cursor + step) % n;
                let entry = &self.pool[idx];
                if filter_group && entry.set_mask != 0 && (entry.set_mask & stock_group) == 0 {
                    continue;
                }
                let p = entry.position;
                let dx = p[0] - player_pos[0];
                let dy = p[1] - player_pos[1];
                let dz = p[2] - player_pos[2];
                let d_xz = (dx * dx + dz * dz).sqrt();
                let max_xz = if nav.is_some() { 4200.0 } else { 2800.0 };
                if !(850.0..=max_xz).contains(&d_xz) {
                    continue;
                }
                // Never stack on top of an already-alive enemy.
                let min_enemy_d2 = active_positions
                    .iter()
                    .map(|ep| {
                        let ex = p[0] - ep[0];
                        let ey = p[1] - ep[1];
                        let ez = p[2] - ep[2];
                        ex * ex + ey * ey + ez * ez
                    })
                    .fold(f32::INFINITY, f32::min);
                if min_enemy_d2 < min_sep * min_sep {
                    continue;
                }
                // When a navmesh is loaded, require a complete navigable route to the player and
                // score by real walkable path distance (not misleading straight-line XZ across floors).
                let mut score = if let Some(mesh) = nav {
                    let Some(path_len) = mesh.path_distance(p, player_pos) else {
                        continue;
                    };
                    if path_len > 4800.0 {
                        continue;
                    }
                    (path_len - 1650.0).abs() + dy.abs() * 0.6
                } else {
                    (d_xz - 1250.0).abs() + dy.abs() * 3.0
                };
                // Penalize spawning directly in front of the player's camera at close range.
                let dir_x = dx / d_xz.max(1.0);
                let dir_z = dz / d_xz.max(1.0);
                let fwd_dot = dir_x * player_fwd[0] + dir_z * player_fwd[1];
                if fwd_dot > 0.78 && d_xz < 1200.0 {
                    score += 900.0;
                }
                // Strongly penalize recently used spawn spots so waves arrive from varied corridors.
                for &(rp, rt) in &self.recent_spawns {
                    let rx = p[0] - rp[0];
                    let rz = p[2] - rp[2];
                    let rd = (rx * rx + rz * rz).sqrt();
                    if rd < 450.0 {
                        let freshness = (1.0 - (self.elapsed - rt) / 14.0).clamp(0.0, 1.0);
                        score += 1800.0 * freshness * (1.0 - rd / 450.0);
                    }
                }
                // Encourage angular spread around the player relative to already-alive enemies.
                for ep in active_positions {
                    let edx = ep[0] - player_pos[0];
                    let edz = ep[2] - player_pos[2];
                    let ed = (edx * edx + edz * edz).sqrt();
                    if ed > 1.0 {
                        let cos_ang = dir_x * (edx / ed) + dir_z * (edz / ed);
                        if cos_ang > 0.85 {
                            score += 320.0 * (cos_ang - 0.85) / 0.15;
                        }
                    }
                }
                if best.is_none_or(|(_, bs)| score < bs) {
                    best = Some((idx, score));
                }
            }
            if best.is_some() {
                break;
            }
        }
        let chosen = best.map(|(i, _)| i).unwrap_or(self.cursor % n);
        self.cursor = (chosen + 1) % n;
        self.total_spawned += 1;
        let entry = self.pool[chosen].clone();
        self.recent_spawns.push_back((entry.position, self.elapsed));
        Some(entry)
    }

    /// Tick wave timer and return the next spatially diverse spawn entry if active enemies are
    /// below target.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        dt: f32,
        active_count: usize,
        kills: u32,
        player_pos: [f32; 3],
        player_fwd: [f32; 2],
        active_positions: &[[f32; 3]],
        nav: Option<&NavMesh>,
    ) -> Option<WaveSpawnEntry> {
        self.elapsed += dt;
        let target = self.target_active_for(kills);
        if self.pool.is_empty() || active_count >= target {
            return None;
        }
        self.spawn_timer -= dt;
        if self.spawn_timer > 0.0 {
            return None;
        }
        let (wait_timer, stock_group) = self
            .active_stage(kills)
            .map(|s| (s.wait_timer, s.stock_group))
            .unwrap_or((0.75, 0));
        self.spawn_timer = match self.mode {
            MercenariesMode::Standard => wait_timer.clamp(0.75, 1.50),
            MercenariesMode::NoMercy => wait_timer.clamp(0.85, 1.25),
        };
        self.pick_spawn(player_pos, player_fwd, active_positions, stock_group, nav)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attack_rights_respects_kill_band_capacity() {
        let mut rights = AttackRights::default();
        assert!(rights.try_acquire(1, 0));
        assert!(!rights.try_acquire(2, 0)); // cap 1 for opening 0..=10 kills
        assert!(rights.try_acquire(2, 15)); // cap 2 for 11..=40 kills
        assert!(rights.try_acquire(3, 50)); // cap 3 for 41..=80 kills
        rights.release(1);
        assert_eq!(rights.count(), 2);

        // No Mercy starts at cap 2 for 0..=20 kills, 3 for 21..=60.
        let mut nm = AttackRights { mode: MercenariesMode::NoMercy, ..Default::default() };
        assert!(nm.try_acquire(1, 0));
        assert!(nm.try_acquire(2, 0));
        assert!(!nm.try_acquire(3, 0));
        assert!(nm.try_acquire(3, 25));
    }

    #[test]
    fn non_token_holder_walks_flank_instead_of_idle_ice_skating() {
        let mut rights = AttackRights::default();
        assert!(rights.try_acquire(1, 0));
        let mut ai = EnemyAi::new(4); // seed 4 -> flanking = true
        ai.alert();
        let dec = ai.think(4, [0.0, 0.0, 320.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights);
        assert_eq!(dec.intent, AiIntent::Walk);
        assert_eq!(dec.strafe_xz, [0.0, 0.0]);
    }

    #[test]
    fn poise_accumulates_to_knockdown() {
        let mut ai = EnemyAi::new(1);
        assert_eq!(ai.on_hit(200.0, false), Some(false)); // first stagger
        assert_eq!(ai.on_hit(200.0, false), None);        // super-armor during stagger_cd
        assert_eq!(ai.on_hit(200.0, false), Some(true));  // poise >= 550 -> knockdown
    }

    #[test]
    fn wave_director_spreads_spawns_and_respects_timer() {
        let pool = vec![
            WaveSpawnEntry { position: [1000.0, 0.0, 0.0], angle: [0.0; 3], order: 0, scale: [1.0; 3], health: 700.0, stem: "em1000".into(), set_mask: 1, weapon_id: 0x70156, montage_no: u32::MAX },
            WaveSpawnEntry { position: [1010.0, 0.0, 0.0], angle: [0.0; 3], order: 0, scale: [1.0; 3], health: 700.0, stem: "em1000".into(), set_mask: 2, weapon_id: 0x70150, montage_no: u32::MAX }, // duplicate within 100 cm -> merges set_mask
            WaveSpawnEntry { position: [-1100.0, 0.0, 0.0], angle: [0.0; 3], order: 0, scale: [1.0; 3], health: 700.0, stem: "em1000".into(), set_mask: 1, weapon_id: 0x70100, montage_no: u32::MAX },
            WaveSpawnEntry { position: [0.0, 0.0, -1200.0], angle: [0.0; 3], order: 0, scale: [1.0; 3], health: 700.0, stem: "em1000".into(), set_mask: 4, weapon_id: 0x70151, montage_no: u32::MAX },
        ];
        let mut dir = WaveDirector::new(pool);
        assert_eq!(dir.pool.len(), 3, "near-duplicate .lot spawn should be deduplicated");
        assert_eq!(dir.pool[0].set_mask, 3, "merged set_mask preserves both sets");
        let first = dir.tick(0.016, 0, 0, [0.0, 0.0, 0.0], [0.0, 1.0], &[], None).unwrap();
        assert!(dir.tick(0.1, 1, 0, [0.0, 0.0, 0.0], [0.0, 1.0], &[first.position], None).is_none()); // wait_timer 0.75s
        let second = dir.tick(0.7, 1, 0, [0.0, 0.0, 0.0], [0.0, 1.0], &[first.position], None).unwrap();
        let dx = second.position[0] - first.position[0];
        let dz = second.position[2] - first.position[2];
        assert!(dx * dx + dz * dz > 500.0 * 500.0, "second spawn must not clump on first");
        assert!(dir.tick(1.0, 7, 0, [0.0, 0.0, 0.0], [0.0, 1.0], &[], None).is_none()); // at cap 7
    }

    #[test]
    fn firearm_enemy_fires_at_range_and_melees_up_close() {
        let mut rights = AttackRights::default();
        let mut ai = EnemyAi::with_loadout(
            7,
            EnemyArchetype::Skirmisher,
            EnemyWeaponClass::Firearm,
            StageAiProfile::for_stage("s1200"),
        );
        ai.alert();
        let far = ai.think(7, [0.0, 0.0, 900.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights);
        assert_eq!(far.intent, AiIntent::RangedFire);
        let close = ai.think(7, [0.0, 0.0, 140.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights);
        assert!(matches!(close.intent, AiIntent::Attack { .. }));
    }

    #[test]
    fn non_token_holder_taunts_and_stage_profiles_differ() {
        let mut rights = AttackRights::default();
        assert!(rights.try_acquire(1, 0));
        let mut ai = EnemyAi::with_profile(3, EnemyArchetype::Skirmisher, StageAiProfile::for_stage("s1202"));
        ai.alert();
        ai.flanking = false;
        ai.taunt_cd = 0.0;
        let dec = ai.think(3, [0.0, 0.0, 340.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights);
        assert_eq!(dec.intent, AiIntent::Taunt);
        assert!(ai.taunt_cd > 4.0, "taunt must set cooldown");
        assert!(StageAiProfile::for_stage("s1202").ring_scale > StageAiProfile::for_stage("s1200").ring_scale);
    }

    #[test]
    fn wave_director_no_mercy_scales_higher_than_standard() {
        let stages = vec![
            MercenariesWaveStage { name: "Em_Add0".into(), min_active: 4, add_count: 1, wait_timer: 1.0, stock_group: 1 },
            MercenariesWaveStage { name: "Em_Add1-4".into(), min_active: 6, add_count: 1, wait_timer: 0.75, stock_group: 31 },
        ];
        let std_dir = WaveDirector::with_stages(Vec::new(), stages.clone(), MercenariesMode::Standard);
        let nm_dir = WaveDirector::with_stages(Vec::new(), stages, MercenariesMode::NoMercy);
        assert_eq!(std_dir.target_active_for(0), 4);
        assert_eq!(nm_dir.target_active_for(0), 10);
        assert!(nm_dir.initial_spawn_count() > std_dir.initial_spawn_count());
    }

    #[test]
    fn firearm_enemy_requires_los_and_aimed_at_javo_jukes() {
        let mut rights = AttackRights::default();
        let mut gun_ai = EnemyAi::with_loadout(
            9,
            EnemyArchetype::Skirmisher,
            EnemyWeaponClass::Firearm,
            StageAiProfile::for_stage("s1200"),
        );
        gun_ai.alert();
        // Blocked LOS: must advance instead of firing into a wall.
        let blocked = gun_ai.think_tactical(
            9, [0.0, 0.0, 800.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, false, false, 0.0,
        );
        assert_ne!(blocked.intent, AiIntent::RangedFire);
        // Aimed-at non-token J'avo breaks out of Idle and jukes laterally.
        assert!(rights.try_acquire(1, 0));
        let mut javo = EnemyAi::new(2);
        javo.alert();
        javo.flanking = false;
        let evade = javo.think_tactical(
            2, [0.0, 0.0, 340.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, true, 0.5,
        );
        assert!(matches!(evade.intent, AiIntent::StepL | AiIntent::StepR | AiIntent::RollL | AiIntent::RollR | AiIntent::Walk));
    }

    #[test]
    fn firearm_enemy_closes_dead_zone_and_falls_back_to_gun_blow() {
        let mut rights = AttackRights::default();
        let mut ai = EnemyAi::with_loadout(
            11,
            EnemyArchetype::Heavy,
            EnemyWeaponClass::Firearm,
            StageAiProfile::for_stage("s1200"),
        );
        ai.alert();
        // Inside 260..380 cm range with clear LOS: engages RangedFire (triggers RangedAim -> RangedFire).
        let mid = ai.think_tactical(
            11, [0.0, 0.0, 300.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, false, 0.0,
        );
        assert_eq!(mid.intent, AiIntent::RangedFire);
        // Inside melee reach (< 165 cm): falls back to close-quarters Attack (cEm1000ActAtkGunBlow).
        let cqc = ai.think_tactical(
            11, [0.0, 0.0, 140.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, false, 0.0,
        );
        assert!(matches!(cqc.intent, AiIntent::Attack { .. }));
    }

    #[test]
    fn melee_blade_token_holder_triggers_dash_attack_at_lunge_range() {
        let mut rights = AttackRights::default();
        let mut ai = EnemyAi::with_loadout(
            5,
            EnemyArchetype::Skirmisher,
            EnemyWeaponClass::MeleeBlade,
            StageAiProfile::for_stage("s1200"),
        );
        ai.alert();
        let lunge = ai.think_tactical(
            5, [0.0, 0.0, 240.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, false, 0.0,
        );
        assert_eq!(lunge.intent, AiIntent::DashAttack);
    }

    #[test]
    fn firearm_enemy_holds_midrange_band_on_cooldown_and_steps_back_when_crowded() {
        let mut rights = AttackRights::default();
        let mut ai = EnemyAi::with_loadout(
            13,
            EnemyArchetype::Heavy,
            EnemyWeaponClass::Firearm,
            StageAiProfile::for_stage("s1200"),
        );
        ai.alert();
        // On burst cooldown at 700 cm with clear LOS: holds firing band (flanks or idles)
        // instead of marching straight into melee range.
        ai.flanking = false;
        let hold = ai.think_combat(
            13, [0.0, 0.0, 700.0], 0.0, [0.0, 0.0, 0.0], 0.016, 1.5, 0, None, &mut rights, true, false, 0.0, false,
        );
        assert_eq!(hold.intent, AiIntent::Idle);
        // Crowded at 300 cm on cooldown: backs up to re-establish range.
        let back = ai.think_combat(
            13, [0.0, 0.0, 300.0], 0.0, [0.0, 0.0, 0.0], 0.016, 1.5, 0, None, &mut rights, true, false, 0.0, false,
        );
        assert_eq!(back.intent, AiIntent::BackStep);
    }

    #[test]
    fn player_vulnerable_suppresses_taunts_and_sharpens_token_pressure() {
        let mut rights = AttackRights::default();
        assert!(rights.try_acquire(1, 0));
        let mut non_holder = EnemyAi::with_profile(3, EnemyArchetype::Skirmisher, StageAiProfile::for_stage("s1202"));
        non_holder.alert();
        non_holder.flanking = false;
        non_holder.taunt_cd = 0.0;
        let dec = non_holder.think_combat(
            3, [0.0, 0.0, 340.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, false, 0.0, true,
        );
        assert_ne!(dec.intent, AiIntent::Taunt, "must not stand around taunting while player reloads/heals");

        // Token holder at 195 cm walks normally, but sprints when player is vulnerable.
        let mut holder = EnemyAi::with_loadout(
            1,
            EnemyArchetype::Skirmisher,
            EnemyWeaponClass::Unarmed,
            StageAiProfile::for_stage("s1200"),
        );
        holder.alert();
        let normal = holder.think_combat(
            1, [0.0, 0.0, 195.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, false, 0.0, false,
        );
        assert_eq!(normal.intent, AiIntent::Walk);
        let aggro = holder.think_combat(
            1, [0.0, 0.0, 195.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, false, 0.0, true,
        );
        assert_eq!(aggro.intent, AiIntent::Run);
    }

    #[test]
    fn aimed_at_javo_can_trigger_forward_combat_roll() {
        let mut rights = AttackRights::default();
        assert!(rights.try_acquire(1, 0));
        let mut javo = EnemyAi::with_loadout(
            6,
            EnemyArchetype::Skirmisher,
            EnemyWeaponClass::MeleeBlade,
            StageAiProfile::for_stage("s1200"),
        );
        javo.alert();
        let roll = javo.think_combat(
            6, [0.0, 0.0, 400.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, true, 0.0, false,
        );
        assert_eq!(roll.intent, AiIntent::RollF);
    }

    #[test]
    fn aimed_at_blade_javo_raises_guard_and_agile_javo_rolls_laterally() {
        let mut rights = AttackRights::default();
        assert!(rights.try_acquire(99, 0));
        let mut blade = EnemyAi::with_loadout(
            5, // 5 % 4 == 1 -> Guard
            EnemyArchetype::Skirmisher,
            EnemyWeaponClass::MeleeBlade,
            StageAiProfile::for_stage("s1200"),
        );
        blade.alert();
        let guard = blade.think_combat(
            5, [0.0, 0.0, 350.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, true, 0.0, false,
        );
        assert_eq!(guard.intent, AiIntent::Guard);

        let mut agile = EnemyAi::with_loadout(
            4, // 4 % 2 == 0, 4 % 3 != 0, 4 % 4 != 1 -> RollL/RollR
            EnemyArchetype::Brawler,
            EnemyWeaponClass::Unarmed,
            StageAiProfile::for_stage("s1200"),
        );
        agile.alert();
        let roll = agile.think_combat(
            4, [0.0, 0.0, 420.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, true, 0.0, false,
        );
        assert!(matches!(roll.intent, AiIntent::RollL | AiIntent::RollR));
    }

    #[test]
    fn smg_skirmisher_can_trigger_run_and_gun_fire() {
        let mut rights = AttackRights::default();
        let mut smg = EnemyAi::with_loadout(
            6, // 6 % 3 == 0
            EnemyArchetype::Skirmisher,
            EnemyWeaponClass::Firearm,
            StageAiProfile::for_stage("s1200"),
        );
        smg.alert();
        let dec = smg.think_combat(
            6, [0.0, 0.0, 520.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, false, 0.0, false,
        );
        assert_eq!(dec.intent, AiIntent::RunFire);
    }

    #[test]
    fn blade_guard_respects_cooldown_and_firearms_spread_into_crossfire() {
        let mut rights = AttackRights::default();
        assert!(rights.try_acquire(99, 0));
        let mut blade = EnemyAi::with_loadout(
            5,
            EnemyArchetype::Skirmisher,
            EnemyWeaponClass::MeleeBlade,
            StageAiProfile::for_stage("s1200"),
        );
        blade.alert();
        let first = blade.think_combat(
            5, [0.0, 0.0, 350.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, true, 0.0, false,
        );
        assert_eq!(first.intent, AiIntent::Guard);
        assert!(blade.guard_cd > 5.0, "guard must set cooldown");
        blade.evade_cd = 0.0;
        let second = blade.think_combat(
            5, [0.0, 0.0, 350.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, true, 0.0, false,
        );
        assert_ne!(second.intent, AiIntent::Guard, "must not guard-spam during guard_cd");

        // Stacked firearm J'avo on burst cooldown with ring_repulsion > 0.25 fans out laterally.
        let mut shooter = EnemyAi::with_loadout(
            13,
            EnemyArchetype::Heavy,
            EnemyWeaponClass::Firearm,
            StageAiProfile::for_stage("s1200"),
        );
        shooter.alert();
        shooter.flanking = false;
        let crossfire = shooter.think_combat(
            13, [0.0, 0.0, 700.0], 0.0, [0.0, 0.0, 0.0], 0.016, 1.5, 0, None, &mut rights, true, false, 0.30, false,
        );
        assert_eq!(crossfire.intent, AiIntent::Walk);
    }

    #[test]
    fn behind_player_ambush_and_gunfire_suppression_sharpen_ai() {
        let mut rights = AttackRights::default();
        assert!(rights.try_acquire(1, 0));
        // Token holder behind the player's camera cone sprints even at 175 cm (normal walks < 210).
        let mut ambusher = EnemyAi::with_loadout(
            1,
            EnemyArchetype::Skirmisher,
            EnemyWeaponClass::Unarmed,
            StageAiProfile::for_stage("s1200"),
        );
        ambusher.alert();
        ambusher.behind_player = true;
        let dec = ambusher.think_combat(
            1, [0.0, 0.0, 175.0], 0.0, [0.0, 0.0, 0.0], 0.016, 0.0, 0, None, &mut rights, true, false, 0.0, false,
        );
        assert_eq!(dec.intent, AiIntent::Run);

        // Suppressed firearm J'avo refuses to Idle in its hold band and repositions laterally.
        let mut shooter = EnemyAi::with_loadout(
            13,
            EnemyArchetype::Heavy,
            EnemyWeaponClass::Firearm,
            StageAiProfile::for_stage("s1200"),
        );
        shooter.alert();
        shooter.flanking = false;
        let _ = shooter.on_hit(40.0, false);
        assert!(shooter.suppression_t > 1.5);
        let sup = shooter.think_combat(
            13, [0.0, 0.0, 700.0], 0.0, [0.0, 0.0, 0.0], 0.016, 1.5, 0, None, &mut rights, true, false, 0.0, false,
        );
        assert_eq!(sup.intent, AiIntent::Walk);
    }
}

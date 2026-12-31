//! Data-driven action requests for Bevy gameplay layers.
//!
//! Input adapters publish [`ActionRequest`] events; a [`PlayerAction`] component holds the active
//! action and the highest-priority pending request. Animation-specific code resolves action IDs
//! through its own catalog, so this module stays independent of a particular animation backend.

use std::collections::HashMap;

use bevy::prelude::{Component, Entity, Event};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ActionId(pub u16);

/// Aim-release continuation for cover weapon-ready actions 172/261.
pub fn cover_ready_exit(stage_table: u16, signed_4e84: i32) -> ActionId {
    match stage_table {
        0x226 => ActionId(496),
        0x227 if signed_4e84 >= 0 => ActionId(504),
        0x227 => ActionId(35),
        _ => ActionId(35),
    }
}

pub const PRONE_READY: ActionId = ActionId(427);
pub const PRONE_MOVE: ActionId = ActionId(428);
pub const PRONE_FIRE: ActionId = ActionId(433);
pub const PRONE_RELOAD: ActionId = ActionId(434);
pub const PRONE_FIRE_VARIANTS: [ActionId; 4] =
    [ActionId(423), ActionId(424), ActionId(425), ActionId(426)];
pub const PRONE_EQUIPMENT: [ActionId; 4] =
    [ActionId(435), ActionId(436), ActionId(437), ActionId(438)];
/// Aim-held side/back dives into prone (`FUN_00a48d80` flags 2/4/8; evaluator `FUN_00abf710`).
pub const DIVE_ACTIONS: [ActionId; 3] = [ActionId(420), ActionId(421), ActionId(422)];
/// Forward aim dive (`pl_act_sliding` row 413): `FUN_00a5ae90` selector 0x80 from the ready/fire
/// evaluators on req[411]; slide evaluator `FUN_00abf930`.
pub const FORWARD_DIVE: ActionId = ActionId(413);
pub const PRONE_ROLLS: [ActionId; 4] = [ActionId(429), ActionId(430), ActionId(431), ActionId(432)];

/// Native direction cones (`0xac4646`, sPlayer +0x5c/+0x60); angles are facing-relative degrees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProneDirection {
    Forward,
    Backward,
    Right,
    Left,
}

pub fn prone_direction(magnitude: f32, angle: f32) -> Option<ProneDirection> {
    if !magnitude.is_finite() || !angle.is_finite() || magnitude < 0.4 {
        return None;
    }
    let angle = (angle + 180.0).rem_euclid(360.0) - 180.0;
    Some(if angle.abs() < 70.0 {
        ProneDirection::Forward
    } else if angle.abs() > 135.0 {
        ProneDirection::Backward
    } else if angle >= 0.0 {
        ProneDirection::Right
    } else {
        ProneDirection::Left
    })
}

/// `0xac5da5`: fresh full-tilt direction (power >= 0.7, cone timer <= 0.1 s) requests a
/// turn/roll. Held/half-tilt input scoots (428). The backward 429 request excludes dash.
/// Forward 430 is the reversal request consumed by 429 (`0xab2ef0`), not a fresh evade.
pub fn prone_locomotion_request(
    magnitude: f32,
    direction: Option<ProneDirection>,
    direction_age: f32,
    dash: bool,
) -> ActionId {
    if magnitude >= 0.7 && (0.0..=0.1).contains(&direction_age) {
        match direction {
            Some(ProneDirection::Backward) if !dash => return PRONE_ROLLS[0],
            Some(ProneDirection::Right) => return PRONE_ROLLS[2],
            Some(ProneDirection::Left) => return PRONE_ROLLS[3],
            _ => {}
        }
    }
    if direction.is_some() {
        PRONE_MOVE
    } else {
        PRONE_READY
    }
}

/// Native table `0x178dfa0`: encoded motion ids, *not* A-bank clip indices.
pub fn prone_roll_motion(action: ActionId, mirrored: bool) -> Option<usize> {
    Some(match action.0 {
        429 => 0x122, // B34/35
        430 => 0x120, // B32/33
        431 => {
            if mirrored {
                170
            } else {
                168
            }
        }
        432 => {
            if mirrored {
                168
            } else {
                170
            }
        }
        _ => return None,
    })
}

pub fn is_prone_action(action: ActionId) -> bool {
    (423..=438).contains(&action.0)
}

pub fn is_low_posture_action(action: ActionId) -> bool {
    matches!(action.0, 392 | 411 | 413 | 415 | 420..=422 | 461..=465 | 688..=691)
        || is_prone_action(action)
        || matches!(action.0, 588 | 590)
}

/// Action 434 recovery exits. `hp_state_one` is the evaluator's exact state==1 predicate;
/// `can_stand` is an explicit viewer-side approximation of the native stand gate.
pub fn prone_reload_transition(
    aim: bool,
    hp_state_one: bool,
    bleedout_active: bool,
    can_stand: bool,
    turn_right: bool,
    turn_left: bool,
    finished: bool,
) -> Option<ActionId> {
    if !aim {
        if hp_state_one && bleedout_active {
            return Some(ActionId(688));
        }
        return can_stand.then_some(ActionId(449));
    }
    if !hp_state_one {
        if turn_right {
            return Some(PRONE_ROLLS[2]);
        }
        if turn_left {
            return Some(PRONE_ROLLS[3]);
        }
    }
    if finished { Some(PRONE_READY) } else { None }
}

/// Shared evaluator order for actions 416/423–426/433. Equipment destinations are resolved by
/// the caller; movement booleans are ordered 430, 429, 431, 432 as in the native callback.
pub fn prone_fire_transition(
    eligible: bool,
    weapon_change: Option<ActionId>,
    request_41: Option<ActionId>,
    request_42: Option<ActionId>,
    movement_requests: [bool; 4],
    finished: bool,
    aim: bool,
    can_stand: bool,
) -> Option<ActionId> {
    if eligible {
        if let Some(action) = weapon_change.or(request_41).or(request_42) {
            return Some(action);
        }
        if let Some(index) = movement_requests.iter().position(|&requested| requested) {
            return Some(
                [
                    PRONE_ROLLS[1],
                    PRONE_ROLLS[0],
                    PRONE_ROLLS[2],
                    PRONE_ROLLS[3],
                ][index],
            );
        }
    }
    if finished {
        if aim {
            Some(PRONE_READY)
        } else {
            can_stand.then_some(ActionId(449))
        }
    } else {
        None
    }
}

/// Resolve action 434 with the state-selected get-up variant instead of the legacy 449 fallback.
pub fn prone_reload_transition_to(
    aim: bool,
    hp_state_one: bool,
    bleedout_active: bool,
    can_stand: bool,
    turn_right: bool,
    turn_left: bool,
    finished: bool,
    get_up: ActionId,
) -> Option<ActionId> {
    prone_reload_transition(
        aim,
        hp_state_one,
        bleedout_active,
        can_stand,
        turn_right,
        turn_left,
        finished,
    )
    .map(|next| if next == ActionId(449) { get_up } else { next })
}

/// Resolve prone-fire completion using the same native get-up selector.
pub fn prone_fire_transition_to(
    eligible: bool,
    weapon_change: Option<ActionId>,
    request_41: Option<ActionId>,
    request_42: Option<ActionId>,
    movement_requests: [bool; 4],
    finished: bool,
    aim: bool,
    can_stand: bool,
    get_up: ActionId,
) -> Option<ActionId> {
    prone_fire_transition(
        eligible,
        weapon_change,
        request_41,
        request_42,
        movement_requests,
        finished,
        aim,
        can_stand,
    )
    .map(|next| if next == ActionId(449) { get_up } else { next })
}

/// Shared completion callback for low-posture equipment actions 435–438.
pub fn prone_equipment_transition(finished: bool, continue_motion: bool) -> Option<ActionId> {
    finished.then_some(if continue_motion {
        ActionId(456)
    } else {
        PRONE_READY
    })
}

/// Completion routing for prone turns 461–465; 462/463 resume prone locomotion.
pub fn prone_turn_transition(current: ActionId, finished: bool) -> Option<ActionId> {
    if !finished || !(461..=465).contains(&current.0) {
        return None;
    }
    Some(if matches!(current.0, 462 | 463) {
        PRONE_MOVE
    } else {
        ActionId(456)
    })
}

pub const GET_UP_ACTIONS: [ActionId; 4] =
    [ActionId(446), ActionId(447), ActionId(448), ActionId(449)];
pub const STUMBLE_ACTIONS: [ActionId; 3] = [ActionId(670), ActionId(671), ActionId(672)];
pub const DAMAGE_LYING_ACTIONS: [ActionId; 2] = [ActionId(588), ActionId(590)];
pub const DAMAGE_REACTION_ACTIONS: [ActionId; 26] = [
    ActionId(585),
    ActionId(586),
    ActionId(593),
    ActionId(594),
    ActionId(595),
    ActionId(602),
    ActionId(603),
    ActionId(604),
    ActionId(614),
    ActionId(615),
    ActionId(616),
    ActionId(617),
    ActionId(618),
    ActionId(619),
    ActionId(620),
    ActionId(621),
    ActionId(622),
    ActionId(623),
    ActionId(624),
    ActionId(625),
    ActionId(626),
    ActionId(627),
    ActionId(647),
    ActionId(648),
    ActionId(686),
    ActionId(687),
];
pub const CRITICAL_DOWN_ACTIONS: [ActionId; 4] =
    [ActionId(688), ActionId(689), ActionId(690), ActionId(691)];

/// `FUN_00a5ae10`: native get-up family selection from HP and `player+0x4e78` bit 2.
pub fn select_get_up_action(hp: i16, action_state_4e78: u32) -> ActionId {
    let selector = action_state_4e78 & (1 << 2) != 0;
    match (hp < 2, selector) {
        (true, true) => ActionId(449),
        (true, false) => ActionId(448),
        (false, true) => ActionId(447),
        (false, false) => ActionId(446),
    }
}

/// Get-up evaluator order: reselection, event-31 handoff, then variant-specific completion.
pub fn get_up_transition(
    current: ActionId,
    action_state_4e68: u32,
    action_state_4e78: u32,
    event31: bool,
    selected: ActionId,
    finished: bool,
) -> Option<ActionId> {
    if matches!(current.0, 446 | 448)
        && action_state_4e68 & (1 << 29) != 0
        && action_state_4e78 & (1 << 2) != 0
    {
        return Some(selected);
    }
    if event31 && action_state_4e78 & (1 << 14) != 0 {
        return Some(ActionId(1));
    }
    if finished {
        Some(if matches!(current.0, 446 | 448) {
            ActionId(0)
        } else {
            ActionId(4)
        })
    } else {
        None
    }
}

/// Completion-only recovery for stumble variants 670–672.
pub fn stumble_transition(current: ActionId, finished: bool) -> Option<ActionId> {
    (finished && STUMBLE_ACTIONS.contains(&current)).then_some(if current == ActionId(672) {
        ActionId(8)
    } else {
        ActionId(4)
    })
}

/// Low byte returned by native `FUN_00a4a9e0(1)`; its gameplay field meanings remain unknown.
/// The ordered comparison intentionally preserves x86 `COMISS`/`JBE` behavior for NaN.
pub fn native_mode1_predicate_al(field_4f68: f32, state_301c: u32) -> u8 {
    if field_4f68 > 5.0 {
        return 0;
    }
    u8::from(state_301c & (1 << 18) == 0)
}

/// Pure player branch table for damage-lying actions 588/590. `can_stand` remains an explicit
/// viewer snapshot input; the native mode-1 byte predicate is separately modeled above until its
/// two raw fields are available from the playback snapshot.
pub fn damage_lying_transition(
    current: ActionId,
    action_state_4e68: u32,
    can_stand: bool,
    aim: bool,
    request_741: bool,
    request_488: bool,
    finished: bool,
) -> Option<ActionId> {
    if !DAMAGE_LYING_ACTIONS.contains(&current) {
        return None;
    }
    let variant = u16::from(action_state_4e68 & (1 << 5) != 0);
    if action_state_4e68 & (1 << 29) != 0 && aim {
        return Some(ActionId(585 + variant));
    }
    if action_state_4e68 & (1 << 30) != 0 && can_stand {
        if request_741 {
            return Some(ActionId(701 + variant));
        }
        if request_488 {
            return Some(ActionId(591 + variant));
        }
    }
    if finished && action_state_4e68 & (1 << 28) != 0 {
        if can_stand {
            Some(ActionId(591 + variant))
        } else if variant != 0 {
            Some(ActionId(456))
        } else {
            Some(PRONE_READY)
        }
    } else {
        None
    }
}

/// Shared player damage-reaction callback. The event gate's request priority is native; event
/// timing and the native stand predicate are caller inputs rather than inferred clip semantics.
pub fn damage_reaction_transition(
    event31: bool,
    action_state_4e68: u32,
    requests: [bool; 6], // 429, 431, 432, 461, 464, 465
    aim: bool,
    can_stand: bool,
    finished: bool,
) -> Option<ActionId> {
    let extended = action_state_4e68 & (1 << 5) != 0;
    if event31 {
        if requests[0] {
            return Some(ActionId(429));
        }
        let (offset, count) = if extended { (3, 3) } else { (1, 2) };
        if let Some(index) = requests[offset..offset + count].iter().position(|&v| v) {
            return Some(
                [
                    ActionId(429),
                    ActionId(431),
                    ActionId(432),
                    ActionId(461),
                    ActionId(464),
                    ActionId(465),
                ][offset + index],
            );
        }
    }
    if !finished || action_state_4e68 & (1 << 28) == 0 {
        return None;
    }
    Some(if !extended && !aim && !can_stand {
        ActionId(587)
    } else if extended {
        ActionId(456)
    } else {
        PRONE_READY
    })
}

/// Dying/crawl/turn evaluator for actions 688–691. Request 59's linked-object path is deliberately
/// omitted; the remaining branches are self-contained player action transitions.
pub fn critical_down_transition(
    current: ActionId,
    hp_state_one: bool,
    bleedout_active: bool,
    aim: bool,
    fire: bool,
    request_689: bool,
    request_690: bool,
    finished: bool,
    get_up: ActionId,
) -> Option<ActionId> {
    match current {
        ActionId(688) => {
            if aim {
                Some(ActionId(691))
            } else if !hp_state_one || !bleedout_active {
                Some(get_up)
            } else if fire {
                Some(ActionId(392))
            } else if request_690 {
                Some(ActionId(690))
            } else if request_689 {
                Some(ActionId(689))
            } else {
                None
            }
        }
        ActionId(689) => {
            if hp_state_one && bleedout_active && request_690 {
                Some(ActionId(690))
            } else if !hp_state_one || !bleedout_active || aim || !request_689 {
                Some(ActionId(688))
            } else {
                None
            }
        }
        ActionId(690) if finished => Some(ActionId(688)),
        ActionId(691) if finished => Some(PRONE_READY),
        _ => None,
    }
}

pub const DAMAGE_UPPER_ACTIONS: [ActionId; 1] = [ActionId(607)];
pub const UPPER_REACTION_ACTIONS: [ActionId; 6] = [
    ActionId(680),
    ActionId(681),
    ActionId(682),
    ActionId(683),
    ActionId(684),
    ActionId(685),
];
pub const DAMAGE_CONTACT_ACTIONS: [ActionId; 3] = [ActionId(663), ActionId(664), ActionId(665)];
pub const REACTION_EX_ACTIONS: [ActionId; 2] = [ActionId(675), ActionId(676)];
pub const REACTION_M_ACTIONS: [ActionId; 1] = [ActionId(673)];
pub const DAMAGE_STICKING_ACTIONS: [ActionId; 2] = [ActionId(652), ActionId(653)];
pub const EXTENDED_READY_ACTIONS: [ActionId; 1] = [ActionId(656)];

#[derive(Clone, Copy, Debug, Default)]
pub struct GunEmplacementObjectSnapshot {
    pub object_present: bool,
    pub dti_ancestor_matched: bool,
    pub object_32a4_nonzero: bool,
    pub object_3139_nonzero: bool,
    pub object_313c_bit0: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GunEmplacementDecision {
    pub next: Option<ActionId>,
    /// The native virtual target at vtable +0x1b8 has no modeled recipient/effect in the viewer.
    pub invoke_object_method_1b8: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ActionEvaluatorSnapshot {
    pub action_state_4e74: u32,
    pub gun_emplacement: GunEmplacementObjectSnapshot,
    pub gun_emplacement_request_84: bool,
    pub gun_emplacement_request_1511: bool,
    pub mode_flags: u32,
    pub request_4a5: bool,
    pub request_601: bool,
    pub keep_sticking: bool,
    pub sticking_end: bool,
    pub fire_ready: bool,
    pub reload_after_fire: bool,
    pub weapon_change_requested: bool,
    pub mode_change_requested: bool,
}

/// Static-only transition model for BH6 actions 486/487. Request 487 is the firing request;
/// completion bit 28 is intentionally absent because neither native evaluator tests it.
pub fn gun_emplacement_transition(
    current: ActionId,
    action_state_4e74: u32,
    action_state_4e78: u32,
    request_487: bool,
    request_84: bool,
    request_1511: bool,
    object: GunEmplacementObjectSnapshot,
) -> Option<GunEmplacementDecision> {
    if !matches!(current.0, 486 | 487) {
        return None;
    }

    let target_context =
        object.object_present && object.dti_ancestor_matched && object.object_32a4_nonzero;
    if !target_context && action_state_4e74 & (1 << 2) != 0 && action_state_4e78 & (1 << 8) == 0 {
        return Some(GunEmplacementDecision {
            next: Some(ActionId(485)),
            invoke_object_method_1b8: false,
        });
    }

    let object_predicate =
        object.object_present && object.object_3139_nonzero && object.object_313c_bit0;
    if current == ActionId(486) {
        let next = if request_487 && !object_predicate {
            Some(ActionId(487))
        } else if object.dti_ancestor_matched && request_84 {
            Some(ActionId(491))
        } else {
            None
        };
        return Some(GunEmplacementDecision {
            next,
            invoke_object_method_1b8: next.is_none()
                && request_487
                && !request_1511
                && object_predicate,
        });
    }

    Some(GunEmplacementDecision {
        next: if request_487 && !object_predicate {
            None
        } else {
            Some(ActionId(486))
        },
        invoke_object_method_1b8: false,
    })
}

pub fn damage_sticking_transition(
    current: ActionId,
    event31: bool,
    finished: bool,
    snapshot: ActionEvaluatorSnapshot,
) -> Option<ActionId> {
    let modes = snapshot.mode_flags;
    if current == ActionId(653) && snapshot.sticking_end {
        return Some(ActionId(654));
    }
    if current == ActionId(652) && event31 {
        if modes & 1 != 0 && snapshot.request_4a5 {
            if snapshot.keep_sticking {
                return None;
            }
            return Some(if modes & 0x200 != 0 {
                ActionId(656)
            } else {
                ActionId(655)
            });
        }
        if modes & 0x20 != 0 && snapshot.request_601 {
            return Some(ActionId(662));
        }
    }
    if current == ActionId(653) {
        if modes & 1 != 0 && snapshot.request_4a5 {
            return Some(if modes & 0x200 != 0 {
                ActionId(656)
            } else {
                ActionId(655)
            });
        }
        if modes & 0x20 != 0 && snapshot.request_601 {
            return Some(ActionId(662));
        }
        return None;
    }
    (current == ActionId(652) && finished).then_some(ActionId(653))
}

pub fn extended_weapon_ready_transition(
    snapshot: ActionEvaluatorSnapshot,
    requests: [bool; 5], // 36, 37, 38, 41, 34
) -> Option<ActionId> {
    let modes = snapshot.mode_flags;
    if snapshot.sticking_end {
        return Some(ActionId(654));
    }
    if modes & 2 != 0 && requests[0] {
        if snapshot.fire_ready {
            return Some(ActionId(658));
        }
        if modes & 0x10 != 0 && snapshot.reload_after_fire {
            return Some(ActionId(659));
        }
    }
    if modes & 0x10 != 0 && requests[1] {
        return Some(ActionId(659));
    }
    if modes & 4 != 0 && requests[2] && snapshot.weapon_change_requested {
        return Some(ActionId(660));
    }
    if modes & 8 != 0 && requests[3] && snapshot.mode_change_requested {
        return Some(ActionId(661));
    }
    (!requests[4]).then_some(ActionId(653))
}

/// Map only the context-free completion branch; selector/cover routes stay unresolved.
pub fn context_free_walk_transition(
    current: ActionId,
    action_state_4e68: u32,
    request_0: bool,
    walk_to_wait_eligible: bool,
    finished: bool,
) -> Option<ActionId> {
    if !(DAMAGE_CONTACT_ACTIONS.contains(&current)
        || REACTION_EX_ACTIONS.contains(&current)
        || REACTION_M_ACTIONS.contains(&current))
        || !finished
        || action_state_4e68 & ((1 << 12) | (1 << 13)) != 0
    {
        return None;
    }
    Some(if request_0 && walk_to_wait_eligible {
        ActionId(1)
    } else {
        ActionId(4)
    })
}

/// Damage-upper action 607 returns to walk-to-wait 1 or wait 0 when context bits are clear.
pub fn upper_reaction_transition(
    current: ActionId,
    action_state_4e68: u32,
    finished: bool,
) -> Option<ActionId> {
    if !UPPER_REACTION_ACTIONS.contains(&current) || !finished {
        return None;
    }
    Some(if action_state_4e68 & (1 << 2) != 0 {
        ActionId(87)
    } else {
        ActionId(129)
    })
}

pub fn damage_upper_transition(
    current: ActionId,
    action_state_4e68: u32,
    request_0: bool,
    walk_to_wait_eligible: bool,
    finished: bool,
) -> Option<ActionId> {
    if !DAMAGE_UPPER_ACTIONS.contains(&current)
        || !finished
        || action_state_4e68 & ((1 << 12) | (1 << 13)) != 0
    {
        return None;
    }
    Some(if request_0 && walk_to_wait_eligible {
        ActionId(1)
    } else {
        ActionId(0)
    })
}

/// Whether an action's evaluator owns layer 0 in the viewer, even when its native clip is unknown.
pub fn is_player_evaluator_body_action(action: ActionId) -> bool {
    GET_UP_ACTIONS.contains(&action)
        || STUMBLE_ACTIONS.contains(&action)
        || DAMAGE_LYING_ACTIONS.contains(&action)
        || DAMAGE_STICKING_ACTIONS.contains(&action)
        || EXTENDED_READY_ACTIONS.contains(&action)
        || DAMAGE_UPPER_ACTIONS.contains(&action)
        || UPPER_REACTION_ACTIONS.contains(&action)
        || REACTION_M_ACTIONS.contains(&action)
        || DAMAGE_REACTION_ACTIONS.contains(&action)
        || CRITICAL_DOWN_ACTIONS.contains(&action)
        || DAMAGE_CONTACT_ACTIONS.contains(&action)
        || REACTION_EX_ACTIONS.contains(&action)
        || (461..=465).contains(&action.0)
        || matches!(action.0, 1 | 9..=10 | 12 | 15 | 18 | 21..=23 | 66 | 77..=78 | 0x8000 | 85 | 87 | 91..=105 | 127 | 129 | 131 | 133..=146 | 171..=173 | 175 | 179 | 453 | 486..=487 | 666 | 701 | 702)
}

/// Whether two input edges fall within a configured quick-action window.
pub fn within_window(first: f32, second: f32, window: f32) -> bool {
    window >= 0.0 && (first - second).abs() <= window
}

/// A request targets an actor and optionally selects an animation-table variant.
#[derive(Clone, Copy, Debug, Event)]
pub struct ActionRequest {
    pub actor: Entity,
    pub action: ActionId,
    pub variant: u8,
}

/// Select the first cover-loop dive request in native evaluator order (420, 421, 422),
/// independent of event arrival order. Request 420's selector/context branches are state-specific.
pub fn cover_dive_request(
    requests: &[ActionRequest],
    actor: Entity,
    sampled_context_mask: u32,
    context_result: u32,
) -> Option<ActionId> {
    let requested = |id| {
        requests
            .iter()
            .any(|request| request.actor == actor && request.action == ActionId(id))
    };
    if requested(420) {
        return Some(if sampled_context_mask & 0x48 != 0 {
            ActionId(131)
        } else {
            match context_result {
                0x119 => ActionId(270),
                0x11a => ActionId(268),
                _ => ActionId(420),
            }
        });
    }
    [421, 422]
        .into_iter()
        .find(|&id| requested(id))
        .map(ActionId)
}

/// Native common request arbiter `FUN_00ab5a30` (called first by back-step 21–23 `0x00ab76d0`).
/// Returns the winning uPlIntel request index (`req[id] = uPlIntel+0x484+id`), which is the action
/// id the viewer requests for every modeled row except req[9], which dispatches action 10 (33 ready, 37 reload, 381 melee, 411 slide, …).
/// Branch order and current-action guards are verbatim from the decompile. Requests 50 and 168/169
/// are returned as request markers (50 is quick shot, routed by `QuickShotTable`, not a playable
/// row); `quick_shot_ammo` is `FUN_00a52240() > 0` and `grenade_mode` is
/// `FUN_00a43650(0) != 0 && FUN_00cc71a0() == 0x2000`. `low_cover` is the action selected by
/// the `req[127]` (`+0x503`) spatial fallthrough: native calls `FUN_00a684e0(8)`, which raises
/// 127 or 128 according to the cover-edge probe, so the caller passes whichever its probe chose
/// (None when it has no cover producer at all).
/// `ready_veto` is `FUN_00a443e0` (weapon object `+0x46c8` query; false when no weapon object).
pub fn common_request_arbiter(
    requested: &dyn Fn(u16) -> bool,
    current: ActionId,
    flags_4e68: u32,
    phase_5048: i32,
    ready_veto: bool,
    quick_shot_ammo: bool,
    grenade_mode: bool,
    low_cover: Option<ActionId>,
) -> Option<ActionId> {
    let cur = current.0;
    // `req[127]` (`+0x503`) bypasses the whole chain and runs the spatial cover helper with
    // selector 8; the helper is side-effecting, so the caller supplies its 127/128 result.
    if requested(127) {
        return low_cover;
    }
    let win = |id: u16, allowed: bool| (allowed && requested(id)).then_some(ActionId(id));
    let not_in = |ids: &[u16]| !ids.contains(&cur);
    let first = |candidates: &[(u16, bool)]| {
        candidates
            .iter()
            .find_map(|&(id, allowed)| win(id, allowed))
    };
    if let Some(hit) = first(&[(38, true), (61, true), (59, true)]) {
        return Some(hit);
    }
    if flags_4e68 & (1 << 8) == 0 {
        let hit = first(&[
            (41, true),
            (27, cur != 27),
            (3, cur != 3),
            (26, not_in(&[26, 27, 21])),
            (29, not_in(&[29, 27, 21])),
            (30, not_in(&[30, 27, 21])),
            (31, not_in(&[31, 27, 21])),
            (32, not_in(&[32, 27, 21])),
            (675, not_in(&[675, 27])),
            (678, not_in(&[678, 27])),
            (610, not_in(&[610, 617, 27])),
        ]);
        if hit.is_some() {
            return hit;
        }
    }
    if let Some(hit) = first(&[
        (676, not_in(&[676, 27])),
        (9, cur != 9),
        (10, cur != 10),
        (411, true),
        (85, true),
        (84, cur != 84),
    ]) {
        // Both req[9] and req[10] reach `FUN_00a479b0` with a nonzero third argument (1/2),
        // which requests action 10; action 9 is never chosen here.
        return Some(if hit == ActionId(9) {
            ActionId(10)
        } else {
            hit
        });
    }
    if cur != 37 {
        // `FUN_00a4a980`: current action 4 with `+0x5048` phase 10 or 12 blocks back-step entry.
        let walk_phase_block = cur == 4 && matches!(phase_5048, 10 | 12);
        let walk_excluded = [4, 26, 27, 29, 30, 31, 32, 676, 675, 610, 678, 617];
        let hit = first(&[
            (21, cur != 21 && !walk_phase_block),
            (50, quick_shot_ammo),
            (168, grenade_mode),
            (169, grenade_mode),
            (33, flags_4e68 & (1 << 2) == 0 && !ready_veto),
            (56, true),
            (8, not_in(&[8, 27])),
            (4, not_in(&walk_excluded) && !requested(8) && !requested(21)),
            (37, true),
            (2, true),
        ]);
        if hit.is_some() {
            return hit;
        }
    }
    first(&[(381, true), (483, true), (42, true)])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionAnimation {
    AimBegin {
        clip: usize,
        loop_clip: usize,
    },
    UpperClip {
        clip: usize,
    },
    AimEnd {
        clip: usize,
    },
    Fire {
        clip: usize,
        loop_clip: usize,
    },
    ActionBankMotion {
        motion: usize,
    },
    /// Paired layer-0 body motion (native `set_paired_body_motion`): the even lower clip with root
    /// motion plus its odd upper sibling. Layer 2 is released, so the pair drives the whole body
    /// (slide/prone family). `clip` is a native motion id: low byte = clip, high byte = A/B bank.
    BodyMotion {
        clip: usize,
        blend_frames: u8,
    },
    /// Paired body motion with an observed non-default native playback rate (in thousandths).
    BodyMotionRate {
        clip: usize,
        blend_frames: u8,
        rate_milli: u16,
    },
    /// A stateful action whose animation is driven elsewhere or intentionally omitted in the viewer.
    StateOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionLifetime {
    OneShot,
    Looping,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptPolicy {
    Never,
    HigherPriority,
    Always,
}

#[derive(Clone, Copy, Debug)]
pub struct ActionDefinition {
    pub priority: u8,
    pub lifetime: ActionLifetime,
    pub interrupt: InterruptPolicy,
}

/// Action metadata is content data, not a per-system match on game action IDs.
#[derive(Clone, Debug, Default)]
pub struct ActionCatalog {
    definitions: HashMap<ActionId, ActionDefinition>,
    animations: HashMap<(ActionId, u8), ActionAnimation>,
}

impl ActionCatalog {
    pub fn insert(&mut self, id: ActionId, definition: ActionDefinition) {
        self.definitions.insert(id, definition);
    }

    pub fn bind(&mut self, id: ActionId, variant: u8, animation: ActionAnimation) {
        self.animations.insert((id, variant), animation);
    }

    pub fn get(&self, id: ActionId) -> Option<&ActionDefinition> {
        self.definitions.get(&id)
    }

    pub fn animation(&self, id: ActionId, variant: u8) -> Option<ActionAnimation> {
        self.animations.get(&(id, variant)).copied()
    }
}

/// Runtime manager state lives on the actor; it owns no animation cursor or playback state.
#[derive(Component, Debug, Default)]
pub struct PlayerAction {
    pub current: Option<ActionId>,
    pending: Option<ActionRequest>,
}

/// Marker for actors that can satisfy the native quick-shot target scan.
#[derive(Component, Debug, Default)]
pub struct QuickShotTarget {
    pub downed: bool,
}

impl PlayerAction {
    /// Keep only the strongest pending request. Unknown IDs and duplicate active requests are ignored.
    pub fn queue(&mut self, request: ActionRequest, catalog: &ActionCatalog) {
        let Some(next) = catalog.get(request.action) else {
            return;
        };
        if self
            .pending
            .is_some_and(|pending| pending.action == request.action)
            || self.current == Some(request.action)
        {
            return;
        }
        let replace = self
            .pending
            .and_then(|p| catalog.get(p.action))
            .is_none_or(|pending| next.priority > pending.priority);
        if replace {
            self.pending = Some(request);
        }
    }

    /// Take the pending request once the active action's data-defined interrupt rule permits it.
    pub fn take_ready(
        &mut self,
        current_finished: bool,
        catalog: &ActionCatalog,
    ) -> Option<ActionRequest> {
        let request = self.pending?;
        let next_priority = catalog.get(request.action)?.priority;
        let can_interrupt = self
            .current
            .and_then(|id| catalog.get(id))
            .is_none_or(|current| match current.lifetime {
                ActionLifetime::OneShot if current_finished => true,
                ActionLifetime::OneShot | ActionLifetime::Looping => match current.interrupt {
                    InterruptPolicy::Never => false,
                    InterruptPolicy::HigherPriority => next_priority > current.priority,
                    InterruptPolicy::Always => true,
                },
            });
        if can_interrupt {
            self.pending = None;
            Some(request)
        } else {
            None
        }
    }

    pub fn start(&mut self, action: ActionId) {
        self.current = Some(action);
    }

    pub fn finish(&mut self) {
        self.current = None;
    }

    pub fn pending_action(&self) -> Option<ActionId> {
        self.pending.map(|request| request.action)
    }

    pub fn cancel_pending(&mut self, action: ActionId) {
        if self.pending.is_some_and(|request| request.action == action) {
            self.pending = None;
        }
    }

    pub fn reset(&mut self) {
        self.current = None;
        self.pending = None;
    }

    pub fn pending(&self) -> Option<ActionRequest> {
        self.pending
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_request_arbiter_follows_native_order_and_guards() {
        let arb = |ids: &[u16], cur: u16, flags: u32, phase: i32| {
            let ids = ids.to_vec();
            common_request_arbiter(
                &move |id| ids.contains(&id),
                ActionId(cur),
                flags,
                phase,
                false,
                false,
                false,
                None,
            )
        };
        let arb_ammo = |ids: &[u16], cur: u16, flags: u32, phase: i32| {
            let ids = ids.to_vec();
            common_request_arbiter(
                &move |id| ids.contains(&id),
                ActionId(cur),
                flags,
                phase,
                false,
                true,
                false,
                None,
            )
        };
        // Fire (36) is not an arbiter request: it cannot preempt back-step.
        assert_eq!(arb(&[36], 21, 0, 0), None);
        assert_eq!(arb(&[33, 381], 21, 0, 0), Some(ActionId(33)));
        assert_eq!(
            arb(&[33], 21, 1 << 2, 0),
            None,
            "ready needs 4e68 bit2 clear"
        );
        assert_eq!(arb(&[411, 33], 21, 0, 0), Some(ActionId(411)));
        assert_eq!(arb(&[9, 10], 21, 0, 0), Some(ActionId(10)));
        assert_eq!(
            arb(&[9], 21, 0, 0),
            Some(ActionId(10)),
            "req[9] dispatches action 10"
        );
        assert_eq!(arb(&[10], 10, 0, 0), None);
        assert_eq!(arb(&[21], 21, 0, 0), None, "no self re-entry");
        assert_eq!(arb(&[21], 4, 0, 10), None, "FUN_00a4a980 blocks back-step");
        assert_eq!(arb(&[21], 4, 0, 2), Some(ActionId(21)));
        assert_eq!(arb(&[4, 21], 1, 0, 0), Some(ActionId(21)));
        assert_eq!(arb(&[4], 1, 0, 0), Some(ActionId(4)));
        assert_eq!(arb(&[37, 381], 37, 0, 0), Some(ActionId(381)));
        assert_eq!(arb(&[3], 21, 1 << 8, 0), None, "bit8 skips the gated block");
        assert_eq!(arb(&[3], 21, 0, 0), Some(ActionId(3)));
        assert_eq!(arb(&[38, 3], 21, 0, 0), Some(ActionId(38)));
        // Request 50 only wins with ammo (`FUN_00a52240() > 0`); it beats ready/reload.
        assert_eq!(arb(&[50], 21, 0, 0), None, "no ammo, no quick shot");
        assert_eq!(
            arb_ammo(&[50, 33], 21, 0, 0),
            Some(ActionId(50)),
            "quick shot is requested before ready"
        );
        assert_eq!(arb_ammo(&[50], 36, 0, 0), Some(ActionId(50)));
    }

    #[test]
    fn common_request_arbiter_routes_low_cover_request_127() {
        let arb = |low| {
            common_request_arbiter(
                &|id| id == 127,
                ActionId(4),
                0,
                0,
                false,
                false,
                false,
                low,
            )
        };
        assert_eq!(arb(Some(ActionId(127))), Some(ActionId(127)));
        assert_eq!(arb(Some(ActionId(128))), Some(ActionId(128)));
        assert_eq!(arb(None), None, "no cover probe -> not handled");
    }

    #[test]
    fn gun_emplacement_ready_and_fire_evaluators_follow_request_and_object_gates() {
        let no_object = GunEmplacementObjectSnapshot::default();
        let target = GunEmplacementObjectSnapshot {
            object_present: true,
            dti_ancestor_matched: true,
            object_32a4_nonzero: true,
            object_3139_nonzero: true,
            object_313c_bit0: true,
        };
        let transition =
            |current, state_4e74, state_4e78, request_487, request_84, request_1511, object| {
                gun_emplacement_transition(
                    ActionId(current),
                    state_4e74,
                    state_4e78,
                    request_487,
                    request_84,
                    request_1511,
                    object,
                )
                .unwrap()
            };

        assert_eq!(
            transition(486, 1 << 2, 0, false, false, false, no_object).next,
            Some(ActionId(485))
        );
        assert_eq!(
            transition(486, 1 << 2, 0, true, false, false, target).next,
            None,
            "matching DTI object + 0x32a4 bypasses the early state route; valid request invokes the opaque method"
        );
        let call = transition(486, 0, 0, true, false, false, target);
        assert_eq!(call.next, None);
        assert!(call.invoke_object_method_1b8);
        assert!(!transition(486, 0, 0, true, false, true, target).invoke_object_method_1b8);
        assert_eq!(
            transition(486, 0, 0, false, true, false, target).next,
            Some(ActionId(491))
        );
        assert_eq!(
            transition(486, 0, 0, true, false, false, no_object).next,
            Some(ActionId(487))
        );
        assert_eq!(
            transition(487, 0, 0, true, false, false, no_object).next,
            None
        );
        assert_eq!(
            transition(487, 0, 0, false, false, false, no_object).next,
            Some(ActionId(486))
        );
        assert_eq!(
            transition(487, 1 << 2, 0, true, false, false, no_object).next,
            Some(ActionId(485))
        );
        assert_eq!(
            transition(486, 1 << 2, 1 << 8, false, false, false, no_object).next,
            None
        );
        assert!(is_player_evaluator_body_action(ActionId(9)));
        assert!(is_player_evaluator_body_action(ActionId(10)));
        assert!(is_player_evaluator_body_action(ActionId(21)));
        assert!(is_player_evaluator_body_action(ActionId(23)));
        assert!(is_player_evaluator_body_action(ActionId(66)));
        assert!(is_player_evaluator_body_action(ActionId(486)));
        assert!(is_player_evaluator_body_action(ActionId(487)));
        assert!(!is_player_evaluator_body_action(ActionId(485)));
        assert!(!is_player_evaluator_body_action(ActionId(491)));
    }

    #[test]
    fn cover_ready_exit_uses_stage_and_signed_field() {
        assert_eq!(cover_ready_exit(0x226, -1), ActionId(496));
        assert_eq!(cover_ready_exit(0x227, -1), ActionId(35));
        assert_eq!(cover_ready_exit(0x227, 0), ActionId(504));
        assert_eq!(cover_ready_exit(0x228, 1), ActionId(35));
    }

    #[test]
    fn cover_dive_requests_preempt_in_native_order_and_resolve_context() {
        let actor = bevy::prelude::World::new().spawn_empty().id();
        let request = |id| ActionRequest {
            actor,
            action: ActionId(id),
            variant: 0,
        };
        let requests = [request(422), request(421), request(420)];
        assert_eq!(
            cover_dive_request(&requests, actor, 0, 0),
            Some(ActionId(420))
        );
        assert_eq!(
            cover_dive_request(&requests, actor, 0x48, 0x119),
            Some(ActionId(131))
        );
        assert_eq!(
            cover_dive_request(&[request(420)], actor, 0, 0x119),
            Some(ActionId(270))
        );
        assert_eq!(
            cover_dive_request(&[request(420)], actor, 0, 0x11a),
            Some(ActionId(268))
        );
        assert_eq!(
            cover_dive_request(&[request(420)], actor, 0, 0),
            Some(ActionId(420))
        );
        assert_eq!(
            cover_dive_request(&[request(421)], actor, 0, 0),
            Some(ActionId(421))
        );
        assert_eq!(
            cover_dive_request(&[request(422)], actor, 0, 0),
            Some(ActionId(422))
        );
    }

    #[test]
    fn slide_and_prone_actions_keep_low_posture() {
        for action in [
            411, 415, 423, 426, 427, 428, 429, 430, 431, 432, 433, 434, 435, 438, 588, 590,
        ] {
            assert!(is_low_posture_action(ActionId(action)), "action {action}");
        }
        for action in [418, 449] {
            assert!(!is_low_posture_action(ActionId(action)), "action {action}");
        }
    }

    #[test]
    fn prone_evaluators_follow_recovery_arbitration_and_completion_routes() {
        assert_eq!(
            prone_reload_transition(false, true, true, true, true, true, true),
            Some(ActionId(688))
        );
        assert_eq!(
            prone_reload_transition(false, false, false, true, false, false, false),
            Some(ActionId(449))
        );
        assert_eq!(
            prone_reload_transition(true, false, false, true, true, true, false),
            Some(ActionId(431))
        );
        assert_eq!(
            prone_reload_transition(true, true, false, true, true, true, true),
            Some(PRONE_READY)
        );
        assert_eq!(
            prone_fire_transition(
                true,
                Some(ActionId(435)),
                Some(ActionId(436)),
                Some(ActionId(437)),
                [true; 4],
                false,
                true,
                true,
            ),
            Some(ActionId(435))
        );
        assert_eq!(
            prone_fire_transition(true, None, None, None, [true; 4], false, true, true),
            Some(ActionId(430))
        );
        assert_eq!(
            prone_fire_transition(false, None, None, None, [true; 4], true, false, true),
            Some(ActionId(449))
        );
        assert_eq!(prone_equipment_transition(false, true), None);
        assert_eq!(prone_equipment_transition(true, true), Some(ActionId(456)));
        assert_eq!(prone_equipment_transition(true, false), Some(PRONE_READY));
        assert_eq!(prone_turn_transition(ActionId(462), true), Some(PRONE_MOVE));
        assert_eq!(prone_turn_transition(ActionId(463), true), Some(PRONE_MOVE));
        assert_eq!(
            prone_turn_transition(ActionId(461), true),
            Some(ActionId(456))
        );
        assert_eq!(prone_turn_transition(ActionId(462), false), None);
        assert_eq!(
            prone_reload_transition_to(
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                ActionId(447)
            ),
            Some(ActionId(447))
        );
        assert_eq!(
            prone_fire_transition_to(
                false,
                None,
                None,
                None,
                [false; 4],
                true,
                false,
                true,
                ActionId(448)
            ),
            Some(ActionId(448))
        );
    }

    #[test]
    fn get_up_and_stumble_evaluators_follow_native_priorities() {
        assert_eq!(select_get_up_action(1, 0), ActionId(448));
        assert_eq!(select_get_up_action(1, 1 << 2), ActionId(449));
        assert_eq!(select_get_up_action(2, 0), ActionId(446));
        assert_eq!(select_get_up_action(2, 1 << 2), ActionId(447));
        // Live trace 2026-10-16: 427 stick released +0x4e78=0x80 -> 446; 428 full stick 0x408f -> 447.
        assert_eq!(select_get_up_action(900, 0x80), ActionId(446));
        assert_eq!(select_get_up_action(900, 0x408f), ActionId(447));
        assert_eq!(
            get_up_transition(ActionId(446), 1 << 29, 1 << 2, true, ActionId(449), true),
            Some(ActionId(449))
        );
        assert_eq!(
            get_up_transition(ActionId(448), 0, 1 << 14, true, ActionId(446), true),
            Some(ActionId(1))
        );
        assert_eq!(
            get_up_transition(ActionId(449), 0, 0, false, ActionId(446), true),
            Some(ActionId(4))
        );
        assert_eq!(
            get_up_transition(ActionId(448), 0, 0, false, ActionId(446), true),
            Some(ActionId(0))
        );
        assert_eq!(stumble_transition(ActionId(670), true), Some(ActionId(4)));
        assert_eq!(stumble_transition(ActionId(671), false), None);
        assert_eq!(stumble_transition(ActionId(672), true), Some(ActionId(8)));
    }

    #[test]
    fn native_mode1_predicate_matches_low_byte_and_x86_unordered_comparison() {
        assert_eq!(native_mode1_predicate_al(5.0, 0), 1);
        assert_eq!(native_mode1_predicate_al(5.0001, 0), 0);
        assert_eq!(native_mode1_predicate_al(5.0, 1 << 18), 0);
        assert_eq!(native_mode1_predicate_al(5.0001, 1 << 18), 0);
        assert_eq!(native_mode1_predicate_al(f32::NAN, 0), 1);
        assert_eq!(native_mode1_predicate_al(0.0, 1 << 19), 1);
    }

    #[test]
    fn damage_lying_mode1_gate_composes_with_recovery_transition() {
        let can_stand = native_mode1_predicate_al(5.0, 0) == 1;
        assert_eq!(
            damage_lying_transition(ActionId(588), 1 << 28, can_stand, false, false, false, true),
            Some(ActionId(591))
        );

        let can_stand = native_mode1_predicate_al(5.0, 1 << 18) == 1;
        assert_eq!(
            damage_lying_transition(ActionId(588), 1 << 28, can_stand, false, false, false, true),
            Some(PRONE_READY)
        );
    }

    #[test]
    fn damage_lying_and_reaction_evaluators_branch_without_recipient_dispatch() {
        assert_eq!(
            damage_lying_transition(ActionId(588), 1 << 29, false, true, true, true, false),
            Some(ActionId(585))
        );
        assert_eq!(
            damage_lying_transition(
                ActionId(590),
                (1 << 30) | (1 << 5),
                true,
                false,
                true,
                true,
                false
            ),
            Some(ActionId(702))
        );
        assert_eq!(
            damage_lying_transition(ActionId(588), 1 << 30, true, false, false, true, false),
            Some(ActionId(591))
        );
        assert_eq!(
            damage_lying_transition(
                ActionId(590),
                (1 << 28) | (1 << 5),
                false,
                false,
                false,
                false,
                true
            ),
            Some(ActionId(456))
        );
        assert_eq!(
            damage_reaction_transition(
                true,
                1 << 5,
                [true, true, false, false, false, false],
                false,
                false,
                false
            ),
            Some(ActionId(429))
        );
        assert_eq!(
            damage_reaction_transition(
                true,
                1 << 5,
                [false, true, true, false, false, false],
                false,
                false,
                false
            ),
            None
        );
        assert_eq!(
            damage_reaction_transition(
                true,
                0,
                [false, true, true, false, false, false],
                false,
                false,
                false
            ),
            Some(ActionId(431))
        );
        assert_eq!(
            damage_reaction_transition(false, 1 << 28, [false; 6], false, false, true),
            Some(ActionId(587))
        );
        assert_eq!(
            damage_reaction_transition(false, (1 << 28) | (1 << 5), [false; 6], false, false, true),
            Some(ActionId(456))
        );
        assert_eq!(
            damage_reaction_transition(false, 1 << 28, [false; 6], false, true, true),
            Some(PRONE_READY)
        );
    }

    #[test]
    fn damage_upper_only_maps_the_context_free_completion_branch() {
        assert_eq!(
            damage_upper_transition(ActionId(607), 1 << 28, true, true, true),
            Some(ActionId(1))
        );
        assert_eq!(
            damage_upper_transition(ActionId(607), 1 << 28, false, true, true),
            Some(ActionId(0))
        );
        assert_eq!(
            damage_upper_transition(ActionId(607), (1 << 28) | (1 << 12), true, true, true),
            None
        );
    }

    #[test]
    fn damage_sticking_and_extended_ready_arbitrate_player_requests() {
        let sticking = ActionEvaluatorSnapshot {
            mode_flags: 1 | 0x200,
            request_4a5: true,
            ..Default::default()
        };
        assert_eq!(
            damage_sticking_transition(ActionId(652), true, false, sticking),
            Some(ActionId(656))
        );
        assert_eq!(
            damage_sticking_transition(
                ActionId(652),
                true,
                false,
                ActionEvaluatorSnapshot {
                    keep_sticking: true,
                    ..sticking
                }
            ),
            None
        );
        assert_eq!(
            damage_sticking_transition(
                ActionId(652),
                false,
                true,
                ActionEvaluatorSnapshot::default()
            ),
            Some(ActionId(653))
        );
        assert_eq!(
            damage_sticking_transition(
                ActionId(653),
                false,
                false,
                ActionEvaluatorSnapshot {
                    sticking_end: true,
                    ..Default::default()
                }
            ),
            Some(ActionId(654))
        );
        assert_eq!(
            extended_weapon_ready_transition(
                ActionEvaluatorSnapshot {
                    mode_flags: 2 | 0x10,
                    fire_ready: true,
                    ..Default::default()
                },
                [true, true, false, false, true],
            ),
            Some(ActionId(658))
        );
        assert_eq!(
            extended_weapon_ready_transition(
                ActionEvaluatorSnapshot {
                    mode_flags: 2 | 0x10,
                    reload_after_fire: true,
                    ..Default::default()
                },
                [true, false, false, false, true],
            ),
            Some(ActionId(659))
        );
        assert_eq!(
            extended_weapon_ready_transition(
                ActionEvaluatorSnapshot {
                    mode_flags: 4,
                    weapon_change_requested: true,
                    ..Default::default()
                },
                [false, false, true, false, true],
            ),
            Some(ActionId(660))
        );
        assert_eq!(
            extended_weapon_ready_transition(
                ActionEvaluatorSnapshot {
                    mode_flags: 8,
                    mode_change_requested: true,
                    ..Default::default()
                },
                [false, false, false, true, true],
            ),
            Some(ActionId(661))
        );
        assert_eq!(
            extended_weapon_ready_transition(ActionEvaluatorSnapshot::default(), [false; 5]),
            Some(ActionId(653))
        );
    }

    #[test]
    fn upper_reaction_completion_selects_cover_loop_by_state_bit() {
        assert_eq!(
            upper_reaction_transition(ActionId(680), 1 << 2, true),
            Some(ActionId(87))
        );
        assert_eq!(
            upper_reaction_transition(ActionId(685), 0, true),
            Some(ActionId(129))
        );
        assert_eq!(upper_reaction_transition(ActionId(680), 0, false), None);
        assert_eq!(upper_reaction_transition(ActionId(607), 0, true), None);
    }

    #[test]
    fn critical_down_actions_prioritize_aim_fire_turn_and_crawl() {
        assert_eq!(
            critical_down_transition(
                ActionId(688),
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                ActionId(449)
            ),
            Some(ActionId(691))
        );
        assert_eq!(
            critical_down_transition(
                ActionId(688),
                true,
                true,
                false,
                true,
                true,
                true,
                false,
                ActionId(449)
            ),
            Some(ActionId(392))
        );
        assert_eq!(
            critical_down_transition(
                ActionId(688),
                true,
                true,
                false,
                false,
                true,
                true,
                false,
                ActionId(449)
            ),
            Some(ActionId(690))
        );
        assert_eq!(
            critical_down_transition(
                ActionId(688),
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                ActionId(449)
            ),
            Some(ActionId(689))
        );
        assert_eq!(
            critical_down_transition(
                ActionId(689),
                true,
                true,
                false,
                false,
                true,
                true,
                false,
                ActionId(449)
            ),
            Some(ActionId(690))
        );
        assert_eq!(
            critical_down_transition(
                ActionId(690),
                true,
                true,
                false,
                false,
                false,
                false,
                true,
                ActionId(449)
            ),
            Some(ActionId(688))
        );
        assert_eq!(
            critical_down_transition(
                ActionId(691),
                true,
                true,
                false,
                false,
                false,
                false,
                true,
                ActionId(449)
            ),
            Some(PRONE_READY)
        );
    }

    #[test]
    fn native_prone_direction_requests_and_motion_banks() {
        use ProneDirection::*;
        for (angle, expected) in [
            (0.0, Forward),
            (69.9, Forward),
            (70.0, Right),
            (135.0, Right),
            (135.1, Backward),
            (-70.0, Left),
            (-135.0, Left),
            (-135.1, Backward),
            (180.0, Backward),
            (360.0, Forward),
        ] {
            assert_eq!(prone_direction(0.4, angle), Some(expected));
        }
        assert_eq!(prone_direction(0.399, 90.0), None);
        assert_eq!(prone_direction(1.0, f32::NAN), None);
        assert_eq!(
            prone_locomotion_request(1.0, Some(Forward), 0.0, false),
            PRONE_MOVE
        );
        assert_eq!(
            prone_locomotion_request(1.0, Some(Backward), 0.1, false),
            ActionId(429)
        );
        assert_eq!(
            prone_locomotion_request(1.0, Some(Backward), 0.0, true),
            PRONE_MOVE
        );
        assert_eq!(
            prone_locomotion_request(0.699, Some(Right), 0.0, false),
            PRONE_MOVE
        );
        assert_eq!(
            prone_locomotion_request(0.7, Some(Right), 0.1, false),
            ActionId(431)
        );
        assert_eq!(
            prone_locomotion_request(1.0, Some(Left), 0.101, false),
            PRONE_MOVE
        );
        assert_eq!(prone_locomotion_request(0.0, None, 0.0, false), PRONE_READY);
        assert_eq!(prone_roll_motion(ActionId(429), false), Some(0x122));
        assert_eq!(prone_roll_motion(ActionId(430), true), Some(0x120));
        assert_eq!(prone_roll_motion(ActionId(431), false), Some(168));
        assert_eq!(prone_roll_motion(ActionId(431), true), Some(170));
        assert_eq!(prone_roll_motion(ActionId(432), false), Some(170));
        assert_eq!(prone_roll_motion(ActionId(432), true), Some(168));
    }
    use bevy::prelude::World;

    fn definition(
        priority: u8,
        lifetime: ActionLifetime,
        interrupt: InterruptPolicy,
    ) -> ActionDefinition {
        ActionDefinition {
            priority,
            lifetime,
            interrupt,
        }
    }

    #[test]
    fn quick_action_window_is_an_absolute_difference_with_no_minimum() {
        assert!(within_window(1.0, 1.0, 0.30));
        assert!(within_window(1.0, 1.15, 0.30));
        assert!(within_window(1.0, 1.30, 0.30));
        assert!(!within_window(1.0, 1.31, 0.30));
        assert!(!within_window(1.0, 1.0, -0.01));
    }

    #[test]
    fn retains_highest_priority_pending_request() {
        let mut catalog = ActionCatalog::default();
        let low = ActionId(1);
        let high = ActionId(2);
        catalog.insert(
            low,
            definition(1, ActionLifetime::OneShot, InterruptPolicy::Never),
        );
        catalog.insert(
            high,
            definition(9, ActionLifetime::OneShot, InterruptPolicy::Never),
        );
        let actor = World::new().spawn_empty().id();
        let mut manager = PlayerAction::default();
        manager.queue(
            ActionRequest {
                actor,
                action: low,
                variant: 0,
            },
            &catalog,
        );
        manager.queue(
            ActionRequest {
                actor,
                action: high,
                variant: 0,
            },
            &catalog,
        );
        assert_eq!(manager.pending().map(|request| request.action), Some(high));
    }

    #[test]
    fn held_action_can_be_cancelled_before_it_starts() {
        let mut catalog = ActionCatalog::default();
        let action = ActionId(1);
        catalog.insert(
            action,
            definition(1, ActionLifetime::OneShot, InterruptPolicy::Never),
        );
        let actor = World::new().spawn_empty().id();
        let mut manager = PlayerAction::default();
        manager.queue(
            ActionRequest {
                actor,
                action,
                variant: 0,
            },
            &catalog,
        );
        manager.cancel_pending(action);
        assert!(manager.pending().is_none());
    }

    #[test]
    fn releasing_aim_cancels_queued_ready_begin_before_ready_end() {
        let mut catalog = ActionCatalog::default();
        let ready_begin = ActionId(33);
        let ready_end = ActionId(35);
        let fire = ActionId(36);
        catalog.insert(
            ready_begin,
            definition(10, ActionLifetime::OneShot, InterruptPolicy::Never),
        );
        catalog.insert(
            ready_end,
            definition(10, ActionLifetime::OneShot, InterruptPolicy::HigherPriority),
        );
        catalog.insert(
            fire,
            definition(30, ActionLifetime::OneShot, InterruptPolicy::HigherPriority),
        );
        let actor = World::new().spawn_empty().id();
        let mut manager = PlayerAction::default();
        manager.start(fire);
        manager.queue(
            ActionRequest {
                actor,
                action: ready_begin,
                variant: 0,
            },
            &catalog,
        );

        // combat_input's release-edge handling must do this before queuing ready_end.
        manager.cancel_pending(ready_begin);
        manager.queue(
            ActionRequest {
                actor,
                action: ready_end,
                variant: 0,
            },
            &catalog,
        );
        assert!(manager.take_ready(false, &catalog).is_none());
        assert_eq!(
            manager
                .take_ready(true, &catalog)
                .map(|request| request.action),
            Some(ready_end),
        );
    }

    #[test]
    fn duplicate_active_request_is_not_queued() {
        let mut catalog = ActionCatalog::default();
        let active = ActionId(1);
        catalog.insert(
            active,
            definition(1, ActionLifetime::OneShot, InterruptPolicy::Never),
        );
        let actor = World::new().spawn_empty().id();
        let mut manager = PlayerAction::default();
        manager.start(active);
        manager.queue(
            ActionRequest {
                actor,
                action: active,
                variant: 0,
            },
            &catalog,
        );
        assert!(manager.pending().is_none());
    }

    #[test]
    fn one_shot_locks_until_finished_then_pending_starts() {
        let mut catalog = ActionCatalog::default();
        let active = ActionId(1);
        let next = ActionId(2);
        catalog.insert(
            active,
            definition(1, ActionLifetime::OneShot, InterruptPolicy::Never),
        );
        catalog.insert(
            next,
            definition(2, ActionLifetime::OneShot, InterruptPolicy::Never),
        );
        let actor = World::new().spawn_empty().id();
        let mut manager = PlayerAction::default();
        manager.start(active);
        manager.queue(
            ActionRequest {
                actor,
                action: next,
                variant: 0,
            },
            &catalog,
        );
        assert!(manager.take_ready(false, &catalog).is_none());
        assert_eq!(
            manager
                .take_ready(true, &catalog)
                .map(|request| request.action),
            Some(next)
        );
    }

    #[test]
    fn looping_action_accepts_only_higher_priority_by_default() {
        let mut catalog = ActionCatalog::default();
        let loop_id = ActionId(1);
        let low = ActionId(2);
        let high = ActionId(3);
        catalog.insert(
            loop_id,
            definition(5, ActionLifetime::Looping, InterruptPolicy::HigherPriority),
        );
        catalog.insert(
            low,
            definition(4, ActionLifetime::OneShot, InterruptPolicy::Never),
        );
        catalog.insert(
            high,
            definition(6, ActionLifetime::OneShot, InterruptPolicy::Never),
        );
        let actor = World::new().spawn_empty().id();
        let mut manager = PlayerAction::default();
        manager.start(loop_id);
        manager.queue(
            ActionRequest {
                actor,
                action: low,
                variant: 0,
            },
            &catalog,
        );
        assert!(manager.take_ready(false, &catalog).is_none());
        manager.queue(
            ActionRequest {
                actor,
                action: high,
                variant: 0,
            },
            &catalog,
        );
        assert_eq!(
            manager
                .take_ready(false, &catalog)
                .map(|request| request.action),
            Some(high)
        );
    }
}

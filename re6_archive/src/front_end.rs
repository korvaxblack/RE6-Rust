//! Boot-to-main-menu front end for the `play` viewer (docs/AGENT_HANDOFF.md Sweep 96).
//!
//! Step order and menu rows follow the live trace `traces/re6-trace-menu-baseline-20261024-210641`
//! plus the user-observed retail boot: rich presence `setRichPresenceState(1)` "Viewing title
//! screen" fires from `FUN_00d24e40` (menu object vtable `0x01520f28`) before the first OK, and
//! `setRichPresenceState(2)` "Selecting menu item" from `FUN_00d29050` ~4 s after PRESS ANY KEY.
//! Visuals are text stand-ins: the Capcom logo, title background and opening movie are not
//! decoded yet, and labels are hardcoded English rather than read from the game's message files.

use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;

/// `FrontEnd` boots through the title flow; `InGame` is everything the viewer did before.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Screen {
    #[default]
    FrontEnd,
    InGame,
}

/// Main menu rows in retail order (user-observed, PC build).
pub const MENU: [&str; 8] = [
    "PLAY GAME",
    "GRAPHIC SETTINGS",
    "OPTIONS",
    "CREDITS",
    "RECORDS",
    "SPECIAL FEATURES",
    "STEAM STORE",
    "QUIT",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// "Loading" bottom right; native presence state 0 "Getting ready".
    Loading,
    /// Capcom logo fade in/out.
    Logo,
    /// Save data loaded; OK prompt.
    LoadOk,
    /// "This game includes an auto-save feature..." OK prompt. The 2026-10-24 21:06 trace saw no
    /// second OK press before the movie, so this may only show on some boots (unconfirmed).
    AutoSave,
    /// Opening movie (not decoded): skippable placeholder.
    Movie,
    /// Animated title, PRESS ANY KEY. Presence state 1.
    Title,
    /// Presence state 2.
    Menu { cursor: usize },
    /// "Are you sure you want to exit?" — cursor starts on No (right).
    QuitConfirm { yes: bool },
}

/// Pure navigation: the next step for one input. Kept free of Bevy so it is unit-testable.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Input {
    pub confirm: bool,
    pub back: bool,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub any: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Stay,
    Go(Step),
    Play,
    Exit,
}

/// Seconds the timed steps last. ponytail: guessed durations; measure against retail capture.
const LOADING_S: f32 = 1.5;
const LOGO_S: f32 = 3.0;
const MOVIE_S: f32 = 5.0;

pub fn advance(step: Step, t: f32, i: Input) -> Outcome {
    use Outcome::*;
    match step {
        Step::Loading if t >= LOADING_S => Go(Step::Logo),
        Step::Logo if t >= LOGO_S => Go(Step::LoadOk),
        Step::LoadOk if i.confirm => Go(Step::AutoSave),
        Step::AutoSave if i.confirm => Go(Step::Movie),
        Step::Movie if t >= MOVIE_S || i.any => Go(Step::Title),
        Step::Title if i.any => Go(Step::Menu { cursor: 0 }),
        // ponytail: clamps at the ends; retail wrap behaviour not traced yet.
        Step::Menu { cursor } if i.down && cursor + 1 < MENU.len() => Go(Step::Menu { cursor: cursor + 1 }),
        Step::Menu { cursor } if i.up && cursor > 0 => Go(Step::Menu { cursor: cursor - 1 }),
        Step::Menu { cursor: 0 } if i.confirm => Play,
        Step::Menu { cursor } if i.confirm && cursor == MENU.len() - 1 => Go(Step::QuitConfirm { yes: false }),
        Step::QuitConfirm { .. } if i.left => Go(Step::QuitConfirm { yes: true }),
        Step::QuitConfirm { .. } if i.right => Go(Step::QuitConfirm { yes: false }),
        Step::QuitConfirm { yes: true } if i.confirm => Exit,
        Step::QuitConfirm { .. } if i.confirm || i.back => Go(Step::Menu { cursor: MENU.len() - 1 }),
        _ => Stay,
    }
}

#[derive(Resource)]
struct FrontEnd {
    step: Step,
    since: f32,
    /// Mouse moved last → keyboard glyphs (retail swaps A ↔ Enter the same way).
    keyboard: bool,
    stick_held: bool,
    note: String,
}

#[derive(Component)]
struct CenterText;
#[derive(Component)]
struct CornerText;

pub struct FrontEndPlugin;

impl Plugin for FrontEndPlugin {
    fn build(&self, app: &mut App) {
        app.enable_state_scoped_entities::<Screen>()
            .add_systems(OnEnter(Screen::FrontEnd), spawn)
            .add_systems(Update, tick.run_if(in_state(Screen::FrontEnd)));
    }
}

fn spawn(mut commands: Commands) {
    commands.insert_resource(FrontEnd {
        step: Step::Loading,
        since: 0.0,
        keyboard: false,
        stick_held: false,
        note: String::new(),
    });
    commands.spawn((Camera2d, StateScoped(Screen::FrontEnd)));
    commands
        .spawn((
            StateScoped(Screen::FrontEnd),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK),
        ))
        .with_children(|p| {
            p.spawn((CenterText, Text::new(""), TextFont { font_size: 28.0, ..default() }, TextLayout::new_with_justify(JustifyText::Center)));
            p.spawn((
                CornerText,
                Text::new(""),
                TextFont { font_size: 20.0, ..default() },
                Node { position_type: PositionType::Absolute, right: Val::Px(24.0), bottom: Val::Px(20.0), ..default() },
            ));
        });
}

fn read_input(keys: &ButtonInput<KeyCode>, pads: &Query<&Gamepad>, fe: &mut FrontEnd, mouse_moved: bool) -> Input {
    let k = |c| keys.just_pressed(c);
    let mut i = Input {
        confirm: k(KeyCode::Enter) || k(KeyCode::Space),
        back: k(KeyCode::Escape) || k(KeyCode::Backspace),
        up: k(KeyCode::ArrowUp) || k(KeyCode::KeyW),
        down: k(KeyCode::ArrowDown) || k(KeyCode::KeyS),
        left: k(KeyCode::ArrowLeft) || k(KeyCode::KeyA),
        right: k(KeyCode::ArrowRight) || k(KeyCode::KeyD),
        any: keys.get_just_pressed().next().is_some(),
    };
    if i.any || mouse_moved {
        fe.keyboard = true;
    }
    let mut stick = Vec2::ZERO;
    for pad in pads {
        let b = |x| pad.just_pressed(x);
        let pad_any = pad.get_just_pressed().next().is_some();
        i.confirm |= b(GamepadButton::South) || b(GamepadButton::Start);
        i.back |= b(GamepadButton::East);
        i.up |= b(GamepadButton::DPadUp);
        i.down |= b(GamepadButton::DPadDown);
        i.left |= b(GamepadButton::DPadLeft);
        i.right |= b(GamepadButton::DPadRight);
        i.any |= pad_any;
        if pad_any {
            fe.keyboard = false;
        }
        if pad.left_stick().length() > stick.length() {
            stick = pad.left_stick();
        }
    }
    // Left stick acts as a d-pad: one step per push past 0.6, re-armed below 0.3.
    if !fe.stick_held && stick.length() > 0.6 {
        fe.stick_held = true;
        fe.keyboard = false;
        if stick.y.abs() > stick.x.abs() {
            if stick.y > 0.0 { i.up = true } else { i.down = true }
        } else if stick.x < 0.0 {
            i.left = true
        } else {
            i.right = true
        }
    } else if stick.length() < 0.3 {
        fe.stick_held = false;
    }
    i
}

#[allow(clippy::too_many_arguments)]
fn tick(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut motion: EventReader<MouseMotion>,
    mut fe: ResMut<FrontEnd>,
    mut next: ResMut<NextState<Screen>>,
    mut exit: EventWriter<AppExit>,
    mut center: Query<(&mut Text, &mut TextColor), (With<CenterText>, Without<CornerText>)>,
    mut corner: Query<&mut Text, (With<CornerText>, Without<CenterText>)>,
) {
    let moved = motion.read().count() > 0;
    fe.since += time.delta_secs();
    let i = read_input(&keys, &pads, &mut fe, moved);
    match advance(fe.step, fe.since, i) {
        Outcome::Stay => {
            if let Step::Menu { cursor } = fe.step
                && i.confirm
            {
                fe.note = format!("{} is not implemented in the viewer yet", MENU[cursor]);
            }
        }
        Outcome::Go(s) => {
            // Mirrors the native presence transitions logged by the trace.
            match (fe.step, s) {
                (_, Step::Title) => info!("front end: presence 1 (title)"),
                (Step::Title, Step::Menu { .. }) => info!("front end: presence 2 (menu)"),
                _ => {}
            }
            fe.step = s;
            fe.since = 0.0;
            fe.note.clear();
        }
        Outcome::Play => next.set(Screen::InGame),
        Outcome::Exit => {
            exit.write(AppExit::Success);
        }
    }
    let ok = if fe.keyboard { "[Enter] OK" } else { "[A] OK" };
    let t = fe.since;
    let (text, alpha) = match fe.step {
        Step::Loading => (String::new(), 1.0),
        // Fade in over 1 s, hold, fade out over the last second.
        Step::Logo => ("CAPCOM".into(), (t.min(LOGO_S - t)).clamp(0.0, 1.0)),
        Step::LoadOk => (format!("Load successful.\n\n{ok}"), 1.0),
        Step::AutoSave => (
            format!("This game includes an auto-save feature.\nPlease do not turn off your computer.\n\n{ok}"),
            1.0,
        ),
        Step::Movie => ("(opening movie)".into(), 0.5),
        Step::Title => ("RESIDENT EVIL 6\n\n\nPRESS ANY KEY".into(), 0.6 + 0.4 * (t * 3.0).sin().abs()),
        Step::Menu { cursor } => {
            let mut s: String = MENU
                .iter()
                .enumerate()
                .map(|(n, row)| if n == cursor { format!("> {row} <\n") } else { format!("{row}\n") })
                .collect();
            if !fe.note.is_empty() {
                s = format!("{s}\n{}", fe.note);
            }
            (s, 1.0)
        }
        Step::QuitConfirm { yes } => (
            format!(
                "Are you sure you want to exit?\n\n{}      {}",
                if yes { "> Yes <" } else { "  Yes  " },
                if yes { "  No  " } else { "> No <" }
            ),
            1.0,
        ),
    };
    if let Ok((mut c, mut col)) = center.single_mut() {
        c.0 = text;
        col.0 = Color::srgba(1.0, 1.0, 1.0, alpha);
    }
    if let Ok(mut c) = corner.single_mut() {
        c.0 = if matches!(fe.step, Step::Loading | Step::Logo) { "Loading".into() } else { String::new() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(f: impl Fn(&mut Input)) -> Input {
        let mut i = Input::default();
        f(&mut i);
        i.any = true;
        i
    }

    /// Replays the user's traced route: OK, OK, movie, PRESS ANY KEY, 7× down, QUIT, Left, A.
    #[test]
    fn traced_route_exits() {
        let a = press(|i| i.confirm = true);
        let down = press(|i| i.down = true);
        let mut s = Step::Loading;
        let mut step = |s: &mut Step, t: f32, i: Input| match advance(*s, t, i) {
            Outcome::Go(n) => *s = n,
            o => panic!("{s:?} -> {o:?}"),
        };
        step(&mut s, LOADING_S, Input::default());
        step(&mut s, LOGO_S, Input::default());
        step(&mut s, 0.0, a);
        step(&mut s, 0.0, a);
        step(&mut s, MOVIE_S, Input::default());
        step(&mut s, 0.0, a);
        assert_eq!(s, Step::Menu { cursor: 0 });
        for _ in 0..7 {
            step(&mut s, 0.0, down);
        }
        assert_eq!(advance(s, 0.0, down), Outcome::Stay);
        step(&mut s, 0.0, a);
        assert_eq!(s, Step::QuitConfirm { yes: false });
        assert_eq!(advance(s, 0.0, a), Outcome::Go(Step::Menu { cursor: 7 }), "No is the default");
        step(&mut s, 0.0, press(|i| i.left = true));
        assert_eq!(advance(s, 0.0, a), Outcome::Exit);
        assert_eq!(advance(Step::Menu { cursor: 0 }, 0.0, a), Outcome::Play);
    }
}

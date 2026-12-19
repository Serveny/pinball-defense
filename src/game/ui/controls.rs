use super::{UiState, project_3d_to_2d_screen};
use crate::game::{
    KeyboardControls, ball_starter::BallSpawn, camera::PinballCamera, controls::InputKind,
    flipper::FlipperType,
};
use crate::menu::{MenuState, tools::label};
use crate::prelude::*;
use crate::utils::GameColor;

const FADE_SECS: f32 = 2.;
const HEIGHT: f32 = 42.;

#[derive(Resource)]
pub(super) struct ControlsFade(Timer);

#[derive(Component)]
pub(super) struct UiKey {
    kind: InputKind,
    anchor: Anchor,
}

#[derive(Clone, Copy)]
enum Anchor {
    TopLeft,
    TopRight(u8),
    Flipper(FlipperType),
    Launcher,
}

#[derive(Component, Clone, Default)]
pub(super) struct Fadeable;

pub(super) fn spawn(
    mut cmds: Commands,
    ctl: Res<KeyboardControls>,
    assets: Res<PinballDefenseAssets>,
) {
    use Anchor::*;
    use GamepadButton::{East, LeftTrigger, RightTrigger, Start};
    cmds.insert_resource(ControlsFade(Timer::from_seconds(
        7. + FADE_SECS,
        TimerMode::Once,
    )));
    for (text, anchor, key, button) in [
        (
            "Flipper Left",
            Flipper(FlipperType::Left),
            ctl.flipper_left,
            Some(LeftTrigger),
        ),
        (
            "Flipper Right",
            Flipper(FlipperType::Right),
            ctl.flipper_right,
            Some(RightTrigger),
        ),
        ("Start", Launcher, ctl.charge_ball_starter, Some(East)),
        ("Menu", TopLeft, ctl.menu, Some(Start)),
        ("Pause", TopRight(0), ctl.pause, Some(Start)),
        ("Toggle Keys UI", TopRight(1), ctl.toggle_key_ui, None),
    ] {
        let mut spawn = |kind, key: String| {
            cmds.spawn_scene(key_scene(&assets, anchor, text, key))
                .insert((UiKey { kind, anchor }, DespawnOnExit(UiState::Controls)));
        };
        spawn(InputKind::Keyboard, format!("{key:?}").replace("Key", ""));
        if let Some(button) = button {
            spawn(InputKind::Gamepad, format!("{button:?}"));
        }
    }
}

fn key_scene(assets: &PinballDefenseAssets, anchor: Anchor, text: &str, key: String) -> impl Scene {
    let (top, left, right) = match anchor {
        Anchor::TopLeft => (Val::Px(10.), Val::Px(10.), Val::Auto),
        Anchor::TopRight(i) => (
            Val::Px(10. + f32::from(i) * (HEIGHT + 5.)),
            Val::Auto,
            Val::Px(10.),
        ),
        _ => (Val::Percent(100.), Val::Percent(100.), Val::Auto),
    };
    bsn! {
        Name::new("UI Key")
        Node {
            position_type: PositionType::Absolute,
            height: Val::Px(HEIGHT),
            top: {top},
            left: {left},
            right: {right},
        }
        Children [
            @label(assets, format!("{text} "), 40., GameColor::WHITE)
            Fadeable
            --
            Node {
                height: Val::Px(HEIGHT),
                border: UiRect::all(Val::Px(4.)),
                padding: UiRect::new(Val::Px(4.), Val::Px(8.), Val::Px(0.), Val::Px(4.)),
            }
            BorderColor::from(GameColor::WHITE)
            Fadeable
            Children [
                @label(assets, key, 32., GameColor::WHITE)
                Fadeable
            ]
        ]
    }
}

pub(super) fn position(
    mut keys: Query<(&UiKey, &mut Node, &ComputedNode, &mut Visibility)>,
    kind: Res<InputKind>,
    menu: Res<State<MenuState>>,
    camera: Query<(&GlobalTransform, &Camera), With<PinballCamera>>,
    flippers: Query<(&GlobalTransform, &FlipperType)>,
    ball_spawn: Res<BallSpawn>,
) {
    for (key, mut node, computed, mut visibility) in &mut keys {
        *visibility = if **menu == MenuState::None {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if key.kind != *kind {
            node.display = Display::None;
            continue;
        }
        node.display = Display::Flex;
        let Ok((transform, camera)) = camera.single() else {
            continue;
        };
        let pos = match key.anchor {
            Anchor::Flipper(side) => flippers
                .iter()
                .find(|(_, f)| **f == side)
                .map(|(t, _)| t.translation()),
            Anchor::Launcher => Some(ball_spawn.0),
            _ => None,
        };
        if let Some(pos) = pos {
            let half = computed.size() * computed.inverse_scale_factor() * 0.5;
            let screen = project_3d_to_2d_screen(pos, transform, camera) - half;
            let left = match (key.anchor, camera.logical_viewport_size()) {
                (Anchor::Flipper(FlipperType::Left), Some(size)) => {
                    screen.x.min(size.x * 0.5 - 10. - 2. * half.x)
                }
                (Anchor::Flipper(FlipperType::Right), Some(size)) => {
                    screen.x.max(size.x * 0.5 + 10.)
                }
                _ => screen.x,
            };
            node.left = Val::Px(left);
            node.top = Val::Px(screen.y);
        }
    }
}

pub(super) fn fade(
    mut fade: ResMut<ControlsFade>,
    mut texts: Query<&mut TextColor, With<Fadeable>>,
    mut borders: Query<&mut BorderColor, With<Fadeable>>,
    time: Res<Time>,
    mut next: ResMut<NextState<UiState>>,
) {
    let timer = fade.0.tick(time.delta());
    let alpha = timer.remaining_secs() / FADE_SECS;
    if alpha > 1. {
        return;
    }
    let color = GameColor::WHITE.with_alpha(alpha);
    for mut text in &mut texts {
        text.0 = color;
    }
    for mut border in &mut borders {
        border.set_all(color);
    }
    if timer.just_finished() {
        next.set(UiState::None);
    }
}

use super::{
    GameState, ball,
    ball_starter::{BallStarterState, SpawnBallEvent},
    camera::CameraState,
    ui::UiState,
};
use crate::{menu::MenuState, prelude::*};
use bevy::input::gamepad::GamepadButtonChangedEvent;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub enum InputKind {
    #[default]
    Gamepad,
    Keyboard,
}

#[derive(Resource, Reflect)]
pub struct KeyboardControls {
    pub menu: KeyCode,
    pub flipper_left: KeyCode,
    pub flipper_right: KeyCode,
    pub charge_ball_starter: KeyCode,
    pub pause: KeyCode,
    pub toggle_key_ui: KeyCode,
    pub nudge: KeyCode,
}

impl Default for KeyboardControls {
    fn default() -> Self {
        Self {
            menu: KeyCode::Escape,
            flipper_left: KeyCode::KeyA,
            flipper_right: KeyCode::KeyD,
            charge_ball_starter: KeyCode::Space,
            pause: KeyCode::KeyP,
            toggle_key_ui: KeyCode::KeyK,
            nudge: KeyCode::KeyN,
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<KeyboardControls>()
        .init_resource::<InputKind>()
        .add_systems(Update, (track_input_kind, pause_input))
        .add_systems(
            Update,
            (play_input, mouse_input).run_if(in_state(GameState::Ingame)),
        );
}

fn track_input_kind(
    key: Res<ButtonInput<KeyCode>>,
    mut evr: MessageReader<GamepadButtonChangedEvent>,
    mut kind: ResMut<InputKind>,
) {
    if key.get_just_pressed().next().is_some() {
        *kind = InputKind::Keyboard;
    } else if evr.read().next().is_some() {
        *kind = InputKind::Gamepad;
    }
}

fn pause_input(
    keys: Res<ButtonInput<KeyCode>>,
    controls: Res<KeyboardControls>,
    pads: Query<&Gamepad>,
    state: Res<State<GameState>>,
    current_menu: Res<State<MenuState>>,
    mut next: ResMut<NextState<GameState>>,
    mut menu: ResMut<NextState<MenuState>>,
    mut camera: ResMut<NextState<CameraState>>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let escape = keys.just_pressed(controls.menu);
    let start = pads
        .iter()
        .any(|pad| pad.just_pressed(GamepadButton::Start));
    if !escape && !start && !keys.just_pressed(controls.pause) {
        return;
    }
    match state.get() {
        GameState::Ingame => {
            if escape {
                cursor.grab_mode = CursorGrabMode::None;
                cursor.visible = true;
                camera.set(CameraState::Dynamic);
            }
            if escape || start {
                menu.set(MenuState::PauseMenu);
            }
            next.set(GameState::Pause);
        }
        GameState::Pause if !escape || *current_menu == MenuState::None => {
            menu.set(MenuState::None);
            next.set(GameState::Ingame);
        }
        _ => {}
    }
}

fn play_input(
    keys: Res<ButtonInput<KeyCode>>,
    controls: Res<KeyboardControls>,
    pads: Query<&Gamepad>,
    starter: Res<State<BallStarterState>>,
    mut launch: ResMut<NextState<BallStarterState>>,
    mut spawn: MessageWriter<SpawnBallEvent>,
    mut game: ResMut<NextState<GameState>>,
    ui: Res<State<UiState>>,
    mut next_ui: ResMut<NextState<UiState>>,
) {
    if keys.just_pressed(controls.toggle_key_ui) {
        next_ui.set(if *ui == UiState::None {
            UiState::Controls
        } else {
            UiState::None
        });
    }
    if keys.just_pressed(KeyCode::KeyU) {
        game.set(GameState::GameOver);
    }
    if starter.automatic() {
        return;
    }
    if keys.just_pressed(KeyCode::ControlLeft)
        || pads.iter().any(|pad| pad.just_pressed(GamepadButton::East))
    {
        spawn.write(SpawnBallEvent);
    }
    if keys.just_pressed(controls.charge_ball_starter)
        || pads
            .iter()
            .any(|pad| pad.just_pressed(GamepadButton::South))
    {
        launch.set(BallStarterState::Charge);
    }
}

fn mouse_input(
    mut cmds: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    btn: Res<ButtonInput<MouseButton>>,
    mut cam_state: ResMut<NextState<CameraState>>,
    mut cursor_options: Single<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if btn.just_pressed(MouseButton::Left) {
        ball::spawn(
            &mut cmds,
            &mut meshes,
            &mut materials,
            Vec3::new(0., 0.2, 0.),
        );
    }

    if btn.just_pressed(MouseButton::Right) {
        cursor_options.grab_mode = CursorGrabMode::Locked;
        cursor_options.visible = false;
        cam_state.set(CameraState::FpsCamera);
    }
}

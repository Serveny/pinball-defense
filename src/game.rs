use self::ball::PinBall;
use self::game_over::GameOverScreen;
pub use self::save::{
    list_saves, load_game, next_save_path, save_game, spawn_save_screenshot, thumbnail_path,
};
use self::ui::UiState;
use self::world::{PinballWorld, spawn_pinball_world};
use crate::AppState;
use crate::prelude::*;
use crate::settings::GraphicsSettings;
pub use controls::KeyboardControls;
use std::f32::consts::PI;

mod analog_counter;
mod audio;
mod ball;
mod ball_starter;
mod camera;
mod cfg;
mod controls;
mod enemy;
mod events;
mod extra;
mod flipper;
mod game_over;
mod health;
mod hit_fx;
mod level;
mod light;
mod particles;
mod pinball_menu;
mod player_life;
mod progress;
mod save;
mod stats;
mod tower;
mod ui;
mod unlock;
mod wave;
mod world;

#[derive(States, PartialEq, Eq, Clone, Copy, Debug, Hash, Default)]
pub(crate) enum GameState {
    #[default]
    None,
    Init,
    Ingame,
    Pause,
    GameOver,
}

fn events_active(state: Res<State<GameState>>) -> bool {
    matches!(state.get(), GameState::Ingame | GameState::Pause)
}

pub fn plugin(app: &mut App) {
    app.init_state::<GameState>()
        .init_resource::<IngameTime>()
        .add_plugins((
            load_assets,
            ball::plugin,
            camera::plugin,
            tower::plugin,
            controls::plugin,
            pinball_menu::plugin,
            events::plugin,
            progress::plugin,
            enemy::plugin,
            wave::plugin,
            level::plugin,
            analog_counter::plugin,
            audio::plugin,
            save::plugin,
            stats::plugin,
        ))
        .add_plugins((
            health::plugin,
            hit_fx::plugin,
            player_life::plugin,
            light::plugin,
            flipper::plugin,
            ball_starter::plugin,
            extra::plugin,
            ui::plugin,
            unlock::plugin,
        ))
        .add_systems(
            OnEnter(GameState::Init),
            (setup_ambient_lights, spawn_pinball_world, start_game),
        )
        .add_systems(
            Update,
            (tick_ingame_timer_system, save_and_exit_system).run_if(in_state(GameState::Ingame)),
        )
        .add_systems(OnEnter(AppState::Game), init_game)
        .add_systems(
            OnExit(AppState::Game),
            (despawn_game_system, reset_game_state),
        )
        .add_systems(OnEnter(GameState::Pause), pause_times)
        .add_systems(OnEnter(GameState::Ingame), resume_times)
        .add_systems(
            OnEnter(GameState::GameOver),
            (game_over::spawn, pause_times),
        )
        .add_systems(
            Update,
            game_over::action_handler.run_if(in_state(GameState::GameOver)),
        )
        .add_systems(OnExit(GameState::GameOver), despawn_game_system);
}

fn init_game(mut game_state: ResMut<NextState<GameState>>) {
    game_state.set(GameState::Init);
}

fn save_and_exit_system(
    mut cmds: Commands,
    args: Res<crate::CliArgs>,
    mut exit_ev: MessageWriter<AppExit>,
) {
    let Some(path) = &args.save else {
        return;
    };
    save_game(&mut cmds, path.clone());
    exit_ev.write(AppExit::Success);
}

fn start_game(
    mut cmds: Commands,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut ui_state: ResMut<NextState<UiState>>,
) {
    cmds.insert_resource(IngameTime::default());
    next_game_state.set(GameState::Ingame);
    ui_state.set(UiState::Controls);
}

#[derive(Resource, Deref, DerefMut, Default)]
struct IngameTime(f32);

fn tick_ingame_timer_system(mut ig_time: ResMut<IngameTime>, time: Res<Time>) {
    **ig_time += time.delta_secs();
}

fn setup_ambient_lights(mut cmds: Commands, g_sett: Res<GraphicsSettings>) {
    cmds.insert_resource(GlobalAmbientLight {
        color: Color::WHITE,
        brightness: 0.2,
        affects_lightmapped_meshes: true,
    });
    cmds.spawn((
        DirectionalLight {
            illuminance: 8000.0,
            shadow_maps_enabled: g_sett.is_shadows,
            ..default()
        },
        Transform::from_xyz(0.0, -0.0, 2.0).with_rotation(Quat::from_rotation_x(-PI / 4.)),
    ));
}

fn pause_times(mut physics: ResMut<Time<Physics>>, mut clock: ResMut<Time<Virtual>>) {
    physics.pause();
    clock.pause();
}

fn resume_times(mut physics: ResMut<Time<Physics>>, mut clock: ResMut<Time<Virtual>>) {
    physics.unpause();
    clock.unpause();
}

type QGameRoots<'w, 's> = Query<
    'w,
    's,
    Entity,
    Or<(
        With<GameOverScreen>,
        With<PinBall>,
        With<PinballWorld>,
        With<Camera>,
        With<DirectionalLight>,
    )>,
>;

fn despawn_game_system(
    mut cmds: Commands,
    physics_time: ResMut<Time<Physics>>,
    virtual_time: ResMut<Time<Virtual>>,
    q_game: QGameRoots,
) {
    for entity in &q_game {
        cmds.entity(entity).try_despawn();
    }
    resume_times(physics_time, virtual_time);
}

fn reset_game_state(mut game_state: ResMut<NextState<GameState>>) {
    game_state.set(GameState::None);
}

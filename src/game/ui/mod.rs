use super::{GameState, camera::PinballCamera, progress};
use crate::AppState;
use crate::prelude::*;

mod controls;
mod event_banner;
pub(super) mod floating_text;
mod progress_bar;

#[derive(States, Default, Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum UiState {
    #[default]
    None,
    Controls,
}

pub fn plugin(app: &mut App) {
    app.init_state::<UiState>()
        .add_systems(OnEnter(UiState::Controls), controls::spawn)
        .add_systems(
            Update,
            (controls::position, controls::fade).run_if(in_state(UiState::Controls)),
        )
        .add_systems(
            Update,
            (
                (
                    progress_bar::spawn,
                    progress_bar::update.after(progress::update_progress),
                )
                    .chain(),
                (floating_text::spawn_system, floating_text::update_system).chain(),
                (
                    event_banner::spawn,
                    event_banner::add_unlocks,
                    event_banner::update,
                )
                    .chain(),
            )
                .run_if(in_state(GameState::Ingame)),
        )
        .add_systems(
            OnExit(AppState::Game),
            |mut next: ResMut<NextState<UiState>>| next.set(UiState::None),
        );
}

fn project_3d_to_2d_screen(obj_pos: Vec3, cam_trans: &GlobalTransform, cam: &Camera) -> Vec2 {
    cam.world_to_viewport(cam_trans, obj_pos)
        .unwrap_or_default()
}

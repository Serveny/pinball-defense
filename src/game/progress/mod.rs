mod bar;
mod radial;

pub use bar::spawn;
pub use radial::{RadialProgressBar, RadialProgressCasing, RadialProgressGlow, spawn_radial};

use super::{GameState, events_active};
use crate::prelude::*;
#[cfg(test)]
use crate::utils::RelEntity;

pub const ENEMY_HEALTH_COLOR: Color = Color::srgb_u8(235, 55, 55);
pub const UPGRADE_PROGRESS_COLOR: Color = Color::srgb_u8(255, 150, 35);
pub const EXTRA_FIELD_PROGRESS_COLOR: Color = Color::srgb_u8(50, 200, 230);
pub const PLAYER_HEALTH_COLOR: Color = Color::srgb_u8(90, 220, 80);

fn neon_material(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        emissive: color.to_linear() * 4.,
        ..default()
    }
}

pub(crate) fn level_glow_material(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        emissive: color.to_linear(),
        ..default()
    }
}

pub fn plugin(app: &mut App) {
    app.add_message::<ProgressBarCountUpEvent>()
        .add_message::<ProgressBarFullEvent>()
        .add_message::<ProgressBarResetEvent>()
        .register_type::<Progress>()
        .add_systems(
            Update,
            (update_progress, notify_full).chain().run_if(events_active),
        )
        .add_systems(
            Update,
            (bar::scale_system, radial::radial_rotation_system)
                .after(update_progress)
                .run_if(in_state(GameState::Ingame)),
        );
}

#[derive(Component, Clone, Default, Reflect)]
#[reflect(Component)]
pub struct Progress(pub f32);

#[derive(Message)]
pub struct ProgressBarCountUpEvent(pub Entity, pub f32);

#[derive(Message)]
pub struct ProgressBarFullEvent(pub Entity);

#[derive(Message)]
pub struct ProgressBarResetEvent(pub Entity);

pub(super) fn update_progress(
    mut hits: MessageReader<ProgressBarCountUpEvent>,
    mut resets: MessageReader<ProgressBarResetEvent>,
    mut progress: Query<&mut Progress>,
) {
    for &ProgressBarCountUpEvent(id, amount) in hits.read() {
        let Ok(mut value) = progress.get_mut(id) else {
            continue;
        };
        let next = (value.0 + amount).clamp(0., 1.);
        if value.0 != next {
            value.0 = next;
        }
    }
    for reset in resets.read() {
        if let Ok(mut value) = progress.get_mut(reset.0) {
            value.0 = 0.;
        }
    }
}

fn notify_full(
    progress: Query<(Entity, &Progress), Changed<Progress>>,
    mut full: MessageWriter<ProgressBarFullEvent>,
) {
    for (id, value) in progress {
        if value.0 >= 1. {
            full.write(ProgressBarFullEvent(id));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_bar_colors_emit_light() {
        for color in [
            ENEMY_HEALTH_COLOR,
            UPGRADE_PROGRESS_COLOR,
            EXTRA_FIELD_PROGRESS_COLOR,
            PLAYER_HEALTH_COLOR,
        ] {
            let material = neon_material(color);
            assert_eq!(material.base_color, color);
            assert_eq!(material.emissive, color.to_linear() * 4.);
            assert!(
                material
                    .emissive
                    .red
                    .max(material.emissive.green)
                    .max(material.emissive.blue)
                    > 1.
            );
        }
    }

    #[test]
    fn one_full_event_per_owner_even_with_multiple_views() {
        let mut app = App::new();
        app.add_message::<ProgressBarFullEvent>()
            .add_message::<ProgressBarCountUpEvent>()
            .add_message::<ProgressBarResetEvent>()
            .add_systems(Update, (update_progress, notify_full).chain());
        let world = app.world_mut();
        let owner = world.spawn(Progress(0.75)).id();
        world.spawn((RelEntity(owner), RadialProgressBar::default()));
        world.spawn(RelEntity(owner));
        for _ in 0..2 {
            world.write_message(ProgressBarCountUpEvent(owner, 0.25));
        }
        app.update();
        let events = app.world().resource::<Messages<ProgressBarFullEvent>>();
        assert_eq!(
            events
                .get_cursor()
                .read(events)
                .map(|event| event.0)
                .collect::<Vec<_>>(),
            [owner]
        );
    }
}

use super::{Progress, neon_material};
use crate::game::health::Health;
use crate::prelude::*;
use crate::utils::RelEntity;

#[derive(Component)]
pub(super) struct ProgressBar;

pub fn spawn(
    spawner: &mut ChildSpawnerCommands,
    assets: &PinballDefenseGltfAssets,
    mats: &mut Assets<StandardMaterial>,
    rel_id: Entity,
    transform: Transform,
    color: Color,
    init_val: f32,
) {
    let frame = mats.add(StandardMaterial {
        base_color: Color::BLACK,
        perceptual_roughness: 0.4,
        metallic: 0.6,
        reflectance: 0.5,
        ..default()
    });
    let background = mats.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.2,
        reflectance: 0.1,
        ..default()
    });
    let fill = mats.add(neon_material(color));
    spawner.spawn((
        part("Progress Frame", &assets.progress_bar_frame, &frame),
        transform,
        children![
            (
                part("Progress Bar", &assets.progress_bar, &fill),
                Transform::from_xyz(0.003, -0.034, 0.003).with_scale(Vec3::new(1., init_val, 1.)),
                ProgressBar,
                RelEntity(rel_id),
            ),
            (
                part("Progress Background", &assets.progress_bar, &background),
                Transform::from_xyz(0.003, -0.034, 0.002),
            ),
        ],
    ));
}

pub(super) fn scale_system(
    bars: Query<(&mut Transform, &RelEntity), With<ProgressBar>>,
    progress: Query<&Progress>,
    health: Query<&Health>,
    time: Res<Time>,
) {
    let step = time.delta_secs() * 0.5;
    for (mut transform, owner) in bars {
        let target = if let Ok(value) = progress.get(owner.0) {
            value.0
        } else if let Ok(health) = health.get(owner.0) {
            health.fraction()
        } else {
            continue;
        };
        let delta = target - transform.scale.y;
        if delta != 0. {
            transform.scale.y += delta.clamp(-step, step);
        }
    }
}

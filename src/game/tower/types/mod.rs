use super::{ShotLight, animations, target};
use crate::prelude::*;

pub(super) mod gun;
pub(super) mod microwave;
pub(super) mod tesla;

#[derive(Component, Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum TowerType {
    Gun,
    Tesla,
    Microwave,
}

fn shot_spot(
    tower: Entity,
    shadows: bool,
    color: Color,
    emitter: Vec3,
    direction: Vec3,
) -> impl Bundle {
    (
        SpotLight {
            intensity: 0.,
            color,
            shadow_maps_enabled: shadows,
            inner_angle: 0.02,
            outer_angle: 0.8,
            ..default()
        },
        Transform::from_translation(emitter).looking_to(direction, Vec3::Z),
        Visibility::Hidden,
        ShotLight(tower),
    )
}

use super::target::{AimFirstEnemy, ConeAim, ConeFov, SightRadius};
use super::{TowerType, animations::RotateToTarget, shot_spot};
use crate::game::cfg::CONFIG;
use crate::game::tower::speed::SlowDownFactor;
use crate::prelude::*;
use crate::utils::RelEntity;
use bevy::color::palettes::css::ORANGE_RED;

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(
    TowerType::Microwave,
    Name::new("Microwave Tower"),
    SightRadius(0.3),
    AimFirstEnemy,
    SlowDownFactor(CONFIG.microwave_slowdown_base),
    ConeFov(CONFIG.cone_fov_base_deg.to_radians()),
)]
pub struct MicrowaveTower;

pub(in super::super) const MW_DISH_PIVOT: Vec3 = Vec3::new(0., 0.07573, 0.08419);
pub(in super::super) const MW_EMITTER_LOCAL: Vec3 = Vec3::new(0., 0.10362, 0.09272);
const MW_DISH_AXIS: Vec3 = Vec3::new(0., 0.9563, 0.2924);
const MW_DISH_MIN_ELEVATION: f32 = -50_f32.to_radians();
const MW_DISH_MAX_ELEVATION: f32 = 40_f32.to_radians();

pub(in super::super) fn build_view(
    tower: &mut ChildSpawnerCommands,
    a: &PinballDefenseGltfAssets,
    shadows: bool,
) {
    let id = tower.target_entity();
    let iron = &a.microwave_dark_iron_material;
    let brass = &a.microwave_brass_material;
    let copper = &a.microwave_copper_material;
    let boiler = part("Boiler", &a.mw_boiler, iron);
    let offset = Transform::from_translation(-MW_DISH_PIVOT);
    let emitter = MW_EMITTER_LOCAL - MW_DISH_PIVOT;
    let flash = shot_spot(id, shadows, ORANGE_RED.into(), emitter, MW_DISH_AXIS);
    let pivot = (
        Name::new("Dish Pivot"),
        spatial_from_pos(MW_DISH_PIVOT),
        ConeAim(MW_DISH_AXIS),
        RelEntity(id),
        children![
            (part("Dish", &a.mw_dish_assembly, brass), offset),
            (part("Dish Rim", &a.mw_dish_rim, iron), offset),
            (Name::new("Slow Down Flash"), flash),
        ],
    );
    tower.spawn((
        boiler,
        Transform::from_xyz(0., 0., 0.04),
        RotateToTarget,
        children![
            part("Trim", &a.mw_boiler_trim, brass),
            part("Pipes", &a.mw_pipes, copper),
            part("Gauges", &a.mw_gauges, &a.microwave_ivory_material),
            part("Dish Mount", &a.mw_mount_iron, iron),
            part("Dish Mount Brass", &a.mw_mount_brass, brass),
            part("Dish Mount Copper", &a.mw_mount_copper, copper),
            pivot,
        ],
    ));
}

pub(in super::super) fn rotate_dish_to_target_system(
    mut q_pivot: Query<(&mut Transform, &GlobalTransform, &RelEntity), With<ConeAim>>,
    q_tower: Query<&AimFirstEnemy>,
) {
    for (mut transform, global, rel_id) in q_pivot.iter_mut() {
        if let Ok(aim) = q_tower.get(rel_id.0)
            && let Some(target) = aim.position
        {
            let direction = target - global.translation();
            if direction != Vec3::ZERO {
                transform.rotation = Quat::from_rotation_x(dish_pitch(direction));
            }
        }
    }
}

fn dish_pitch(direction: Vec3) -> f32 {
    (direction.z.atan2(direction.truncate().length()) - MW_DISH_AXIS.z.atan2(MW_DISH_AXIS.y))
        .clamp(MW_DISH_MIN_ELEVATION, MW_DISH_MAX_ELEVATION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pitch_is_relative_to_the_modeled_dish_angle() {
        assert!(dish_pitch(MW_DISH_AXIS).abs() < 0.0001);
        assert!((dish_pitch(Vec3::Y) + 17_f32.to_radians()).abs() < 0.001);
    }

    #[test]
    fn pitch_is_clamped() {
        let min = dish_pitch(Vec3::new(0., 0.1, -1.));
        let max = dish_pitch(Vec3::new(0., 1., 2.));
        assert!(min == MW_DISH_MIN_ELEVATION);
        assert!(max == MW_DISH_MAX_ELEVATION);
    }
}

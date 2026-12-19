use super::{TowerType, animations::RotateToTarget, shot_spot};
use crate::game::tower::{
    TowerReady,
    damage::DamageOverTime,
    fx::MuzzleEffectAssets,
    target::{AimFirstEnemy, SightRadius, Targets},
};
use crate::prelude::*;
use crate::utils::RelEntity;
use bevy_hanabi::{EffectSpawner, ParticleEffect};

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(
    TowerType::Gun,
    Name::new("Gun Tower"),
    SightRadius(0.3),
    AimFirstEnemy,
    DamageOverTime(100.)
)]
pub struct GunTower;

#[derive(Component)]
pub(in super::super) struct GunTowerBarrel;

#[derive(Component)]
pub(in super::super) struct GunFiringEffects;

const BARREL_AXIS_Z: f32 = 0.0496;
const MUZZLE: Vec3 = Vec3::new(0., 0.087, 0.0535);

pub(in super::super) fn build_view(
    tower: &mut ChildSpawnerCommands,
    a: &PinballDefenseGltfAssets,
    shadows: bool,
    fx: &MuzzleEffectAssets,
) {
    let id = tower.target_entity();
    let mounting = part(
        "Mounting",
        &a.mg_tower_mounting,
        &a.mg_tower_dark_iron_material,
    );
    let trim = part("Trim", &a.mg_tower_trim, &a.mg_tower_brass_material);
    let head = part("Head", &a.mg_tower_head, &a.mg_tower_copper_material);
    let barrels = part("Barrels", &a.mg_tower_barrels, &a.mg_tower_steel_material);
    let muzzle = shot_spot(id, shadows, Color::srgb_u8(215, 205, 117), MUZZLE, Vec3::Y);
    let effect = |name, handle| {
        (
            Name::new(name),
            ParticleEffect::new(handle),
            Transform::from_translation(MUZZLE),
            GunFiringEffects,
            RelEntity(id),
        )
    };
    let head = (
        head,
        children![
            (
                barrels,
                Transform::from_xyz(0., 0., BARREL_AXIS_Z),
                GunTowerBarrel,
                RelEntity(id)
            ),
            (Name::new("Muzzle Flash"), muzzle),
            effect("Muzzle Flash Effect", fx.flash.clone()),
            effect("Barrel Smoke Effect", fx.smoke.clone()),
        ],
    );
    tower.spawn((mounting, RotateToTarget, children![trim, head]));
}

pub(in super::super) fn shoot_animation_system(
    time: Res<Time>,
    towers: Query<&Targets, With<TowerReady>>,
    mut barrels: Query<(&mut Transform, &RelEntity), With<GunTowerBarrel>>,
    mut effects: Query<(&mut EffectSpawner, &RelEntity), With<GunFiringEffects>>,
) {
    let firing = |id| towers.get(id).is_ok_and(|targets| !targets.0.is_empty());
    for (mut barrel, tower) in &mut barrels {
        if firing(tower.0) {
            barrel.rotate_y(time.delta_secs() * 36.);
        } else if barrel.rotation != Quat::IDENTITY {
            barrel.rotation = Quat::IDENTITY;
        }
    }
    for (mut spawner, tower) in &mut effects {
        let active = firing(tower.0);
        if spawner.active != active {
            spawner.active = active;
        }
    }
}

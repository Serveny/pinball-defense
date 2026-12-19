use super::{TowerType, animations::RotateAlways};
use crate::game::tower::damage::DamageOverTime;
use crate::game::tower::target::{SightRadius, TargetAllInReach, Targets};
use crate::game::tower::{ShotLight, TowerReady};
use crate::prelude::*;
use bevy::color::palettes::css::BLUE;

const MODEL_LIFT: f32 = 0.031;
pub(in super::super) const ELECTRODE_Z: f32 = MODEL_LIFT + 0.126;
const TUBE_GLOW: LinearRgba = LinearRgba::rgb(1.2, 0.55, 0.15);
const TUBE_IDLE_GLOW: f32 = 0.2;
const TUBE_FIRING_GLOW: f32 = 1.6;

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(
    TowerType::Tesla,
    Name::new("Tesla Tower"),
    SightRadius(0.15),
    TargetAllInReach,
    DamageOverTime(33.)
)]
pub struct TeslaTower;

#[derive(Component)]
pub(in super::super) struct TeslaTubes;

pub(in super::super) fn build_view(
    tower: &mut ChildSpawnerCommands,
    a: &PinballDefenseGltfAssets,
    shadows: bool,
    materials: &mut Assets<StandardMaterial>,
) {
    let lift = Transform::from_xyz(0., 0., MODEL_LIFT);
    let model = |name, mesh, material| (part(name, mesh, material), lift);
    let copper = &a.tesla_copper_material;
    let brass = &a.tesla_brass_material;
    let enamel = &a.tesla_enamel_material;
    let glass = materials
        .get(&a.tesla_glass_material)
        .cloned()
        .unwrap_or_default();
    let tube_mat = materials.add(glass);
    let tubes = model("Tesla Glass Tubes", &a.tesla_glass_tubes, &tube_mat);
    let dome = model("Tesla Dome", &a.tesla_dome, copper);
    tower.spawn(model("Tesla Copper Parts", &a.tesla_copper_parts, copper));
    tower.spawn(model("Tesla Brass Parts", &a.tesla_brass_parts, brass));
    tower.spawn(model("Tesla Gauge Face", &a.tesla_gauge_face, enamel));
    tower.spawn((tubes, TeslaTubes));
    tower.spawn((dome, RotateAlways));
    tower.spawn((
        Name::new("Shot Flash"),
        PointLight {
            intensity: 0.,
            color: BLUE.into(),
            shadow_maps_enabled: shadows,
            ..default()
        },
        Transform::from_xyz(0., 0., ELECTRODE_Z),
        Visibility::Hidden,
        ShotLight(tower.target_entity()),
    ));
}

pub(in super::super) fn shot_animation_system(
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    towers: Query<&Targets, With<TowerReady>>,
    tubes: Query<(&MeshMaterial3d<StandardMaterial>, &ChildOf), With<TeslaTubes>>,
) {
    for (tube, tower) in &tubes {
        if let Ok(targets) = towers.get(tower.parent())
            && let Some(mut mat) = materials.get_mut(tube.id())
        {
            let strength = if targets.0.is_empty() {
                TUBE_IDLE_GLOW
            } else {
                let pulse = 0.5 + 0.5 * (time.elapsed_secs() * 12.).sin();
                TUBE_IDLE_GLOW + pulse * (TUBE_FIRING_GLOW - TUBE_IDLE_GLOW)
            };
            mat.emissive = TUBE_GLOW * strength;
        }
    }
}

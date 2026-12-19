use crate::game::particles::SphereFx;
use crate::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy_hanabi::{EffectAsset, SimulationSpace, SpawnerSettings};

pub(super) mod microwave;
pub(super) mod tesla;

#[derive(Resource)]
pub(super) struct MuzzleEffectAssets {
    pub(super) flash: Handle<EffectAsset>,
    pub(super) smoke: Handle<EffectAsset>,
}

impl FromWorld for MuzzleEffectAssets {
    fn from_world(world: &mut World) -> Self {
        let mut effects = world.resource_mut::<Assets<EffectAsset>>();
        let flash = SphereFx {
            radius: 0.002,
            velocity_origin: Vec3::NEG_Y * 0.02,
            speed: 0.7,
            lifetime: 0.04,
            drag: 4.,
            ..default()
        }
        .build(
            "mg_muzzle_flash",
            64,
            SpawnerSettings::burst(24.0.into(), 0.1.into()).with_starts_active(false),
            &[
                (0., Vec4::new(12., 9., 3., 1.)),
                (0.35, Vec4::new(6., 3., 1., 0.8)),
                (1., Vec4::ZERO),
            ],
            &[(0., 0.05), (1., 0.005)],
        )
        .with_simulation_space(SimulationSpace::Local)
        .with_alpha_mode(bevy_hanabi::AlphaMode::Add);
        let smoke = SphereFx {
            radius: 0.012,
            speed: 0.02,
            velocity: Some(Vec3::Z * 0.04),
            lifetime: 0.8,
            acceleration: Vec3::Z * 0.04,
            drag: 0.6,
            ..default()
        }
        .build(
            "mg_barrel_smoke",
            64,
            SpawnerSettings::rate(12.0.into()).with_starts_active(false),
            &[
                (0., Vec4::new(0.35, 0.33, 0.3, 0.)),
                (0.15, Vec4::new(0.35, 0.33, 0.3, 0.6)),
                (1., Vec4::new(0.3, 0.28, 0.26, 0.)),
            ],
            &[(0., 0.02), (1., 0.09)],
        );
        Self {
            flash: effects.add(flash),
            smoke: effects.add(smoke),
        }
    }
}

fn additive_material(world: &mut World, emissive: LinearRgba) -> Handle<StandardMaterial> {
    world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            base_color: Color::WHITE,
            emissive,
            unlit: true,
            alpha_mode: AlphaMode::Add,
            cull_mode: None,
            ..default()
        })
}

fn colored_mesh(positions: Vec<[f32; 3]>, colors: Vec<[f32; 4]>, indices: Vec<u16>) -> Mesh {
    let count = positions.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 0., 1.]; count])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0., 0.]; count])
    .with_inserted_indices(Indices::U16(indices))
}

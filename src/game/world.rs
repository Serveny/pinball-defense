use super::events::collision::GameLayer;

use super::analog_counter;
use super::light::LevelUpLamp;
use super::light::spawn_lamp;
use super::pinball_menu::pinball_menu_glass;
use super::player_life::spawn_life_bar;
use super::tower::foundation;
use crate::assets::PinballDefenseGltfAssets;
use crate::generated::world_1::colliders;
use crate::prelude::*;
use crate::settings::GraphicsSettings;
use bevy::color::palettes::css::{RED, TOMATO};

pub type QueryWorld<'w, 's> = Query<'w, 's, Entity, With<PinballWorld>>;

#[derive(Component)]
pub struct PinballWorld;

#[derive(Component)]
pub struct WorldFrame;

pub fn spawn_pinball_world(
    mut cmds: Commands,
    mut mats: ResMut<Assets<StandardMaterial>>,
    gltf_assets: Res<PinballDefenseGltfAssets>,
    g_sett: Res<GraphicsSettings>,
) {
    let assets = gltf_assets.as_ref();
    cmds.spawn((
        PinballWorld,
        Name::new("Pinball World"),
        Transform::default(),
        Visibility::default(),
    ))
    .with_children(|p| {
        p.spawn(part("World", &assets.world_1, &assets.world_1_material));
        p.spawn(part("Road", &assets.road_mesh, &assets.road_material));
        p.spawn((
            Name::new("World Frame Collider"),
            WorldFrame,
            CollisionLayers::new(GameLayer::Map, GameLayer::Ball),
            RigidBody::Static,
        ))
        .with_children(|p| {
            for coll in colliders::colliders() {
                p.spawn((
                    coll,
                    WorldFrame,
                    DebugRender::default().with_collider_color(RED.into()),
                    CollisionMargin(0.008),
                ));
            }
        });

        super::ball_starter::spawn(p, assets);
        super::flipper::spawn(p, assets);
        analog_counter::spawn(p, assets);
        for (i, pos) in TOWER_POSIS.into_iter().enumerate() {
            p.spawn(foundation::build_mark(assets, pos, i));
        }
        super::extra::spawn_fields(p, &g_sett, EXTRA_FIELD_POSIS);

        let life_bar_trans = Transform {
            translation: Vec3::new(1.15, -0.035, -0.05),
            scale: Vec3::new(4., 4., 4.),
            ..default()
        };
        spawn_life_bar(p, life_bar_trans);
        p.spawn(pinball_menu_glass(assets, &mut mats));
        let level_lamp_pos = Vec3::new(1., 0.31, 0.06);
        spawn_lamp(
            p,
            &mut mats,
            assets,
            &g_sett,
            level_lamp_pos,
            TOMATO.into(),
            LevelUpLamp,
        );
    });
}

const TOWER_POSIS: [Vec3; 19] = [
    Vec3::new(-0.7, -0.49, -0.04),
    Vec3::new(-1.035, 0., -0.04),
    Vec3::new(-0.89, -0.49, -0.04),
    Vec3::new(-0.5, -0.4, -0.04),
    Vec3::new(-0.3, -0.51, -0.04),
    Vec3::new(-0.7, -0.2, -0.04),
    Vec3::new(-0.89, -0.21, -0.04),
    Vec3::new(-0.3, -0.17, -0.04),
    Vec3::new(0.1, -0.51, -0.04),
    Vec3::new(-0.5, 0.4, -0.04),
    Vec3::new(-0.904, -0.0, -0.04),
    Vec3::new(-0.1, 0.01, -0.04),
    Vec3::new(0.01, 0.4, -0.04),
    Vec3::new(-0.24, 0.4, -0.04),
    Vec3::new(-0.1, -0.26, -0.04),
    Vec3::new(-0.3, 0.17, -0.04),
    Vec3::new(-0.904, 0.24, -0.04),
    Vec3::new(-0.5, 0., -0.04),
    Vec3::new(0.11, 0.17, -0.04),
];

const EXTRA_FIELD_POSIS: [Vec3; 4] = [
    Vec3::new(-0.65, 0.18, -0.048),
    Vec3::new(-0.8, -0.35, -0.048),
    Vec3::new(-1.1, -0.55, -0.048),
    Vec3::new(-0.1, -0.57, -0.048),
];

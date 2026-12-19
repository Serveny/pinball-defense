use super::{GameState, events_active};
use crate::game::ball::CollisionWithBallEvent;
use crate::game::pinball_menu::SelectedFoundation;
use crate::prelude::*;
use crate::settings::GraphicsSettings;
use bevy::color::palettes::css::ANTIQUE_WHITE;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (flash_light_system, fade_out).run_if(in_state(GameState::Ingame)),
    )
    .add_systems(Update, light_contacts.after(fade_out).run_if(events_active));
}

#[derive(Component)]
pub struct LevelUpLamp;

#[derive(Component)]
pub(super) struct ContactLight;

pub(super) fn contact_light_bundle(g_sett: &GraphicsSettings, color: Color) -> impl Bundle {
    (
        Name::new("Contact Light"),
        PointLight {
            intensity: 0.,
            color,
            shadow_maps_enabled: g_sett.is_shadows,
            radius: 0.01,
            range: 0.5,
            ..default()
        },
        Transform::from_xyz(0., 0., 0.005),
        Visibility::Hidden,
        ContactLight,
    )
}

#[derive(Component)]
pub(super) struct FlashLight;

#[derive(Component)]
pub(super) struct LightOnCollision;

const LIGHT_INTENSITY: f32 = 48000.;

fn light_contacts(
    mut cmds: Commands,
    mut hits: MessageReader<CollisionWithBallEvent>,
    selected: Query<Entity, Added<SelectedFoundation>>,
    owners: Query<&Children, With<LightOnCollision>>,
    mut lights: Query<
        (&mut Visibility, &mut PointLight),
        (With<ContactLight>, Without<FlashLight>),
    >,
) {
    let contacts = hits.read().map(|hit| (hit.1, false));
    for (id, flash) in contacts.chain(selected.iter().map(|id| (id, true))) {
        let Ok(children) = owners.get(id) else {
            continue;
        };
        for child in children.iter() {
            if let Ok((mut visibility, mut light)) = lights.get_mut(child) {
                *visibility = Visibility::Inherited;
                light.intensity = LIGHT_INTENSITY;
                if flash {
                    cmds.entity(child).insert(FlashLight);
                }
            }
        }
    }
}

fn fade_out(
    lights: Query<(&mut Visibility, &mut PointLight), (With<ContactLight>, Without<FlashLight>)>,
    time: Res<Time>,
) {
    for (mut visibility, mut light) in lights {
        if *visibility != Visibility::Hidden {
            light.intensity = (light.intensity - time.delta_secs() * LIGHT_INTENSITY).max(0.);
            if light.intensity == 0. {
                *visibility = Visibility::Hidden;
            }
        }
    }
}

fn flash_light_system(mut q_light: Query<&mut PointLight, With<FlashLight>>, time: Res<Time>) {
    for mut light in q_light.iter_mut() {
        light.intensity = ((time.elapsed_secs() * 16.).sin() + 1.) * LIGHT_INTENSITY * 0.5;
    }
}

#[derive(Component)]
pub(super) struct SightRadiusLight;

pub(super) fn sight_radius_light(range: f32) -> impl Bundle {
    (
        Name::new("Sight Radius Light"),
        SpotLight {
            intensity: 18000.,
            color: ANTIQUE_WHITE.into(),
            shadow_maps_enabled: false,
            radius: 3.,
            range: 3.,
            outer_angle: range,
            inner_angle: range,
            ..default()
        },
        Transform::from_xyz(0., 0., 1.).looking_to(Vec3::NEG_Z, Vec3::Z),
        Visibility::Inherited,
        SightRadiusLight,
    )
}

pub fn spawn_lamp(
    p: &mut ChildSpawnerCommands,
    mats: &mut Assets<StandardMaterial>,
    assets: &PinballDefenseGltfAssets,
    g_sett: &GraphicsSettings,
    pos: Vec3,
    color: Color,
    light_comp: impl Component,
) {
    p.spawn((Name::new("Lamp"), spatial_from_pos(pos)))
        .with_children(|p| {
            p.spawn((
                Mesh3d(assets.lamp_bulb.clone()),
                MeshMaterial3d(mats.add(StandardMaterial {
                    base_color: color,
                    perceptual_roughness: 0.,
                    metallic: 0.,
                    reflectance: 0.8,
                    alpha_mode: AlphaMode::Multiply,
                    ..default()
                })),
            ));
            p.spawn((
                Mesh3d(assets.lamp_thread.clone()),
                MeshMaterial3d(assets.lamp_thread_material.clone()),
            ));
            p.spawn((
                PointLight {
                    intensity: 0.,
                    color,
                    shadow_maps_enabled: g_sett.is_shadows,
                    radius: 0.01,
                    range: 2.,
                    ..default()
                },
                light_comp,
                Visibility::Hidden,
                Transform::from_xyz(0., 0., 0.035),
            ));
        });
}

use super::audio::SoundEvent;
use super::ball::{CollisionWithBallEvent, PinBall};
use super::events::{collision::GameLayer, tween_completed::AfterTween};
use super::progress::Progress;
use super::tower::{SpawnTowerEvent, TowerType, foundation::TowerFoundation};
use super::unlock::TowerUnlocks;
use super::world::QueryWorld;
use super::{GameState, events_active};
use crate::prelude::*;
use crate::settings::GraphicsSettings;
use bevy::color::palettes::css::{BEIGE, GREEN};
use bevy_tweening::lens::TransformRotateZLens;
use bevy_tweening::{Delay, Tween, TweenAnim};
use std::time::Duration;

pub fn plugin(app: &mut App) {
    app.add_message::<PinballMenuEvent>()
        .add_message::<TowerMenuExecuteEvent>()
        .add_systems(
            Update,
            (select, spawn).chain().run_if(in_state(GameState::Ingame)),
        )
        .add_systems(Update, (execute, update).chain().run_if(events_active));
}

#[derive(Message)]
pub enum PinballMenuEvent {
    SetReady,
    Deactivate,
    Disable,
}

#[derive(Message)]
pub struct TowerMenuExecuteEvent {
    pub foundation_id: Entity,
}

#[derive(Component)]
pub(super) struct SelectedFoundation;

#[derive(Component)]
enum Menu {
    Opening,
    Ready,
    Active,
    Closing(Timer),
}

#[derive(Component)]
struct Card(TowerType);

#[derive(Component)]
struct CardLight;

const MENU_POS: Vec3 = Vec3::new(1.3, -0.038, 0.);
const START_ANGLE: f32 = -0.58;

fn select(
    mut cmds: Commands,
    foundations: Query<(Entity, &Progress), (With<TowerFoundation>, With<Collider>)>,
    selected: Query<(), With<SelectedFoundation>>,
) {
    if selected.is_empty()
        && let Some((id, _)) = foundations.iter().find(|(_, progress)| progress.0 >= 1.)
    {
        cmds.entity(id).insert(SelectedFoundation);
    }
}

fn spawn(
    mut cmds: Commands,
    mut sounds: MessageWriter<SoundEvent>,
    assets: Res<PinballDefenseGltfAssets>,
    world: QueryWorld,
    menus: Query<(), With<Menu>>,
    graphics: Res<GraphicsSettings>,
    selected: Query<(), With<SelectedFoundation>>,
    towers: Res<TowerUnlocks>,
) {
    let Ok(world) = world.single() else { return };
    if !menus.is_empty() || selected.is_empty() {
        return;
    }
    sounds.write(SoundEvent::PbMenuFadeIn);
    cmds.spawn((
        Name::new("Pinball Tower Menu"),
        ChildOf(world),
        spatial_from_pos(MENU_POS),
        Menu::Opening,
    ))
    .with_children(|p| {
        let spacing = 0.78 / towers.available().count() as f32;
        for (index, tower) in towers.available().enumerate() {
            let angle = 0.39 - (index as f32 + 0.5) * spacing;
            let material = match tower {
                TowerType::Gun => &assets.pinball_menu_element_gun_material,
                TowerType::Tesla => &assets.pinball_menu_element_tesla_material,
                TowerType::Microwave => &assets.pinball_menu_element_microwave_material,
            };
            let rotate = Tween::new(
                EaseFunction::ElasticOut,
                Duration::from_secs(2),
                TransformRotateZLens {
                    start: START_ANGLE + 0.2,
                    end: angle,
                },
            );
            p.spawn((
                Card(tower),
                part(
                    "Pinball Menu Element",
                    &assets.pinball_menu_element,
                    material,
                ),
                Transform::from_rotation(Quat::from_rotation_y(START_ANGLE)),
                TweenAnim::new(Delay::new(Duration::from_millis(100)).then(rotate)),
                AfterTween::ActivatePinballMenu,
                children![(
                    CardLight,
                    SpotLight {
                        intensity: 28000.,
                        color: BEIGE.into(),
                        shadow_maps_enabled: graphics.is_shadows,
                        range: 0.2,
                        inner_angle: 0.2,
                        outer_angle: 0.8,
                        ..default()
                    },
                    Transform::from_xyz(-0.79, 0., 0.).looking_at(Vec3::NEG_X, Vec3::Z),
                    Visibility::Hidden,
                )],
            ));
        }
    });
}

fn update(
    mut cmds: Commands,
    mut events: MessageReader<PinballMenuEvent>,
    mut menus: Query<(Entity, &mut Menu)>,
    cards: Query<(Entity, &Transform), With<Card>>,
    mut lights: Query<&mut Visibility, With<CardLight>>,
    balls: Query<&Transform, With<PinBall>>,
    mut sounds: MessageWriter<SoundEvent>,
    time: Res<Time>,
) {
    let Ok((id, mut menu)) = menus.single_mut() else {
        return;
    };
    if let Menu::Closing(timer) = &mut *menu {
        if timer.tick(time.delta()).is_finished() {
            cmds.entity(id).despawn();
        }
        return;
    }
    let mut deactivate = false;
    let mut close = false;
    for event in events.read() {
        match event {
            PinballMenuEvent::SetReady if matches!(*menu, Menu::Opening) => *menu = Menu::Ready,
            PinballMenuEvent::SetReady => (),
            PinballMenuEvent::Deactivate => deactivate = true,
            PinballMenuEvent::Disable => close = true,
        }
    }
    let active = matches!(*menu, Menu::Active);
    let zone = if active { 0.28..=1. } else { 0.6..=0.8 };
    let in_zone = balls.iter().any(|ball| {
        zone.contains(&ball.translation.x) && (-0.42..=0.46).contains(&ball.translation.y)
    });
    let enabled = !deactivate && in_zone;
    if !close && (matches!(*menu, Menu::Opening) || active == enabled) {
        return;
    }
    *menu = if close {
        sounds.write(SoundEvent::PbMenuFadeOut);
        Menu::Closing(Timer::new(Duration::from_millis(2001), TimerMode::Once))
    } else if enabled {
        sounds.write(SoundEvent::PbMenuActive);
        Menu::Active
    } else {
        Menu::Ready
    };
    for (card, transform) in &cards {
        let mut entity = cmds.entity(card);
        if matches!(*menu, Menu::Active) {
            entity.insert(active_collider());
        } else {
            entity.remove::<Collider>();
        }
        if close {
            let start = transform.rotation.y;
            let duration = Duration::from_secs_f32((start + 0.2) * 2.);
            let rotate = Tween::new(
                EaseFunction::ExponentialInOut,
                duration,
                TransformRotateZLens {
                    start,
                    end: START_ANGLE,
                },
            );
            entity.insert(TweenAnim::new(Delay::new(duration).then(rotate)));
        }
    }
    for mut light in &mut lights {
        *light = if matches!(*menu, Menu::Active) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

fn execute(
    mut hits: MessageReader<CollisionWithBallEvent>,
    mut executed: MessageWriter<TowerMenuExecuteEvent>,
    mut menu: MessageWriter<PinballMenuEvent>,
    mut spawn: MessageWriter<SpawnTowerEvent>,
    cards: Query<&Card, With<Collider>>,
    selected: Query<(Entity, &Transform), With<SelectedFoundation>>,
) {
    let Some(card) = hits.read().find_map(|hit| cards.get(hit.1).ok()) else {
        return;
    };
    if let Ok((foundation_id, transform)) = selected.single() {
        executed.write(TowerMenuExecuteEvent { foundation_id });
        let pos = transform.translation.with_z(-0.025);
        spawn.write(SpawnTowerEvent(card.0, pos));
    }
    menu.write(PinballMenuEvent::Disable);
}

fn active_collider() -> impl Bundle {
    (
        DebugRender::collider(GREEN.into()),
        Sensor,
        Collider::polyline(
            vec![
                Vec2::new(-0.98, -0.09),
                Vec2::new(-0.98, 0.08),
                Vec2::new(-0.83, 0.07),
                Vec2::new(-0.83, -0.07),
            ],
            None,
        ),
        CollisionLayers::new(GameLayer::Map, GameLayer::Ball),
    )
}

pub fn pinball_menu_glass(
    assets: &PinballDefenseGltfAssets,
    mats: &mut Assets<StandardMaterial>,
) -> impl Bundle {
    (
        Name::new("Pinball menu glass"),
        Mesh3d(assets.world_1_menu_glass.clone()),
        MeshMaterial3d(mats.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.,
            metallic: 0.,
            reflectance: 0.6,
            alpha_mode: AlphaMode::Multiply,
            ..default()
        })),
        Transform::from_translation(MENU_POS),
    )
}

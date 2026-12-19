use self::damage::DamageOverTime;
use self::speed::SlowDownFactor;
use self::target::{ConeFov, EnemiesWithinReach, SightRadius, TargetAllInReach, Targets};
use super::audio::SoundEvent;
use super::ball::{CollisionWithBallEvent, PinBall};
use super::cfg::CONFIG;
use super::events::collision::GameLayer;
use super::events::tween_completed::AfterTween;
use super::level::{BallCollisionPoints, PointsEvent, PointsKind};
use super::light::{LightOnCollision, SightRadiusLight, contact_light_bundle, sight_radius_light};
use super::progress::{
    self, Progress, ProgressBarCountUpEvent, ProgressBarFullEvent, ProgressBarResetEvent,
    RadialProgressGlow,
};
use super::ui::floating_text;
use super::{GameState, events_active};
use crate::game::world::QueryWorld;
use crate::prelude::*;
use crate::settings::GraphicsSettings;
use crate::utils::RelEntity;
use bevy::color::palettes::css::{ORANGE, RED};
use bevy_tweening::lens::TransformPositionLens;
use bevy_tweening::{Delay, Tween, TweenAnim};
use moonshine_save::prelude::Save;
use std::time::Duration;
pub use types::TowerType;
use types::{gun, microwave, tesla};

mod animations;
mod damage;
pub mod foundation;
mod fx;
mod speed;
mod target;
mod types;

pub fn plugin(app: &mut App) {
    app.add_message::<SpawnTowerEvent>()
        .add_message::<TowerUpgradedEvent>()
        .init_resource::<fx::MuzzleEffectAssets>()
        .init_resource::<fx::tesla::TeslaEffectAssets>()
        .init_resource::<fx::microwave::MicrowaveEffectAssets>()
        .register_type::<Tower>()
        .register_type::<TowerLevel>()
        .register_type::<TowerReady>()
        .register_type::<SightRadius>()
        .register_type::<DamageOverTime>()
        .register_type::<SlowDownFactor>()
        .register_type::<ConeFov>()
        .register_type::<TargetAllInReach>()
        .register_type::<gun::GunTower>()
        .register_type::<tesla::TeslaTower>()
        .register_type::<microwave::MicrowaveTower>()
        .register_type::<foundation::TowerFoundation>()
        .add_systems(
            Update,
            (
                (
                    reattach_towers_system,
                    foundation::reattach_foundations_system,
                    foundation::cleanup_build_marks_system,
                    fx::microwave::attach,
                    fx::tesla::attach,
                ),
                target::select_targets_system.after(target::update_reach_system),
                target::cone_selection_system,
                (
                    animations::rotate_always_system,
                    animations::rotate_to_target_system,
                    damage::damage_over_time_system,
                    speed::slow_down_system,
                    microwave::rotate_dish_to_target_system,
                    gun::shoot_animation_system,
                    tesla::shot_animation_system,
                    shot_light_system,
                    fx::microwave::update,
                    fx::tesla::update,
                ),
            )
                .chain()
                .run_if(in_state(GameState::Ingame)),
        )
        .add_systems(
            Update,
            (
                on_ball_hit_system,
                on_spawn_tower_system,
                on_upgrade_system,
                foundation::on_spawn_system,
                foundation::on_despawn_system,
                target::update_reach_system,
            )
                .before(super::ball::clamp_ball_speed_system)
                .run_if(events_active),
        );
}

#[derive(Component, Debug, Reflect)]
#[reflect(Component)]
#[require(Save, TowerLevel(1), Progress, Targets, EnemiesWithinReach)]
pub struct Tower {
    pos: Vec3,
}

impl Tower {
    pub fn new(pos: Vec3) -> Self {
        Self { pos }
    }
}

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct TowerReady;

const TOWER_CONTACT_COLOR: Color = Color::srgb_u8(115, 27, 7);

fn tower_bundle(world: Entity, pos: Vec3) -> impl Bundle {
    let start = pos - Vec3::Z * 0.1;
    let rise = Tween::new(
        EaseFunction::ExponentialInOut,
        Duration::from_secs(4),
        TransformPositionLens { start, end: pos },
    );
    (
        ChildOf(world),
        spatial_from_pos(start),
        Tower::new(pos),
        TweenAnim::new(Delay::new(Duration::from_secs(1)).then(rise)),
        AfterTween::ActivateTower,
    )
}

fn tower_physics_bundle() -> impl Bundle {
    (
        RigidBody::Kinematic,
        Restitution::from(0.65),
        DebugRender::collider(RED.into()),
        Collider::circle(0.06),
        CollisionLayers::new(GameLayer::Tower, GameLayer::Ball),
        BallCollisionPoints(20),
        LightOnCollision,
    )
}

#[derive(Component)]
#[require(
    Sensor,
    RigidBody::Kinematic,
    DebugRender::collider(ORANGE.into()),
    CollisionEventsEnabled,
    CollisionLayers::new(GameLayer::Tower, GameLayer::Enemy),
)]
struct TowerSightSensor;

fn tower_base(a: &PinballDefenseGltfAssets) -> impl Bundle + use<> {
    (
        Name::new("Tower Base Meshes"),
        spatial_from_pos(Vec3::Z * 0.002),
        children![
            part("Tower Base", &a.tower_base, &a.tower_base_material),
            part(
                "Tower Base Brass",
                &a.tower_base_brass,
                &a.tower_base_brass_material
            ),
            part(
                "Tower Base Dark Iron",
                &a.tower_base_dark_iron,
                &a.tower_base_dark_iron_material
            ),
            part(
                "Tower Base Ivory",
                &a.tower_base_ivory,
                &a.tower_base_ivory_material
            ),
        ],
    )
}

fn reattach_towers_system(
    mut cmds: Commands,
    mut mats: ResMut<Assets<StandardMaterial>>,
    assets: Res<PinballDefenseGltfAssets>,
    g_sett: Res<GraphicsSettings>,
    q_world: QueryWorld,
    muzzle: Res<fx::MuzzleEffectAssets>,
    q_towers: Query<
        (
            Entity,
            &Tower,
            &SightRadius,
            &Progress,
            &TowerLevel,
            Has<TweenAnim>,
            &TowerType,
        ),
        Without<Collider>,
    >,
) {
    let Ok(world) = q_world.single() else { return };
    for (tower_id, tower, sight, progress, level, spawning, kind) in q_towers.iter() {
        let sight_radius = sight.0;
        let mut tower_cmds = cmds.entity(tower_id);
        tower_cmds.insert(tower_physics_bundle());
        if !spawning {
            tower_cmds.insert((ChildOf(world), Transform::from_translation(tower.pos)));
        }
        tower_cmds.with_children(|p| {
            p.spawn(tower_base(&assets));
            p.spawn(contact_light_bundle(&g_sett, TOWER_CONTACT_COLOR));
            p.spawn((TowerSightSensor, Collider::circle(sight_radius)));
            p.spawn(sight_radius_light(sight_radius));
            p.spawn((
                Name::new("Tower Radial Progress"),
                spatial_from_pos(Vec3::NEG_Z * 0.02),
            ))
            .with_children(|radial| {
                progress::spawn_radial(
                    radial,
                    &assets,
                    None,
                    &mut mats,
                    tower_id,
                    progress::UPGRADE_PROGRESS_COLOR,
                    progress.0,
                    Some(level_color(level.0)),
                )
            });
            let shadows = g_sett.is_shadows;
            match kind {
                TowerType::Gun => gun::build_view(p, &assets, shadows, &muzzle),
                TowerType::Tesla => tesla::build_view(p, &assets, shadows, &mut mats),
                TowerType::Microwave => microwave::build_view(p, &assets, shadows),
            }
        });
    }
}

#[derive(Message)]
pub struct SpawnTowerEvent(pub TowerType, pub Vec3);

fn on_spawn_tower_system(
    mut cmds: Commands,
    mut evr: MessageReader<SpawnTowerEvent>,
    mut points_ev: MessageWriter<PointsEvent>,
    mut sound_ev: MessageWriter<SoundEvent>,
    ui_assets: Res<PinballDefenseAssets>,
    q_pbw: QueryWorld,
) {
    let Ok(world) = q_pbw.single() else { return };
    for &SpawnTowerEvent(kind, pos) in evr.read() {
        let mut tower = cmds.spawn(tower_bundle(world, pos));
        match kind {
            TowerType::Gun => tower.insert(gun::GunTower),
            TowerType::Tesla => tower.insert(tesla::TeslaTower),
            TowerType::Microwave => tower.insert(microwave::MicrowaveTower),
        };
        floating_text::spawn_tower_build(&mut cmds, pos, kind, &ui_assets);
        points_ev.write(PointsEvent::new(PointsKind::TowerBuild, pos));
        sound_ev.write(SoundEvent::TowerBuild);
    }
}

fn on_ball_hit_system(
    mut progress: MessageWriter<ProgressBarCountUpEvent>,
    mut hits: MessageReader<CollisionWithBallEvent>,
    mut sounds: MessageWriter<SoundEvent>,
    towers: Query<(&TowerLevel, &Transform)>,
    foundations: Query<&foundation::TowerFoundation>,
    mut balls: Query<(&Transform, &mut LinearVelocity), With<PinBall>>,
    effects: Res<crate::game::extra::ActiveEffects>,
    ig_time: Res<crate::game::IngameTime>,
) {
    for &CollisionWithBallEvent(ball_id, id) in hits.read() {
        let (amount, sound) = if let Ok((level, tower)) = towers.get(id) {
            if let Ok((ball, mut velocity)) = balls.get_mut(ball_id) {
                let outward = (ball.translation - tower.translation)
                    .xy()
                    .try_normalize()
                    .unwrap_or(Vec2::X);
                velocity.0 += outward * CONFIG.tower_kick_velocity;
            }
            if level.0 >= MAX_TOWER_LEVEL {
                continue;
            }
            (CONFIG.tower_hit_progress, SoundEvent::TowerHit)
        } else if let Ok(foundation) = foundations.get(id) {
            (foundation.hit_progress, SoundEvent::BallHitsFoundation)
        } else {
            continue;
        };
        progress.write(ProgressBarCountUpEvent(
            id,
            effects.progress_amount(**ig_time, amount),
        ));
        sounds.write(sound);
    }
}

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
struct TowerLevel(u8);

#[derive(Message)]
pub struct TowerUpgradedEvent(pub Entity, pub u8);

pub const MAX_TOWER_LEVEL: u8 = 10;

pub(crate) fn level_numeral(level: u8) -> &'static str {
    ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"]
        .get(usize::from(level.saturating_sub(1)))
        .copied()
        .unwrap_or("X")
}

pub fn level_color(level: u8) -> Color {
    match level.clamp(1, MAX_TOWER_LEVEL) {
        1 => Color::srgb_u8(0, 235, 255),
        2 => Color::srgb_u8(235, 205, 25),
        3 => Color::srgb_u8(255, 75, 220),
        4 => Color::srgb_u8(45, 160, 60),
        5 => Color::srgb_u8(30, 125, 245),
        6 => Color::srgb_u8(195, 80, 5),
        7 => Color::srgb_u8(155, 50, 225),
        8 => Color::srgb_u8(195, 25, 40),
        9 => Color::srgb_u8(0, 105, 100),
        _ => Color::srgb_u8(45, 40, 160),
    }
}

fn upgraded_radius(radius: f32, current_level: u8) -> f32 {
    radius * (1. + f32::from(current_level) / 9.)
        / (1. + f32::from(current_level.saturating_sub(1)) / 9.)
}

fn on_upgrade_system(
    mut evr: MessageReader<ProgressBarFullEvent>,
    mut points_ev: MessageWriter<PointsEvent>,
    mut reset_ev: MessageWriter<ProgressBarResetEvent>,
    mut upgraded_ev: MessageWriter<TowerUpgradedEvent>,
    mut q_tower: Query<
        (
            &mut TowerLevel,
            &mut SightRadius,
            Option<&mut DamageOverTime>,
            Option<&mut SlowDownFactor>,
            Option<&mut ConeFov>,
            &Transform,
            &Children,
        ),
        With<Tower>,
    >,
    mut sensors: Query<&mut Collider, With<TowerSightSensor>>,
    mut lights: Query<&mut SpotLight, With<SightRadiusLight>>,
    mut q_glow: Query<
        (&RelEntity, &mut MeshMaterial3d<StandardMaterial>),
        With<RadialProgressGlow>,
    >,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut sound_ev: MessageWriter<SoundEvent>,
) {
    for ProgressBarFullEvent(tower_id) in evr.read() {
        let Ok((mut level, mut sight, damage, slowdown, cone, tower_tf, children)) =
            q_tower.get_mut(*tower_id)
        else {
            continue;
        };
        if level.0 >= MAX_TOWER_LEVEL {
            continue;
        }
        sight.0 = upgraded_radius(sight.0, level.0);
        level.0 += 1;
        if let Some(mut damage) = damage {
            damage.0 *= CONFIG.damage_upgrade_factor;
        }
        if let Some(mut slowdown) = slowdown {
            slowdown.0 = CONFIG.microwave_slowdown_base
                - f32::from(level.0 - 1) * CONFIG.microwave_slowdown_per_level;
        }
        if let Some(mut cone) = cone {
            cone.0 = (CONFIG.cone_fov_base_deg
                + f32::from(level.0 - 1) * CONFIG.cone_fov_per_level_deg)
                .to_radians();
        }
        for &child in children {
            if let Ok(mut sensor) = sensors.get_mut(child) {
                *sensor = Collider::circle(sight.0);
            }
            if let Ok(mut light) = lights.get_mut(child) {
                light.inner_angle = sight.0;
                light.outer_angle = sight.0;
            }
        }
        let color = level_color(level.0);
        for (rel, mut material) in &mut q_glow {
            if rel.0 == *tower_id {
                material.0 = mats.add(progress::level_glow_material(color));
            }
        }
        points_ev.write(PointsEvent::new(
            PointsKind::TowerUpgrade,
            tower_tf.translation,
        ));
        reset_ev.write(ProgressBarResetEvent(*tower_id));
        upgraded_ev.write(TowerUpgradedEvent(*tower_id, level.0));
        sound_ev.write(SoundEvent::TowerUpgradeRange);
        log!("🐱 Upgrade tower {tower_id:?} to level {}", level.0);
    }
}

#[derive(Component)]
struct ShotLight(Entity);

fn shot_light_system(
    time: Res<Time>,
    towers: Query<(&Targets, &SightRadius, Option<&ConeFov>), With<TowerReady>>,
    mut shots: Query<(
        &ShotLight,
        &mut Visibility,
        Option<&mut SpotLight>,
        Option<&mut PointLight>,
    )>,
) {
    for (tower, mut visibility, spot, point) in &mut shots {
        let Ok((targets, range, cone)) = towers.get(tower.0) else {
            continue;
        };
        if targets.0.is_empty() {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let pulse = |frequency: f32| ((time.elapsed_secs() * frequency).sin() + 1.) * 32.;
        if let Some(mut light) = spot {
            light.range = range.0;
            light.intensity = pulse(if cone.is_some() { 16. } else { 64. });
            if let Some(fov) = cone {
                light.outer_angle = fov.0 / 2.;
                light.inner_angle = fov.0 / 4.;
            }
        } else if let Some(mut light) = point {
            light.range = range.0;
            light.intensity = pulse(32.);
        }
    }
}

#[cfg(test)]
mod upgrade_tests {
    use super::*;

    #[test]
    fn nine_upgrades_double_each_tower_range() {
        for base in [0.15, 0.3] {
            let final_radius = (1..MAX_TOWER_LEVEL).fold(base, upgraded_radius);
            assert!((final_radius - 2. * base).abs() < 0.0001);
        }
    }

    #[test]
    fn level_colors_get_darker_and_have_distinct_neighboring_hues() {
        let colors: Vec<_> = (1..=MAX_TOWER_LEVEL).map(level_color).collect();
        for w in colors.windows(2) {
            let luminance = |color: Color| {
                let linear = color.to_linear();
                0.2126 * linear.red + 0.7152 * linear.green + 0.0722 * linear.blue
            };
            assert!(
                luminance(w[0]) > luminance(w[1]),
                "level color did not get darker: {:?} -> {:?}",
                w[0],
                w[1]
            );
            let prev: bevy::color::Hsva = w[0].into();
            let next: bevy::color::Hsva = w[1].into();
            let hue_gap = (prev.hue - next.hue).abs();
            assert!(
                hue_gap.min(360. - hue_gap) >= 60.,
                "neighboring level hues are too similar: {prev:?} -> {next:?}"
            );
        }
    }
}

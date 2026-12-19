use self::{
    step::Step,
    walk::{WALK_SPEED, walk_system},
};
use super::{
    GameState, IngameTime,
    audio::SoundEvent,
    ball::{CollisionWithBallEvent, PinBall},
    events::collision::GameLayer,
    events_active,
    extra::ActiveEffects,
    health::{ChangeHealthEvent, Health},
    level::{BallCollisionPoints, LevelHub, PointsEvent, PointsKind},
    world::QueryWorld,
};
use crate::generated::world_1::road_points::ROAD_POINTS;
use crate::prelude::*;
use bevy::shape::{Cone, Cylinder, Sphere};
use moonshine_save::prelude::Save;

mod animation;
mod fx;
mod step;
mod walk;

pub fn plugin(app: &mut App) {
    app.add_plugins(animation::plugin)
        .add_message::<SpawnEnemyEvent>()
        .register_type::<Enemy>()
        .register_type::<step::Step>()
        .init_resource::<fx::EnemyFxAssets>()
        .add_systems(
            Update,
            (
                on_health_empty_system,
                reattach_enemies_system,
                walk_system,
                walk::recover_speed_system,
                fx::despawn_explosion_system,
            )
                .run_if(in_state(GameState::Ingame)),
        )
        .add_systems(
            Update,
            (on_pinball_hit_system, on_spawn_system).run_if(events_active),
        );
}

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Save)]
pub struct Enemy {
    step: Step,
    kind: EnemyKind,
    speed: f32,
    current_speed: f32,
    wave: usize,
}

#[derive(Component, Reflect, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[reflect(Default)]
pub enum EnemyKind {
    #[default]
    Normal,
    Tank,
    Speeder,
}

impl EnemyKind {
    fn speed_factor(self) -> f32 {
        match self {
            Self::Normal => 1.,
            Self::Tank => 0.5,
            Self::Speeder => 3.,
        }
    }

    fn health_factor(self) -> f32 {
        match self {
            Self::Normal => 1.,
            Self::Tank => 3.,
            Self::Speeder => 0.5,
        }
    }
}

impl Enemy {
    pub fn new(wave: usize, kind: EnemyKind) -> Self {
        let speed = WALK_SPEED * kind.speed_factor();
        Self {
            step: Step::new(1),
            kind,
            speed,
            current_speed: speed,
            wave,
        }
    }

    pub fn slow_down(&mut self, factor: f32) {
        self.current_speed = self.speed * factor;
    }
}

#[derive(Message)]
pub struct SpawnEnemyEvent {
    pub wave: usize,
    pub kind: EnemyKind,
}

fn on_spawn_system(
    mut cmds: Commands,
    mut evr: MessageReader<SpawnEnemyEvent>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    q_world: QueryWorld,
) {
    for ev in evr.read() {
        let Ok(world) = q_world.single() else {
            warn!("[enemy spawn] no world");
            return;
        };
        cmds.spawn((
            ChildOf(world),
            enemy_view_bundle(&mut meshes, &mut mats, ev.wave, ev.kind),
            Enemy::new(ev.wave, ev.kind),
            Health::new(enemy_base_health(ev.wave) * ev.kind.health_factor()),
            Transform::from_translation(ROAD_POINTS[0]),
        ));
    }
}

fn enemy_color(wave: usize) -> Color {
    let t = (wave as f32 / 100.).min(1.);
    let hue = 30. + (220. - 30.) * t;
    let lightness = 0.6 - 0.55 * t;
    Color::hsl(hue, 0.9, lightness)
}

fn enemy_base_health(wave: usize) -> f32 {
    let w = wave as f32;
    let difficulty = w + 0.15 * (w - 18.).max(0.).powf(1.8);
    100. * (1. + difficulty * 0.5)
}

fn enemy_view_bundle(
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    wave: usize,
    kind: EnemyKind,
) -> impl Bundle {
    let color = enemy_color(wave);
    let radius = match kind {
        EnemyKind::Normal => 0.03,
        EnemyKind::Tank => 0.036,
        EnemyKind::Speeder => 0.021,
    };
    (
        Name::new("Enemy"),
        Mesh3d(meshes.add(match kind {
            EnemyKind::Normal => Mesh::from(Sphere { radius }),
            EnemyKind::Tank => Mesh::from(Cylinder {
                radius,
                half_height: 0.018,
            }),
            EnemyKind::Speeder => Mesh::from(Cone {
                radius,
                height: 0.05,
            }),
        })),
        MeshMaterial3d(mats.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 1.,
            metallic: 0.,
            reflectance: 0.,
            ..default()
        })),
        Sensor,
        RigidBody::Kinematic,
        Collider::circle(radius),
        CollisionEventsEnabled,
        DebugRender::default().with_collider_color(color),
        CollisionLayers::new(GameLayer::Enemy, [GameLayer::Ball, GameLayer::Tower]),
        BallCollisionPoints(15),
        animation::OriginalColor(color),
        Restitution {
            coefficient: 2.,
            combine_rule: CoefficientCombine::Multiply,
        },
    )
}

fn reattach_enemies_system(
    mut cmds: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    q_world: QueryWorld,
    q_enemies: Query<(Entity, &Enemy), Without<Collider>>,
) {
    let Ok(world) = q_world.single() else { return };
    for (enemy_id, enemy) in q_enemies.iter() {
        cmds.entity(enemy_id).insert((
            ChildOf(world),
            enemy_view_bundle(&mut meshes, &mut mats, enemy.wave, enemy.kind),
        ));
    }
}

fn on_pinball_hit_system(
    mut evr: MessageReader<CollisionWithBallEvent>,
    mut sound_ev: MessageWriter<SoundEvent>,
    mut health_ev: MessageWriter<ChangeHealthEvent>,
    mut q_ball: Query<&mut LinearVelocity, With<PinBall>>,
    q_enemy: Query<(&Enemy, &Health)>,
    effects: Res<ActiveEffects>,
    ig_time: Res<IngameTime>,
    level: Res<LevelHub>,
) {
    for CollisionWithBallEvent(ball_id, id) in evr.read() {
        let Ok((enemy, health)) = q_enemy.get(*id) else {
            continue;
        };
        log!("😵 Pinball hits enemy {:?}", *id);
        health_ev.write(ChangeHealthEvent::new(
            *id,
            super::extra::effects::ball_damage(&effects, **ig_time, health.max(), level.level()),
        ));
        if enemy.kind == EnemyKind::Tank
            && let Ok(mut vel) = q_ball.get_mut(*ball_id)
        {
            **vel *= 0.9;
        }
        sound_ev.write(SoundEvent::BallHitsEnemy);
    }
}

const FREEZE_TINT: Color = Color::srgb(0.6, 0.8, 1.);

pub(super) fn on_health_empty_system(
    mut cmds: Commands,
    mut points_ev: MessageWriter<PointsEvent>,
    fx_assets: Res<fx::EnemyFxAssets>,
    enemies: Query<(Entity, &Transform, &Enemy, &Health), Changed<Health>>,
) {
    for (id, tf, enemy, health) in &enemies {
        if health.is_empty() {
            fx::spawn_explosion(&mut cmds, &fx_assets, tf.translation, enemy.kind);
            cmds.entity(id).try_despawn();
            points_ev.write(PointsEvent::new(PointsKind::EnemyDied, tf.translation));
        }
    }
}

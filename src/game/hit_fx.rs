use super::ball::{BALL_RADIUS, CollisionWithBallEvent, PinBall};
use super::enemy::Enemy;
use super::tower::{Tower, foundation::TowerFoundation};
use super::{GameState, ball, enemy};
use crate::AppState;
use crate::prelude::*;
use bevy_hanabi::{
    AccelModifier, AlphaMode, Attribute, ColorOverLifetimeModifier, EffectAsset, EffectProperties,
    EffectSimulation, EffectSpawner, ExprWriter, Gradient, LinearDragModifier, OrientMode,
    OrientModifier, ParticleEffect, ScreenSpaceSizeModifier, SetAttributeModifier,
    SetPositionSphereModifier, ShapeDimension, SimulationCondition, SimulationSpace,
    SizeOverLifetimeModifier, SpawnerSettings,
};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<HitFxAssets>().add_systems(
        Update,
        (
            spawn_hit_fx_system
                .after(ball::on_collision_with_ball_system)
                .after(ball::enemy_ball_overlap_system)
                .before(enemy::on_health_empty_system),
            despawn_hit_fx_system,
        )
            .run_if(in_state(GameState::Ingame)),
    );
}

#[derive(Resource)]
struct HitFxAssets {
    tower: Handle<EffectAsset>,
    enemy: Handle<EffectAsset>,
}

const PARTICLE_LIFETIME: f32 = 0.45;

impl FromWorld for HitFxAssets {
    fn from_world(world: &mut World) -> Self {
        let mut effects = world.resource_mut::<Assets<EffectAsset>>();
        Self {
            tower: effects.add(hit_asset(true)),
            enemy: effects.add(hit_asset(false)),
        }
    }
}

fn hit_asset(tower: bool) -> EffectAsset {
    let writer = ExprWriter::new();
    let uniform = |min: f32, max: f32| writer.lit(min).uniform(writer.lit(max));
    let hit_angle = writer.add_property("hit_angle", 0_f32.into());
    let half_pi = std::f32::consts::FRAC_PI_2;
    let angle = writer.prop(hit_angle) + uniform(-half_pi, half_pi);
    let (z, speed, lifetime) = if tower {
        (
            uniform(0.15, 0.65),
            uniform(0.35, 0.85),
            uniform(0.18, PARTICLE_LIFETIME),
        )
    } else {
        (
            writer.lit(0.),
            writer.lit(0.32 / 3.),
            writer.lit(PARTICLE_LIFETIME),
        )
    };
    let velocity = angle.clone().cos().vec3(angle.sin(), z) * speed;
    let velocity = velocity.expr();
    let lifetime = lifetime.expr();
    let mut module = writer.finish();
    let center = module.lit(Vec3::ZERO);
    let radius = module.lit(0.002);
    let age = module.lit(0.);
    let drag = module.lit(if tower { 1.5 } else { 3. });
    let accel = AccelModifier::constant(&mut module, Vec3::Z * if tower { -1.8 } else { 0.08 });

    let mut color = Gradient::new();
    if tower {
        color.add_key(0., Vec4::new(4., 3.6, 2.6, 1.));
        color.add_key(0.15, Vec4::new(3., 1.8, 0.5, 1.));
        color.add_key(0.65, Vec4::new(1.5, 0.35, 0.04, 0.9));
    } else {
        let tint = Vec4::new(1.2, 0.14, 0.05, 1.);
        color.add_key(0., tint * Vec4::new(2., 2., 2., 1.));
        color.add_key(0.15, tint);
        color.add_key(0.65, tint * 0.8);
    }

    color.add_key(1., Vec4::ZERO);
    let mut size = Gradient::new();
    let initial_size = if tower {
        Vec3::new(10., 1.5, 1.)
    } else {
        Vec3::new(16. / 3., 16. / 3., 1.)
    };
    size.add_key(0., initial_size);
    size.add_key(0.3, initial_size);
    size.add_key(1., initial_size * Vec3::new(0.3, 0.3, 1.));

    EffectAsset::new(
        32,
        SpawnerSettings::once(if tower { 22.0 } else { 12.0 }.into()),
        module,
    )
    .with_name(if tower { "tower_hit" } else { "enemy_hit" })
    .with_simulation_space(SimulationSpace::Global)
    .with_simulation_condition(SimulationCondition::Always)
    .with_alpha_mode(AlphaMode::Blend)
    .init(SetPositionSphereModifier {
        center,
        radius,
        dimension: ShapeDimension::Volume,
    })
    .init(SetAttributeModifier::new(Attribute::VELOCITY, velocity))
    .init(SetAttributeModifier::new(Attribute::AGE, age))
    .init(SetAttributeModifier::new(Attribute::LIFETIME, lifetime))
    .update(LinearDragModifier::new(drag))
    .update(accel)
    .render(OrientModifier::new(if tower {
        OrientMode::AlongVelocity
    } else {
        OrientMode::ParallelCameraDepthPlane
    }))
    .render(ColorOverLifetimeModifier::new(color))
    .render(SizeOverLifetimeModifier {
        gradient: size,
        screen_space_size: false,
    })
    .render(ScreenSpaceSizeModifier)
}

#[derive(Component)]
struct HitFx(Timer);

impl Default for HitFx {
    fn default() -> Self {
        Self(Timer::from_seconds(
            PARTICLE_LIFETIME + 0.05,
            TimerMode::Once,
        ))
    }
}

fn spawn_hit_fx_system(
    mut cmds: Commands,
    mut hits: MessageReader<CollisionWithBallEvent>,
    assets: Res<HitFxAssets>,
    balls: Query<&Transform, With<PinBall>>,
    targets: Query<(&Transform, Has<Enemy>), Or<(With<Enemy>, With<Tower>, With<TowerFoundation>)>>,
) {
    for CollisionWithBallEvent(ball_id, target_id) in hits.read() {
        let (Ok(ball), Ok((target, is_enemy))) = (balls.get(*ball_id), targets.get(*target_id))
        else {
            continue;
        };
        let outward = (ball.translation - target.translation)
            .xy()
            .try_normalize()
            .unwrap_or(Vec2::X);
        let contact = ball.translation - outward.extend(0.) * BALL_RADIUS
            + Vec3::Z * (BALL_RADIUS + if is_enemy { 0.025 } else { 0. });
        let (name, effect) = if is_enemy {
            ("Enemy Hit", assets.enemy.clone())
        } else {
            ("Tower Hit", assets.tower.clone())
        };
        cmds.spawn((
            Name::new(name),
            ParticleEffect::new(effect),
            Transform::from_translation(contact),
            EffectProperties::default()
                .with_properties([("hit_angle".to_owned(), outward.y.atan2(outward.x).into())]),
            HitFx::default(),
            DespawnOnExit(AppState::Game),
            DespawnOnExit(GameState::GameOver),
        ));
    }
}

fn despawn_hit_fx_system(
    mut cmds: Commands,
    time: Res<Time<EffectSimulation>>,
    mut effects: Query<(Entity, &EffectSpawner, &mut HitFx)>,
) {
    for (entity, spawner, mut effect) in &mut effects {
        if spawner.has_completed() && effect.0.tick(time.delta()).is_finished() {
            cmds.entity(entity).try_despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::enemy::EnemyKind;
    use super::*;
    use bevy_hanabi::{EffectShaderSources, ScalarValue, Value};
    use moonshine_save::prelude::Save;

    #[test]
    fn hit_assets_generate_shaders() {
        for tower in [false, true] {
            assert!(EffectShaderSources::generate(&hit_asset(tower), None, 0).is_ok());
        }
    }

    #[test]
    fn hit_fan_faces_the_ball_side_of_the_target() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<EffectAsset>>()
            .init_resource::<HitFxAssets>()
            .add_message::<CollisionWithBallEvent>()
            .add_systems(Update, spawn_hit_fx_system);
        let target_position = Vec3::new(0.7, 0.9, 0.);
        let target = app
            .world_mut()
            .spawn((
                Tower::new(target_position),
                Transform::from_translation(target_position),
            ))
            .id();
        for (side, expected_angle) in [
            (Vec2::X, 0.),
            (Vec2::NEG_X, std::f32::consts::PI),
            (Vec2::Y, std::f32::consts::FRAC_PI_2),
            (Vec2::NEG_Y, -std::f32::consts::FRAC_PI_2),
            (Vec2::ONE.normalize(), std::f32::consts::FRAC_PI_4),
            (Vec2::ZERO, 0.),
        ] {
            let ball = app
                .world_mut()
                .spawn((
                    PinBall,
                    Transform::from_translation(target_position + (side * 0.08).extend(-0.02)),
                ))
                .id();
            app.world_mut()
                .write_message(CollisionWithBallEvent(ball, target));
            app.update();
            let world = app.world_mut();
            let mut effects =
                world.query_filtered::<(Entity, &EffectProperties, &Transform), With<HitFx>>();
            let (entity, properties, transform) = effects.single(world).unwrap();
            assert!(matches!(
                properties.get_stored("hit_angle"),
                Some(Value::Scalar(ScalarValue::Float(angle)))
                    if (angle - expected_angle).abs() < 0.00001
            ));
            let normal = side.try_normalize().unwrap_or(Vec2::X);
            let expected_contact =
                target_position + (side * 0.08).extend(0.) - normal.extend(0.) * BALL_RADIUS;
            assert!(transform.translation.distance(expected_contact) < 0.00001);
            world.despawn(entity);
            world.despawn(ball);
        }
    }

    fn advance(app: &mut App, seconds: f32) {
        app.world_mut()
            .resource_mut::<Time<EffectSimulation>>()
            .advance_by(std::time::Duration::from_secs_f32(seconds));
        app.update();
    }

    #[test]
    fn cleanup_waits_for_emission_and_particle_lifetime() {
        let mut app = App::new();
        app.init_resource::<Time<EffectSimulation>>()
            .add_systems(Update, despawn_hit_fx_system);
        let settings = SpawnerSettings::once(8.0.into());
        let entity = app
            .world_mut()
            .spawn((EffectSpawner::new(&settings), HitFx::default()))
            .id();
        advance(&mut app, 2.);
        assert_eq!(
            app.world().get::<HitFx>(entity).map(|fx| fx.0.elapsed()),
            Some(std::time::Duration::ZERO)
        );

        let mut rng = rand::SeedableRng::seed_from_u64(1);
        let emitted = app
            .world_mut()
            .get_mut::<EffectSpawner>(entity)
            .map(|mut spawner| (spawner.tick(0.016, &mut rng), spawner.has_completed()));
        assert_eq!(emitted, Some((8, true)));
        for (seconds, alive) in [(0., true), (0.3, true), (0.3, false)] {
            advance(&mut app, seconds);
            assert_eq!(app.world().get::<HitFx>(entity).is_some(), alive);
        }
    }

    #[test]
    fn hits_select_effects_ignore_walls_and_survive_target_despawn() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::Game)
            .insert_state(GameState::Ingame)
            .init_resource::<Assets<EffectAsset>>()
            .init_resource::<Time<EffectSimulation>>()
            .add_message::<CollisionWithBallEvent>()
            .add_plugins(plugin);
        app.update();

        let world = app.world_mut();
        let ball = world
            .spawn((PinBall, Transform::from_xyz(0.08, 0., -0.02)))
            .id();
        let tower = world
            .spawn((Tower::new(Vec3::ZERO), Transform::default()))
            .id();
        let enemy = world
            .spawn((Enemy::new(1, EnemyKind::Normal), Transform::default()))
            .id();
        let wall = world.spawn(Transform::default()).id();
        let missing = world.spawn_empty().id();
        world.despawn(missing);
        for target in [tower, enemy, wall, missing] {
            world.write_message(CollisionWithBallEvent(ball, target));
        }
        app.update();

        let world = app.world_mut();
        let mut effects =
            world.query_filtered::<(&Name, &Transform, Has<Save>, &ParticleEffect), With<HitFx>>();
        let assets = world.resource::<HitFxAssets>();
        assert_ne!(assets.tower, assets.enemy);
        assert_eq!(effects.iter(world).count(), 2);
        for (name, height, handle) in [
            ("Tower Hit", 0., &assets.tower),
            ("Enemy Hit", 0.025, &assets.enemy),
        ] {
            let (_, tf, saved, effect) = effects
                .iter(world)
                .find(|(n, ..)| n.as_str() == name)
                .unwrap();
            assert_eq!(&effect.handle, handle);
            assert!(tf.translation.distance(Vec3::new(0.06, 0., height)) < 0.0001);
            assert!(!saved);
        }
        world.despawn(enemy);
        world.despawn(tower);
        app.update();
        assert_eq!(effects.iter(app.world()).count(), 2);
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::MainMenu);
        app.update();
        assert_eq!(effects.iter(app.world()).count(), 0);
    }
}

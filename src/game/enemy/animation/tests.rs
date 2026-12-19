#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use super::*;
use std::time::Duration;

fn model(kinds: &[Clip]) -> EnemyModel {
    let mut graph = AnimationGraph::new();
    let clips = kinds
        .iter()
        .map(|&kind| ModelClip {
            kind,
            node: graph.add_clip(Handle::default(), 1.0, graph.root),
            duration: 2.0,
        })
        .collect();
    EnemyModel {
        scene: Handle::default(),
        graph: Handle::default(),
        clips,
        config: ModelConfig {
            scale: 2.0,
            walk_speed: 0.1,
            ..EnemyKind::Normal.model()
        },
    }
}

fn models(model: EnemyModel) -> EnemyModels {
    EnemyModels(HashMap::from([(EnemyKind::Normal, model)]))
}

fn spawn_visual(world: &mut World, x: f32, players: Vec<Entity>) -> Entity {
    let actor = world
        .spawn((
            Enemy::new(1, EnemyKind::Normal),
            Transform::from_xyz(x, 0., 0.),
        ))
        .id();
    world
        .spawn((
            ChildOf(actor),
            EnemyVisual {
                players,
                ..default()
            },
            Transform::default(),
        ))
        .id()
}

#[test]
fn loaded_enemy_attaches_one_visual_and_preserves_position() {
    let mut app = App::new();
    app.insert_resource(models(model(&[Clip::Walk])))
        .init_resource::<Assets<bevy_hanabi::EffectAsset>>()
        .init_resource::<EnemyFxAssets>()
        .add_systems(Update, attach_models);
    let position = Vec3::new(0.3, 0.4, 0.002);
    let enemy = app
        .world_mut()
        .spawn((
            Enemy::new(1, EnemyKind::Normal),
            Transform::from_translation(position),
        ))
        .id();
    app.update();
    app.update();
    let world = app.world_mut();
    assert!(world.get::<ModelAttached>(enemy).is_some());
    assert_eq!(world.get::<Transform>(enemy).unwrap().translation, position);
    let children = world.get::<Children>(enemy).unwrap();
    assert_eq!(children.len(), 1);
    let child = children[0];
    let attached = world.get::<EnemyVisual>(child).unwrap();
    assert_eq!(world.get::<ChildOf>(child).unwrap().parent(), enemy);
    assert_eq!(attached.previous_position, position);
    assert!(world.get::<WorldAssetRoot>(child).is_some());
}

#[test]
fn independent_motion_scales_phase_and_pauses_without_advancing() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .insert_resource(models(model(&[Clip::Walk])))
        .add_systems(Update, update_motion);
    let slow = spawn_visual(app.world_mut(), 0.1, Vec::new());
    let fast = spawn_visual(app.world_mut(), 0.2, Vec::new());
    for dt in [Duration::from_secs_f32(0.5), Duration::ZERO] {
        app.world_mut().resource_mut::<Time>().advance_by(dt);
        app.update();
        let phase = |id| app.world().get::<EnemyVisual>(id).unwrap().phase;
        assert!((phase(slow) - 0.25).abs() < 1e-6);
        assert!((phase(fast) - 0.5).abs() < 1e-6);
    }
}

#[test]
fn shared_model_keeps_player_blends_independent() {
    let mut app = App::new();
    let model = model(&[Clip::Walk, Clip::Idle]);
    let walk = model.clips[0].node;
    let idle = model.clips[1].node;
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_secs(1));
    app.insert_resource(time)
        .insert_resource(models(model))
        .add_systems(Update, update_motion);
    let players = [0.2, 0.].map(|x| {
        let mut player = AnimationPlayer::default();
        player.play(walk).repeat().pause().set_weight(1.0);
        player.play(idle).repeat().pause().set_weight(0.0);
        let id = app.world_mut().spawn(player).id();
        spawn_visual(app.world_mut(), x, vec![id]);
        id
    });
    app.update();
    for (id, active, inactive) in [(players[0], walk, idle), (players[1], idle, walk)] {
        let mut player = app.world_mut().get_mut::<AnimationPlayer>(id).unwrap();
        assert!(player.play(active).weight() > 0.99);
        assert!(player.play(inactive).weight() < 0.01);
    }
}

#[test]
fn frost_restores_each_material_original_color() {
    let mut app = App::new();
    let mut materials = Assets::<StandardMaterial>::default();
    let colors = [Color::srgb(0.2, 0.1, 0.05), Color::srgb(0.8, 0.02, 0.01)];
    let handles = colors.map(|color| materials.add(StandardMaterial::from(color)));
    let mut effects = ActiveEffects::default();
    effects.activate(ExtraFieldKind::SlowDown, 1.);
    app.insert_resource(materials)
        .insert_resource(effects)
        .insert_resource(IngameTime::default())
        .add_systems(Update, tint_models);
    for (handle, color) in handles.iter().zip(colors) {
        app.world_mut()
            .spawn((MeshMaterial3d(handle.clone()), OriginalColor(color)));
    }
    for (time, expected) in [(0., [FREEZE_TINT; 2]), (1., colors)] {
        **app.world_mut().resource_mut::<IngameTime>() = time;
        app.update();
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        for (handle, color) in handles.iter().zip(expected) {
            assert_eq!(materials.get(handle).unwrap().base_color, color);
        }
    }
}

#[test]
fn missing_optional_clips_fall_back_to_walk() {
    let model = model(&[Clip::Walk]);
    for (speed, yaw) in [(0.0, 0.0), (0.0, 2.0), (0.2, 2.0), (0.2, -2.0)] {
        let (_, weights) = model.animation(speed, yaw);
        assert!((weight(&weights, Clip::Walk) - 1.0).abs() < 1e-6);
        assert!((weights.iter().map(|(_, value)| value).sum::<f32>() - 1.0).abs() < 1e-6);
    }
}

#[test]
fn curve_weights_follow_turn_sign_and_relative_speed() {
    let model = model(&[
        Clip::Walk,
        Clip::WalkLeft,
        Clip::WalkRight,
        Clip::Idle,
        Clip::TurnLeft,
        Clip::TurnRight,
    ]);
    for (speed, yaw, kind, expected) in [
        (0.2, 0.25, Clip::WalkLeft, 0.5),
        (0.2, -0.25, Clip::WalkRight, 0.5),
        (0.4, 0.25, Clip::WalkLeft, 0.25),
        (0., 0., Clip::Idle, 1.),
        (0., 0.2, Clip::TurnLeft, 1.),
        (0., -0.2, Clip::TurnRight, 1.),
    ] {
        let (_, weights) = model.animation(speed, yaw);
        assert!((weight(&weights, kind) - expected).abs() < 1e-6);
    }
}

#[test]
fn speed_uses_distance_and_virtual_delta() {
    let (speed, heading, yaw) = motion(Vec3::ZERO, Vec3::X * 0.02, 0.0, 0.1);
    assert!((speed - 0.2).abs() < 1e-6);
    assert!(heading.abs() < 1e-6 && yaw.abs() < 1e-6);
}

#[test]
fn stopped_and_paused_preserve_heading() {
    assert_eq!(motion(Vec3::ZERO, Vec3::ZERO, 1.2, 0.1), (0.0, 1.2, 0.0));
    assert_eq!(motion(Vec3::ZERO, Vec3::X, 1.2, 0.0), (0.0, 1.2, 0.0));
}

#[test]
fn turn_takes_short_route_across_pi() {
    let direction = Vec3::new((-PI + 0.1).cos(), (-PI + 0.1).sin(), 0.0);
    let (_, _, yaw) = motion(Vec3::ZERO, direction, PI - 0.1, 0.1);
    assert!(yaw > 0.0, "short route across pi is a left turn");
    assert!(yaw * 0.1 < 0.2, "turn must not overshoot the target");
}

#[test]
fn turn_eases_over_half_a_second() {
    let target = Vec3::Y;
    let mut heading = 0.0;
    let mut elapsed = 0.0;
    let mut speed_sum = 0.0;
    while (signed_angle(FRAC_PI_2 - heading)).abs() > 0.01 {
        let (speed, next, _) = motion(Vec3::ZERO, target, heading, 1.0 / 60.0);
        assert!(speed > 0.0, "movement must continue while turning");
        speed_sum += speed;
        heading = next;
        elapsed += 1.0 / 60.0;
        assert!(elapsed < 3.0, "turn never settles onto target heading");
    }
    assert!(elapsed > 0.3, "turn snaps instead of easing");
    assert!(speed_sum > 0.0, "position must keep advancing during turn");
}

use super::{
    GameState, KeyboardControls,
    audio::SoundEvent,
    ball::{self, PinBall},
    events::collision::GameLayer,
};
use crate::prelude::*;
use bevy::color::palettes::css::GOLD;
use std::time::Duration;

pub fn plugin(app: &mut App) {
    use BallStarterState::*;
    app.init_state::<BallStarterState>()
        .insert_resource(BallSpawn(Vec3::new(1.02, 0.657, -0.02)))
        .add_message::<SpawnBallEvent>()
        .add_message::<BallStarterFireEndEvent>()
        .add_systems(OnEnter(GameState::Init), reset_starter)
        .add_systems(OnEnter(Charge), (ensure_ball, begin_charge))
        .add_systems(OnEnter(AutoLaunch), begin_charge)
        .add_systems(OnEnter(Fire), begin_fire)
        .add_systems(OnEnter(AutoFire), begin_fire)
        .add_systems(
            Update,
            (spawn_balls, move_starter).run_if(in_state(GameState::Ingame)),
        );
}

#[derive(Resource)]
pub struct BallSpawn(pub Vec3);

#[derive(Message)]
pub struct SpawnBallEvent;

#[derive(Message)]
pub struct BallStarterFireEndEvent;

#[derive(States, PartialEq, Eq, Clone, Copy, Debug, Hash, Default)]
pub enum BallStarterState {
    #[default]
    Idle,
    Charge,
    Fire,
    AutoLaunch,
    AutoFire,
}

impl BallStarterState {
    pub fn automatic(&self) -> bool {
        matches!(self, Self::AutoLaunch | Self::AutoFire)
    }
}

fn reset_starter(mut state: ResMut<NextState<BallStarterState>>) {
    state.set(BallStarterState::Idle);
}

fn ensure_ball(balls: Query<(), With<PinBall>>, mut spawn: MessageWriter<SpawnBallEvent>) {
    if balls.is_empty() {
        spawn.write(SpawnBallEvent);
    }
}

fn spawn_balls(
    mut cmds: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut events: MessageReader<SpawnBallEvent>,
    mut sounds: MessageWriter<SoundEvent>,
    spawn: Res<BallSpawn>,
) {
    for _ in events.read() {
        ball::spawn(&mut cmds, &mut meshes, &mut materials, spawn.0);
        sounds.write(SoundEvent::BallSpawn);
    }
}

const MIN_X: f32 = -0.107;
const MAX_X: f32 = 0.;
const CHARGE_SPEED: f32 = 0.24;
const AUTO_HOLD: Duration = Duration::from_secs(2);

#[derive(Component, Default)]
struct StarterPlate {
    held: Duration,
}

#[derive(Component)]
struct StarterSpring;

pub fn spawn(p: &mut ChildSpawnerCommands, a: &PinballDefenseGltfAssets) {
    p.spawn((
        Name::new("Ball Starter"),
        spatial_from_pos(Vec3::new(1.289, 0.67, -0.018)),
    ))
    .with_children(|p| {
        p.spawn((
            StarterPlate::default(),
            Name::new("Ball Starter Collider"),
            Transform::from_xyz(MIN_X, 0., 0.),
            Collider::rectangle(0.2, 0.085),
            RigidBody::Kinematic,
            LinearVelocity::default(),
            SweptCcd::default(),
            CollisionMargin(0.012),
            Restitution::from(0.2),
            DebugRender::collider(GOLD.into()),
            CollisionLayers::new(GameLayer::Map, GameLayer::Ball),
            Visibility::Inherited,
            children![(
                part("Starter Plate", &a.starter_plate, &a.starter_plate_material),
                Transform::from_xyz(-MIN_X, 0., 0.),
            )],
        ));
        p.spawn((
            StarterSpring,
            part(
                "Starter Spring",
                &a.starter_spring,
                &a.starter_spring_material,
            ),
        ));
        p.spawn(part(
            "Starter Rod",
            &a.starter_balance_rod,
            &a.starter_balance_rod_material,
        ));
    });
}

fn pull(x: f32) -> f32 {
    ((x - MIN_X) / (MAX_X - MIN_X)).clamp(0., 1.)
}

fn begin_charge(
    plate: Single<(&mut StarterPlate, &Transform, &mut LinearVelocity)>,
    mut sounds: MessageWriter<SoundEvent>,
) {
    let (mut plate, transform, mut velocity) = plate.into_inner();
    plate.held = Duration::ZERO;
    velocity.x = if transform.translation.x < MAX_X {
        CHARGE_SPEED
    } else {
        0.
    };
    sounds.write(SoundEvent::BallStarterCharge);
}

fn begin_fire(
    plate: Single<(&Transform, &mut LinearVelocity), With<StarterPlate>>,
    mut sounds: MessageWriter<SoundEvent>,
) {
    let (transform, mut velocity) = plate.into_inner();
    velocity.x = -1.5 - 2. * pull(transform.translation.x);
    sounds.write(SoundEvent::BallStarterFire);
}

fn move_starter(
    plate: Single<(&mut StarterPlate, &mut Transform, &mut LinearVelocity)>,
    mut spring: Single<&mut Transform, (With<StarterSpring>, Without<StarterPlate>)>,
    state: Res<State<BallStarterState>>,
    mut next: ResMut<NextState<BallStarterState>>,
    mut fired: MessageWriter<BallStarterFireEndEvent>,
    keys: Res<ButtonInput<KeyCode>>,
    controls: Res<KeyboardControls>,
    pads: Query<&Gamepad>,
    time: Res<Time>,
) {
    use BallStarterState::*;
    let (mut plate, mut transform, mut velocity) = plate.into_inner();
    let x = transform.translation.x.clamp(MIN_X, MAX_X);
    transform.translation.x = x;
    spring.scale.x = 1. - 0.55 * pull(x);
    match state.get() {
        Idle => velocity.x = 0.,
        Charge | AutoLaunch => {
            if x == MAX_X {
                velocity.x = 0.;
            }
            if *state == AutoLaunch {
                if x == MAX_X {
                    plate.held += time.delta();
                    if plate.held >= AUTO_HOLD {
                        next.set(AutoFire);
                    }
                }
            } else if !keys.pressed(controls.charge_ball_starter)
                && !pads.iter().any(|pad| pad.pressed(GamepadButton::South))
            {
                next.set(Fire);
            }
        }
        Fire | AutoFire if x == MIN_X => {
            velocity.x = 0.;
            next.set(Idle);
            if *state == Fire {
                fired.write(BallStarterFireEndEvent);
            }
        }
        Fire | AutoFire => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    #[allow(clippy::unwrap_used)]
    fn auto_launch_holds_for_two_seconds_after_full_charge_on_each_launch() {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<KeyboardControls>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<Messages<SoundEvent>>();
        world.init_resource::<Messages<BallStarterFireEndEvent>>();
        world.insert_resource(State::new(BallStarterState::AutoLaunch));
        let plate = world
            .spawn((
                StarterPlate::default(),
                Transform::default(),
                LinearVelocity::default(),
            ))
            .id();
        world.spawn((StarterSpring, Transform::default()));
        for _ in 0..2 {
            world.init_resource::<NextState<BallStarterState>>();
            world.get_mut::<Transform>(plate).unwrap().translation.x = MIN_X;
            world.run_system_once(begin_charge).unwrap();
            for (x, millis, speed) in [
                (MIN_X, 3000, CHARGE_SPEED),
                (MAX_X, 1999, 0.),
                (MAX_X, 1, 0.),
            ] {
                world.get_mut::<Transform>(plate).unwrap().translation.x = x;
                world
                    .resource_mut::<Time>()
                    .advance_by(Duration::from_millis(millis));
                world.run_system_once(move_starter).unwrap();
                assert_eq!(world.get::<LinearVelocity>(plate).unwrap().x, speed);
                assert_eq!(
                    matches!(
                        world.resource::<NextState<BallStarterState>>(),
                        NextState::Pending(BallStarterState::AutoFire)
                    ),
                    millis == 1
                );
            }
            world.remove_resource::<NextState<BallStarterState>>();
        }
    }
}

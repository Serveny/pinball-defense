use super::{GameState, KeyboardControls, audio::SoundEvent, events::collision::GameLayer};
use crate::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        move_flippers.run_if(in_state(GameState::Ingame)),
    );
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum FlipperType {
    Left,
    Right,
}

#[derive(Component)]
struct Flipper {
    pressed: bool,
    acceleration: f32,
}

pub fn spawn(p: &mut ChildSpawnerCommands, assets: &PinballDefenseGltfAssets) {
    for (side, name, mesh, y, sign) in [
        (
            FlipperType::Left,
            "Flipper Left",
            &assets.flipper_left,
            -0.32,
            -1.,
        ),
        (
            FlipperType::Right,
            "Flipper Right",
            &assets.flipper_right,
            0.246,
            1.,
        ),
    ] {
        p.spawn((
            part(name, mesh, &assets.flipper_material),
            Transform::from_xyz(0.83, y, -0.043),
            RigidBody::Kinematic,
            AngularVelocity(0.),
            CenterOfMass::new(0., 0.),
            NoAutoCenterOfMass,
            Flipper {
                pressed: false,
                acceleration: 1.,
            },
            side,
            children![(
                Transform::from_xyz(0.008, sign * -0.115, 0.035),
                Collider::rectangle(0.06, 0.24),
                Restitution {
                    coefficient: 0.4,
                    combine_rule: CoefficientCombine::Multiply
                },
                CollisionLayers::new(GameLayer::Map, GameLayer::Ball),
            )],
        ));
    }
}

fn move_flippers(
    flippers: Query<(&FlipperType, &mut Flipper, &Rotation, &mut AngularVelocity)>,
    keys: Res<ButtonInput<KeyCode>>,
    controls: Res<KeyboardControls>,
    pads: Query<&Gamepad>,
    mut sounds: MessageWriter<SoundEvent>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    for (side, mut flipper, rotation, mut velocity) in flippers {
        let (key, button, sign) = match side {
            FlipperType::Left => (controls.flipper_left, GamepadButton::LeftTrigger, -1.),
            FlipperType::Right => (controls.flipper_right, GamepadButton::RightTrigger, 1.),
        };
        let pressed = keys.pressed(key)
            || pads
                .iter()
                .any(|pad| pad.get(button).is_some_and(|v| v >= 0.5));
        if pressed != flipper.pressed {
            sounds.write(if pressed {
                SoundEvent::FlipperPress
            } else {
                SoundEvent::FlipperRelease
            });
            flipper.pressed = pressed;
        }
        let desired = if pressed {
            let speed = -sign * flipper.acceleration;
            flipper.acceleration += dt * 256.;
            speed
        } else {
            flipper.acceleration = 1.;
            sign * 8.
        };
        let angle = rotation.as_radians();
        let target = (angle + desired * dt).clamp(-0.4, 0.4);
        velocity.0 = if dt > 0. { (target - angle) / dt } else { 0. };
    }
}

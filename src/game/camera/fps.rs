use crate::prelude::*;
use bevy::input::mouse::AccumulatedMouseMotion;

#[derive(Component)]
pub(super) struct LookDirection {
    yaw: f32,
    pitch: f32,
}

impl Default for LookDirection {
    fn default() -> Self {
        Self {
            yaw: -90.,
            pitch: 0.,
        }
    }
}

pub(super) fn move_camera(
    camera: Single<(&mut Transform, &mut LookDirection)>,
    mouse: Res<AccumulatedMouseMotion>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    time: Res<Time>,
) {
    let axis = |plus, minus| f32::from(keys.pressed(plus)) - f32::from(keys.pressed(minus));
    let mut movement = Vec2::new(
        axis(KeyCode::KeyD, KeyCode::KeyA),
        axis(KeyCode::KeyW, KeyCode::KeyS),
    );
    let mut look = mouse.delta * 0.1;
    for pad in &pads {
        movement += pad.left_stick();
        look += pad.right_stick() * Vec2::new(1., -1.);
    }
    let (mut transform, mut direction) = camera.into_inner();
    direction.yaw -= look.x;
    direction.pitch += look.y.clamp(-89., 89.);
    transform.rotation = Quat::from_rotation_z(direction.yaw.to_radians())
        * Quat::from_rotation_x(-direction.pitch.to_radians());
    let offset = transform.rotation * Vec3::new(movement.x, 0., -movement.y).normalize_or_zero();
    transform.translation += offset * time.delta_secs();
}

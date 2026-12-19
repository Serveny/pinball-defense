use super::{
    GameState,
    audio::SoundEvent,
    level::{LevelHub, PointHub},
};
use crate::prelude::*;
use std::f32::consts::{PI, TAU};

pub fn plugin(app: &mut App) {
    app.add_systems(Update, turn_digits.run_if(in_state(GameState::Ingame)));
}

#[derive(Component)]
struct Digit {
    counter: Counter,
    divisor: u32,
    angle: f32,
}

#[derive(Clone, Copy)]
enum Counter {
    Points,
    Level,
}

struct CounterLayout<'a> {
    counter: Counter,
    casing: &'a Handle<Mesh>,
    material: &'a Handle<StandardMaterial>,
    sign: &'a Handle<Mesh>,
    label: &'a Handle<StandardMaterial>,
    cover: &'a Handle<Mesh>,
    y: f32,
    digits: u32,
    first_digit_y: f32,
    spacing: f32,
    cover_y: f32,
}

pub fn spawn(p: &mut ChildSpawnerCommands, a: &PinballDefenseGltfAssets) {
    for layout in [
        CounterLayout {
            counter: Counter::Points,
            casing: &a.analog_counter_10_digit_casing,
            material: &a.analog_counter_casing_10_digit_material,
            sign: &a.point_sign,
            label: &a.points_sign_material,
            cover: &a.analog_counter_10_digit_cover,
            y: -0.563_958,
            digits: 9,
            first_digit_y: 0.096,
            spacing: 0.0242,
            cover_y: 0.004,
        },
        CounterLayout {
            counter: Counter::Level,
            casing: &a.analog_counter_casing_2_digit,
            material: &a.analog_counter_casing_2_digit_material,
            sign: &a.level_sign,
            label: &a.level_sign_material,
            cover: &a.analog_counter_2_digit_cover,
            y: 0.41,
            digits: 2,
            first_digit_y: 0.012,
            spacing: 0.022,
            cover_y: 0.,
        },
    ] {
        p.spawn((
            part("Analog Counter", layout.casing, layout.material),
            Transform::from_xyz(0.98, layout.y, 0.01),
        ))
        .with_children(|p| {
            for i in 0..layout.digits {
                p.spawn((
                    part(
                        "Digit",
                        &a.analog_counter_cylinder,
                        &a.analog_counter_cylinder_material,
                    ),
                    Transform::from_xyz(
                        0.,
                        layout.first_digit_y - i as f32 * layout.spacing,
                        -0.005,
                    ),
                    Digit {
                        counter: layout.counter,
                        divisor: 10u32.pow(i),
                        angle: 0.,
                    },
                ));
            }
            p.spawn((
                part("Sign", layout.sign, layout.label),
                Transform::from_xyz(-0.055, 0., 0.047),
            ));
            p.spawn((
                part("Cover", layout.cover, &a.analog_counter_cover_material),
                Transform::from_xyz(-0.01, layout.cover_y, 0.005),
            ));
        });
    }
}

fn turn_digits(
    digits: Query<(&mut Transform, &mut Digit)>,
    points: Res<PointHub>,
    level: Res<LevelHub>,
    mut sounds: MessageWriter<SoundEvent>,
    time: Res<Time>,
) {
    const STEP: f32 = TAU / 10.;
    for (mut transform, mut digit) in digits {
        let value = match digit.counter {
            Counter::Points => points.0,
            Counter::Level => level.level(),
        };
        let target = ((value / digit.divisor) % 10) as f32 * STEP;
        let remaining = (target - digit.angle).rem_euclid(TAU);
        if remaining == 0. {
            continue;
        }
        let advance = PI * time.delta_secs();
        let angle = if advance >= remaining {
            target
        } else {
            (digit.angle + advance).rem_euclid(TAU)
        };
        if (angle / STEP).floor() != (digit.angle / STEP).floor() {
            sounds.write(SoundEvent::CounterTick);
        }
        digit.angle = angle;
        transform.rotation = Quat::from_rotation_y(-angle);
    }
}

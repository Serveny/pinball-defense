use super::{ExtraFieldFireEvent, ExtraFieldKind};
use crate::game::IngameTime;
use crate::game::audio::SoundEvent;
use crate::game::ball::{self, PinBall};
use crate::game::ball_starter::{BallSpawn, BallStarterState};
use crate::game::cfg::CONFIG;
use crate::prelude::*;
use bevy::platform::collections::HashMap;
use moonshine_save::prelude::Save;

const EFFECT_SECS: f32 = 10.;

#[derive(Component)]
pub struct BonusBall;

pub(super) fn on_extra_field_fire_system(
    mut cmds: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut evr: MessageReader<ExtraFieldFireEvent>,
    mut effects: ResMut<ActiveEffects>,
    mut sound_ev: MessageWriter<SoundEvent>,
    ig_time: Res<IngameTime>,
    ball_spawn: Res<BallSpawn>,
    mut ball_starter_state: ResMut<NextState<BallStarterState>>,
    q_ball: Query<&Transform, With<PinBall>>,
) {
    for ExtraFieldFireEvent(kind) in evr.read() {
        effects.activate(*kind, **ig_time + EFFECT_SECS);
        if *kind == ExtraFieldKind::ExtraBall && !q_ball.iter().any(|tf| in_lane(tf.translation)) {
            let ball_id = ball::spawn(&mut cmds, &mut meshes, &mut materials, ball_spawn.0);
            cmds.entity(ball_id).insert(BonusBall).remove::<Save>();
            ball_starter_state.set(BallStarterState::AutoLaunch);
            sound_ev.write(SoundEvent::ExtraFieldFire);
        }
    }
}

fn in_lane(pos: Vec3) -> bool {
    (0.9..=1.15).contains(&pos.x) && (0.55..=0.75).contains(&pos.y)
}

pub fn ball_damage(
    effects: &ActiveEffects,
    now: f32,
    enemy_max_health: f32,
    level: crate::game::level::Level,
) -> f32 {
    if effects.is_active(now, ExtraFieldKind::InstaKill) {
        return -enemy_max_health;
    }
    let fraction =
        CONFIG.ball_damage_fraction + level as f32 * CONFIG.ball_damage_fraction_per_level;
    -enemy_max_health * fraction.min(CONFIG.ball_damage_fraction_max)
}

#[derive(Resource, Default)]
pub struct ActiveEffects {
    expires: HashMap<ExtraFieldKind, f32>,
}

impl ActiveEffects {
    pub(in crate::game) fn activate(&mut self, kind: ExtraFieldKind, until: f32) {
        self.expires.insert(kind, until);
    }

    pub fn is_active(&self, now: f32, which: ExtraFieldKind) -> bool {
        self.expires.get(&which).is_some_and(|&until| now < until)
    }

    pub fn progress_amount(&self, now: f32, amount: f32) -> f32 {
        if self.is_active(now, ExtraFieldKind::DoubleUpgradePoints) {
            2. * amount
        } else {
            amount
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_field_lane_occupied_guard() {
        for (x, y) in [(0.9, 0.55), (1.15, 0.75)] {
            assert!(in_lane(Vec3::new(x, y, 0.)));
        }
        assert!(in_lane(Vec3::new(1.02, 0.657, 0.)));
        assert!(!in_lane(Vec3::ZERO));
        assert!(!in_lane(Vec3::new(1.2, 0.657, 0.)));
    }

    #[test]
    fn extra_field_effect_active_boundary() {
        let mut effects = ActiveEffects::default();
        assert!(!effects.is_active(0.0, ExtraFieldKind::SlowDown));
        effects.activate(ExtraFieldKind::SlowDown, 5.);
        assert!(effects.is_active(4.9, ExtraFieldKind::SlowDown));
        assert!(!effects.is_active(5., ExtraFieldKind::SlowDown));
        assert!(!effects.is_active(5.1, ExtraFieldKind::SlowDown));
        assert!(!effects.is_active(4.9, ExtraFieldKind::ExtraBall));
        effects.activate(ExtraFieldKind::ExtraBall, 5.);
        assert!(effects.is_active(4.9, ExtraFieldKind::ExtraBall));
        assert!(!effects.is_active(5., ExtraFieldKind::ExtraBall));
    }

    #[test]
    fn extra_field_ball_damage_modes() {
        let mut effects = ActiveEffects::default();
        let base = -300. * CONFIG.ball_damage_fraction;
        assert_eq!(ball_damage(&effects, 10., 300., 0), base);
        effects.activate(ExtraFieldKind::DoubleUpgradePoints, 5.);
        assert_eq!(ball_damage(&effects, 4.9, 300., 0), base);
        effects.activate(ExtraFieldKind::InstaKill, 20.);
        assert_eq!(ball_damage(&effects, 15., 300., 0), -300.);
        assert_eq!(ball_damage(&effects, 20., 300., 0), base);
    }

    #[test]
    fn double_upgrade_points_doubles_progress_amount() {
        let mut effects = ActiveEffects::default();
        assert_eq!(effects.progress_amount(4.9, 0.1), 0.1);
        effects.activate(ExtraFieldKind::DoubleUpgradePoints, 5.);
        assert_eq!(effects.progress_amount(4.9, 0.1), 0.2);
        assert_eq!(effects.progress_amount(5., 0.1), 0.1);
    }

    #[test]
    fn ball_damage_scales_with_level_and_caps() {
        let effects = ActiveEffects::default();
        for (level, damage) in [(0, 90.), (3, 135.), (20, 150.)] {
            assert!((ball_damage(&effects, 10., 300., level) + damage).abs() < 1e-4);
        }
        assert!(
            ball_damage(&effects, 10., 300., 20).abs() <= 300. * CONFIG.ball_damage_fraction_max
        );
    }
}

use super::Enemy;
use crate::game::{
    IngameTime,
    audio::SoundEvent,
    extra::{ActiveEffects, ExtraFieldKind},
    health::ChangeHealthEvent,
    player_life::LifeBar,
};
use crate::prelude::*;

pub(super) const WALK_SPEED: f32 = 0.2;

pub(super) fn walk_system(
    mut cmds: Commands,
    mut q_enemy: Query<(Entity, &mut Transform, &mut Enemy)>,
    time: Res<Time>,
    mut health_ev: MessageWriter<ChangeHealthEvent>,
    mut sound_ev: MessageWriter<SoundEvent>,
    q_life_bar: Query<Entity, With<LifeBar>>,
) {
    for (id, mut transform, mut enemy) in &mut q_enemy {
        let distance = time.delta_secs() * enemy.current_speed;
        if let Some(pos) = enemy.step.walk(transform.translation, distance) {
            transform.translation = pos;
        } else {
            cmds.entity(id).try_despawn();
            if let Ok(bar) = q_life_bar.single() {
                health_ev.write(ChangeHealthEvent::new(bar, -10.));
                sound_ev.write(SoundEvent::EnemyReachEnd);
            }
        }
    }
}

pub(super) fn recover_speed_system(
    time: Res<Time>,
    effects: Res<ActiveEffects>,
    ig_time: Res<IngameTime>,
    mut q_enemy: Query<&mut Enemy>,
) {
    let frozen = effects.is_active(**ig_time, ExtraFieldKind::SlowDown);
    for mut enemy in &mut q_enemy {
        if frozen {
            enemy.slow_down(0.5);
        } else if enemy.current_speed < enemy.speed {
            enemy.current_speed =
                (enemy.current_speed + time.delta_secs() * 0.2).clamp(0., enemy.speed);
        }
    }
}

use super::TowerReady;
use super::target::Targets;
use crate::game::health::ChangeHealthEvent;
use crate::prelude::*;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub(super) struct DamageOverTime(pub f32);

pub(super) fn damage_over_time_system(
    time: Res<Time>,
    q_tower: Query<(&Targets, &DamageOverTime), With<TowerReady>>,
    mut health_ev: MessageWriter<ChangeHealthEvent>,
) {
    for (targets, damage) in q_tower.iter() {
        for enemy_id in &targets.0 {
            health_ev.write(ChangeHealthEvent::new(
                *enemy_id,
                -damage.0 * time.delta_secs(),
            ));
        }
    }
}

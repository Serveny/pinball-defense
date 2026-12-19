use super::{GameState, IngameTime, events_active};
use crate::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_message::<ChangeHealthEvent>()
        .register_type::<Health>()
        .register_type::<HealthRecovery>()
        .add_systems(
            Update,
            health_recovery_system.run_if(in_state(GameState::Ingame)),
        )
        .add_systems(Update, on_change_health_system.run_if(events_active));
}

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct Health {
    current: f32,
    max: f32,
}

impl Health {
    pub fn new(max: f32) -> Self {
        Self { current: max, max }
    }

    pub fn fraction(&self) -> f32 {
        self.current / self.max
    }

    pub fn is_empty(&self) -> bool {
        self.current <= 0.
    }

    pub fn max(&self) -> f32 {
        self.max
    }
}

#[derive(Message)]
pub struct ChangeHealthEvent {
    pub health_id: Entity,
    pub amount: f32,
}

impl ChangeHealthEvent {
    pub fn new(health_id: Entity, amount: f32) -> Self {
        Self { health_id, amount }
    }
}

fn on_change_health_system(
    ig_time: Res<IngameTime>,
    mut evr: MessageReader<ChangeHealthEvent>,
    mut q_health: Query<(&mut Health, Option<&mut HealthRecovery>)>,
) {
    for ev in evr.read() {
        let Ok((mut health, recovery)) = q_health.get_mut(ev.health_id) else {
            continue;
        };
        health.current = (health.current + ev.amount).clamp(0., health.max);
        if let Some(mut recovery) = recovery
            && ev.amount.is_sign_negative()
        {
            recovery.time_next_recover = ig_time.0 + recovery.timeout_after_damage;
        }
    }
}

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct HealthRecovery {
    amount_per_second: f32,
    timeout_after_damage: f32,
    time_next_recover: f32,
}

impl HealthRecovery {
    pub fn new(amount_per_second: f32, timeout_after_damage: f32) -> Self {
        Self {
            amount_per_second,
            timeout_after_damage,
            time_next_recover: 0.,
        }
    }
}

fn health_recovery_system(
    time: Res<Time>,
    ig_time: Res<IngameTime>,
    q_recovery: Query<(Entity, &Health, &HealthRecovery)>,
    mut health_ev: MessageWriter<ChangeHealthEvent>,
) {
    for (id, health, rec) in &q_recovery {
        if health.current < health.max && rec.time_next_recover <= ig_time.0 {
            health_ev.write(ChangeHealthEvent::new(
                id,
                rec.amount_per_second * time.delta_secs(),
            ));
        }
    }
}

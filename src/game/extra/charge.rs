use super::effects::ActiveEffects;
use super::{ExtraFieldFireEvent, ExtraFieldKind};
use crate::game::IngameTime;
use crate::game::audio::SoundEvent;
use crate::game::ball::CollisionWithBallEvent;
use crate::game::progress::{ProgressBarCountUpEvent, ProgressBarFullEvent, RadialProgressBar};
use crate::prelude::*;
use crate::utils::RelEntity;

fn charge_amount(hits_needed: u32) -> f32 {
    1. / hits_needed.max(1) as f32
}

pub(super) fn on_charge_system(
    mut prog_bar_ev: MessageWriter<ProgressBarCountUpEvent>,
    mut sound_ev: MessageWriter<SoundEvent>,
    mut evr: MessageReader<CollisionWithBallEvent>,
    q_field: Query<&ExtraFieldKind, With<Collider>>,
    q_bar: Query<(&RelEntity, &RadialProgressBar)>,
    effects: Res<ActiveEffects>,
    ig_time: Res<IngameTime>,
) {
    for CollisionWithBallEvent(_, id) in evr.read() {
        if let Ok(field) = q_field.get(*id) {
            let fast_forwarding = q_bar
                .iter()
                .any(|(rel, bar)| rel.0 == *id && bar.is_fast_forwarding());
            if effects.is_active(**ig_time, *field) || fast_forwarding {
                continue;
            }
            prog_bar_ev.write(ProgressBarCountUpEvent(
                *id,
                effects.progress_amount(**ig_time, charge_amount(field.hits_needed())),
            ));
            sound_ev.write(SoundEvent::ExtraFieldHit);
        }
    }
}

pub(super) fn on_fire_system(
    mut fire_ev: MessageWriter<ExtraFieldFireEvent>,
    mut evr: MessageReader<ProgressBarFullEvent>,
    q_field: Query<&ExtraFieldKind, With<Collider>>,
) {
    for ProgressBarFullEvent(id) in evr.read() {
        if let Ok(field) = q_field.get(*id) {
            fire_ev.write(ExtraFieldFireEvent(*field));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_field_charge_amount_is_inverse_of_hits() {
        assert_eq!(charge_amount(2), 0.5);
        assert_eq!(charge_amount(4), 0.25);
        assert_eq!(charge_amount(8), 0.125);
        assert!(charge_amount(0).is_finite());
    }

    #[test]
    fn ball_hit_on_extra_field_emits_count_up_event() {
        let mut app = App::new();
        app.add_message::<ProgressBarCountUpEvent>()
            .add_message::<CollisionWithBallEvent>()
            .add_message::<SoundEvent>()
            .init_resource::<ActiveEffects>()
            .init_resource::<IngameTime>()
            .add_systems(Update, on_charge_system);

        let world = app.world_mut();
        let field_id = world
            .spawn((ExtraFieldKind::SlowDown, Collider::circle(0.071)))
            .id();
        let locked = world.spawn(ExtraFieldKind::InstaKill).id();
        let ball = world.spawn_empty().id();
        for field in [field_id, locked] {
            world.write_message(CollisionWithBallEvent(ball, field));
        }
        app.update();
        let events = app.world().resource::<Messages<ProgressBarCountUpEvent>>();
        let mut ids = events.iter_current_update_messages().map(|ev| ev.0);
        assert_eq!(ids.next(), Some(field_id));
        assert_eq!(ids.next(), None);
    }
}

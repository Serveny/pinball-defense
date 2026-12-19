use crate::game::pinball_menu::PinballMenuEvent;
use crate::game::tower::TowerReady;
use crate::prelude::*;
use bevy_tweening::AnimCompletedEvent;

#[derive(Component)]
pub enum AfterTween {
    DeleteEntity,
    ActivatePinballMenu,
    ActivateTower,
}

pub(super) fn on_tween_completed_system(
    mut cmds: Commands,
    mut evr: MessageReader<AnimCompletedEvent>,
    mut pm_status_ev: MessageWriter<PinballMenuEvent>,
    q_after_tween: Query<&AfterTween>,
) {
    for ev in evr.read() {
        let bevy_tweening::AnimTargetKind::Component { entity } = ev.target else {
            continue;
        };
        let Ok(action) = q_after_tween.get(entity) else {
            continue;
        };
        match action {
            AfterTween::DeleteEntity => cmds.entity(ev.anim_entity).try_despawn(),
            AfterTween::ActivatePinballMenu => {
                pm_status_ev.write(PinballMenuEvent::SetReady);
            }
            AfterTween::ActivateTower => {
                cmds.entity(entity).try_insert(TowerReady);
            }
        }
        cmds.entity(entity).try_remove::<AfterTween>();
    }
}

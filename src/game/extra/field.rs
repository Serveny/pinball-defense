use super::{ActiveEffects, ExtraFieldKind, ExtraFieldUnlockEvent, KINDS};
use crate::game::IngameTime;
use crate::game::events::collision::GameLayer;
use crate::game::level::{BallCollisionPoints, LevelHub};
use crate::game::light::{ContactLight, FlashLight, LightOnCollision, contact_light_bundle};
use crate::game::progress::{
    EXTRA_FIELD_PROGRESS_COLOR, Progress, ProgressBarResetEvent, RadialProgressCasing, spawn_radial,
};
use crate::prelude::*;
use crate::settings::GraphicsSettings;
use bevy_tweening::{Tween, TweenAnim, lens::TransformPositionLens};
use std::time::Duration;

pub fn spawn_fields(
    p: &mut ChildSpawnerCommands,
    settings: &GraphicsSettings,
    positions: [Vec3; 4],
) {
    for (kind, pos) in KINDS.into_iter().zip(positions) {
        p.spawn((
            Name::new("Extra Field"),
            Transform::from_translation(pos),
            kind,
            Progress::default(),
            Visibility::Hidden,
        ))
        .with_child(contact_light_bundle(settings, kind.color()));
    }
}

pub(in crate::game) fn field_sensor() -> impl Bundle {
    (
        Sensor,
        Collider::circle(0.071),
        CollisionEventsEnabled,
        CollisionLayers::new(GameLayer::Map, GameLayer::Ball),
    )
}

fn unlocks<T: Copy>(fields: &[(T, bool)], level: u32) -> impl Iterator<Item = T> {
    let active = fields.iter().filter(|(_, active)| *active).count();
    let count = (level as usize / 4).saturating_sub(active);
    fields
        .iter()
        .filter_map(|&(field, active)| (!active).then_some(field))
        .take(count)
}

pub(super) fn update_fields_system(
    mut cmds: Commands,
    level: Res<LevelHub>,
    q_field: Query<(Entity, &ExtraFieldKind, Has<Collider>)>,
    assets: Res<PinballDefenseGltfAssets>,
    tex: Res<PinballDefenseAssets>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    if !level.is_changed() {
        return;
    }
    let fields: Vec<_> = q_field
        .iter()
        .map(|(id, kind, active)| ((id, *kind), active))
        .collect();
    for (id, kind) in unlocks(&fields, level.level()) {
        cmds.write_message(ExtraFieldUnlockEvent(kind));
        cmds.entity(id)
            .insert((
                field_sensor(),
                BallCollisionPoints(50),
                LightOnCollision,
                CollidingEntities::default(),
                Visibility::Inherited,
            ))
            .with_children(|p| {
                spawn_radial(
                    p,
                    &assets,
                    Some(kind.icon(&tex)),
                    &mut mats,
                    id,
                    EXTRA_FIELD_PROGRESS_COLOR,
                    0.,
                    None,
                );
            });
    }
}

pub(super) fn button_press_system(
    fields: Query<(&Children, &CollidingEntities), With<ExtraFieldKind>>,
    mut casings: Query<&mut Transform, With<RadialProgressCasing>>,
    mut cmds: Commands,
) {
    for (children, colliding) in &fields {
        if colliding.is_empty() {
            continue;
        }
        for child in children.iter() {
            let Ok(mut transform) = casings.get_mut(child) else {
                continue;
            };
            transform.translation.z = -0.003;
            let release = Tween::new(
                bevy::curve::EaseFunction::QuadraticOut,
                Duration::from_secs(1),
                TransformPositionLens {
                    start: Vec3::Z * transform.translation.z,
                    end: Vec3::ZERO,
                },
            );
            cmds.entity(child).insert(TweenAnim::new(release));
        }
    }
}

#[derive(Component)]
pub(super) struct EffectActive;

pub(super) fn sync_effects_system(
    mut cmds: Commands,
    fields: Query<(Entity, &ExtraFieldKind, &Children, Has<EffectActive>)>,
    mut lights: Query<&mut Visibility, With<ContactLight>>,
    effects: Res<ActiveEffects>,
    ig_time: Res<IngameTime>,
    mut reset: MessageWriter<ProgressBarResetEvent>,
) {
    for (id, &kind, children, was_active) in &fields {
        let active = effects.is_active(**ig_time, kind);
        if active == was_active {
            continue;
        }
        if active {
            cmds.entity(id).insert(EffectActive);
        } else {
            cmds.entity(id).remove::<EffectActive>();
            reset.write(ProgressBarResetEvent(id));
        }
        if kind == ExtraFieldKind::ExtraBall {
            continue;
        }
        for child in children.iter() {
            let Ok(mut visibility) = lights.get_mut(child) else {
                continue;
            };
            if active {
                cmds.entity(child).insert(FlashLight);
                *visibility = Visibility::Inherited;
            } else {
                cmds.entity(child).remove::<FlashLight>();
                *visibility = Visibility::Hidden;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_field_pick_returns_none_when_all_active() {
        assert!(unlocks(&[(0, true); 4], 20).next().is_none());
    }

    #[test]
    fn extra_field_pick_returns_first_inactive() {
        let fields = [(0, true), (1, false), (2, false), (3, false)];
        assert_eq!(unlocks(&fields, 8).collect::<Vec<_>>(), [1]);
        assert_eq!(unlocks(&fields, 12).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(unlocks(&[(0, false); 4], 4).next(), Some(0));
    }
}

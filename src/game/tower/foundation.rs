use crate::game::events::collision::GameLayer;
use crate::game::events::tween_completed::AfterTween;
use crate::game::level::{BallCollisionPoints, Level, LevelHub, LevelUpEvent};
use crate::game::light::{FlashLight, LightOnCollision, contact_light_bundle};
use crate::game::pinball_menu::{SelectedFoundation, TowerMenuExecuteEvent};
use crate::game::progress::{self, Progress};
use crate::game::world::QueryWorld;
use crate::prelude::*;
use crate::settings::GraphicsSettings;
use bevy::color::palettes::css::GREEN;
use bevy_tweening::TweenAnim;
use bevy_tweening::{
    Delay, Tween,
    lens::{TransformPositionLens, TransformRotationLens},
};
use moonshine_save::prelude::Save;
use std::{f32::consts::FRAC_PI_2, time::Duration};

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Save, Progress)]
pub struct TowerFoundation {
    pub(super) hit_progress: f32,
}

#[derive(Component)]
pub(super) struct Lid(f32);

pub(crate) fn spawns_on_level_up(new_level: Level) -> bool {
    new_level < 3 || new_level.is_multiple_of(2)
}

fn spawns_on_event(new_level: Level, current_level: Level) -> bool {
    spawns_on_level_up(new_level) && new_level == current_level
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sinking_foundation_stays_detached() {
        let mut app = App::new();
        app.init_resource::<PinballDefenseGltfAssets>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<GraphicsSettings>()
            .add_systems(Update, reattach_foundations_system);
        let world = app.world_mut();
        world.spawn(crate::game::world::PinballWorld);
        let id = world.spawn(TowerFoundation { hit_progress: 0.1 }).id();
        app.update();
        let foundation = app.world_mut().entity_mut(id);
        assert!(foundation.contains::<Collider>());
        let count = foundation.get::<Children>().unwrap().len();
        app.world_mut().entity_mut(id).remove::<(Collider, Save)>();
        app.update();
        let foundation = app.world().entity(id);
        assert!(!foundation.contains::<Collider>());
        assert_eq!(foundation.get::<Children>().unwrap().len(), count);
    }

    #[test]
    fn foundation_replayed_level_ups_do_not_spawn() {
        assert!(spawns_on_event(1, 1));
        assert!(spawns_on_event(4, 4));
        assert!(!spawns_on_event(3, 10));
        assert!(!spawns_on_event(2, 10));
    }
}

pub(super) fn on_spawn_system(
    mut cmds: Commands,
    mut evr: MessageReader<LevelUpEvent>,
    marks: Query<(Entity, &Transform), (With<FoundationBuildMark>, Without<TweenAnim>)>,
    q_world: QueryWorld,
    level: Res<LevelHub>,
) {
    let Ok(world) = q_world.single() else {
        return;
    };
    let mut available = marks.iter();
    for LevelUpEvent(new_level) in evr.read() {
        if spawns_on_event(*new_level, level.level())
            && let Some((id, transform)) = available.next()
        {
            let pos = transform.translation;
            set_despawn_animation(&mut cmds, id, pos, 1.);
            cmds.spawn((
                ChildOf(world),
                Transform::from_translation(pos),
                TowerFoundation {
                    hit_progress: level.foundation_hit_progress(),
                },
                TweenAnim::new(slide(pos - Vec3::Z * 0.02, pos)),
            ));
        }
    }
}

fn foundation_view_bundle(a: &PinballDefenseGltfAssets) -> impl Bundle {
    (
        part(
            "Tower Foundation",
            &a.foundation_ring,
            &a.foundation_ring_material,
        ),
        Sensor,
        Collider::circle(0.07),
        DebugRender::collider(GREEN.into()),
        CollisionLayers::new(GameLayer::Tower, GameLayer::Ball),
        BallCollisionPoints(10),
        LightOnCollision,
    )
}

pub(super) fn reattach_foundations_system(
    mut cmds: Commands,
    assets: Res<PinballDefenseGltfAssets>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    graphics: Res<GraphicsSettings>,
    q_world: QueryWorld,
    foundations: Query<(Entity, &Progress), (With<TowerFoundation>, With<Save>, Without<Collider>)>,
) {
    let Ok(world) = q_world.single() else { return };
    let lid = |name, mesh, sign| {
        (
            part(name, mesh, &assets.foundation_lid_material),
            Transform::from_xyz(-0.06 * sign, 0., 0.),
            Lid(sign),
        )
    };
    for (id, progress) in &foundations {
        let top = lid("Tower Foundation Top", &assets.foundation_lid_top, 1.);
        let bottom = lid(
            "Tower Foundation Bottom",
            &assets.foundation_lid_bottom,
            -1.,
        );
        let light = contact_light_bundle(&graphics, Color::srgb_u8(134, 166, 86));
        cmds.entity(id).insert((
            ChildOf(world),
            foundation_view_bundle(&assets),
            children![light, top],
        ));
        cmds.spawn((ChildOf(id), bottom)).with_children(|p| {
            let position = Transform::from_xyz(-0.06, 0., 0.);
            progress::spawn(
                p,
                &assets,
                &mut mats,
                id,
                position,
                progress::UPGRADE_PROGRESS_COLOR,
                progress.0,
            );
        });
    }
}

pub(super) fn cleanup_build_marks_system(
    mut cmds: Commands,
    q_foundations: Query<&Transform, With<TowerFoundation>>,
    q_towers: Query<&super::Tower>,
    q_marks: Query<(Entity, &Transform), (With<FoundationBuildMark>, Without<TweenAnim>)>,
) {
    for (mark_id, mark_trans) in &q_marks {
        let pos = mark_trans.translation;
        if q_foundations
            .iter()
            .any(|f| f.translation.distance(pos) < 0.01)
            || q_towers
                .iter()
                .any(|t| t.pos.truncate().distance(pos.truncate()) < 0.01)
        {
            cmds.entity(mark_id).despawn();
        }
    }
}

fn slide(start: Vec3, end: Vec3) -> Tween {
    Tween::new(
        EaseFunction::QuadraticIn,
        Duration::from_secs(2),
        TransformPositionLens { start, end },
    )
}

fn set_despawn_animation(cmds: &mut Commands, id: Entity, pos: Vec3, delay: f32) {
    let sink = slide(pos, pos - Vec3::Z * 0.1).with_cycle_completed_event(true);
    let sequence = Delay::new(Duration::from_secs_f32(delay)).then(sink);
    cmds.entity(id)
        .insert((TweenAnim::new(sequence), AfterTween::DeleteEntity));
}

pub(super) fn on_despawn_system(
    mut cmds: Commands,
    mut evr: MessageReader<TowerMenuExecuteEvent>,
    lights: Query<(), With<FlashLight>>,
    foundations: Query<(&Transform, &Children), With<TowerFoundation>>,
    lids: Query<&Lid>,
) {
    for ev in evr.read() {
        let id = ev.foundation_id;
        let Ok((transform, children)) = foundations.get(id) else {
            continue;
        };
        for &child in children {
            if let Ok(side) = lids.get(child) {
                let lens = TransformRotationLens {
                    start: Quat::IDENTITY,
                    end: Quat::from_rotation_y(-side.0 * FRAC_PI_2),
                };
                let open = Tween::new(EaseFunction::QuadraticIn, Duration::from_secs(2), lens);
                cmds.entity(child).insert(TweenAnim::new(open));
            } else if lights.contains(child) {
                cmds.entity(child)
                    .remove::<FlashLight>()
                    .insert(Visibility::Hidden);
            }
        }
        cmds.entity(id)
            .remove::<(Collider, Save, SelectedFoundation)>();
        set_despawn_animation(&mut cmds, id, transform.translation, 3.);
    }
}

#[derive(Component)]
pub(super) struct FoundationBuildMark;

pub fn build_mark(assets: &PinballDefenseGltfAssets, pos: Vec3, i: usize) -> impl Bundle {
    (
        Name::new(format!("Build Mark {i}")),
        FoundationBuildMark,
        Mesh3d(assets.build_mark.clone()),
        MeshMaterial3d(assets.build_mark_material.clone()),
        Transform::from_translation(pos),
    )
}

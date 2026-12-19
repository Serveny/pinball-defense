use super::{PinballCamera, project_3d_to_2d_screen};
use crate::AppState;
use crate::game::enemy::Enemy;
use crate::game::extra::ExtraFieldKind;
use crate::game::health::Health;
use crate::game::progress::{
    ENEMY_HEALTH_COLOR, EXTRA_FIELD_PROGRESS_COLOR, Progress, ProgressBarCountUpEvent,
    ProgressBarResetEvent, UPGRADE_PROGRESS_COLOR,
};
use crate::game::tower::{Tower, foundation::TowerFoundation};
use avian2d::prelude::Collider;
use bevy::ecs::entity::EntityHashSet;
use bevy::prelude::*;

const VISIBLE_SECS: f32 = 2.;

#[derive(Component)]
pub(super) struct Bar {
    owner: Entity,
    hide: Option<Timer>,
}

pub(super) fn spawn(
    mut cmds: Commands,
    enemies: Query<(Entity, &Health), Added<Enemy>>,
    upgrades: Query<(Entity, &Progress), Or<(Added<Tower>, Added<TowerFoundation>)>>,
    extras: Query<(Entity, &Progress), (With<ExtraFieldKind>, Added<Collider>)>,
) {
    for (owner, health) in &enemies {
        spawn_bar(
            &mut cmds,
            owner,
            health.fraction(),
            ENEMY_HEALTH_COLOR,
            false,
        );
    }
    for (owner, progress) in &upgrades {
        spawn_bar(&mut cmds, owner, progress.0, UPGRADE_PROGRESS_COLOR, true);
    }
    for (owner, progress) in &extras {
        spawn_bar(
            &mut cmds,
            owner,
            progress.0,
            EXTRA_FIELD_PROGRESS_COLOR,
            true,
        );
    }
}

fn spawn_bar(cmds: &mut Commands, owner: Entity, initial: f32, color: Color, transient: bool) {
    cmds.spawn((
        Name::new("Progress UI Bar"),
        Bar {
            owner,
            hide: transient.then(|| Timer::from_seconds(VISIBLE_SECS, TimerMode::Once)),
        },
        DespawnOnExit(AppState::Game),
        if transient {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        },
        Node {
            width: Val::Percent(3.),
            height: Val::Percent(1.5),
            position_type: PositionType::Absolute,
            border: UiRect::all(Val::Px(1.)),
            margin: UiRect::new(
                Val::Percent(-1.5),
                Val::DEFAULT,
                Val::Percent(-1.5),
                Val::DEFAULT,
            ),
            ..default()
        },
        BorderColor::from(Color::BLACK),
        BackgroundColor(Color::WHITE),
        children![(
            Node {
                width: Val::Percent(initial * 100.),
                height: Val::Percent(100.),
                ..default()
            },
            BackgroundColor(color),
        )],
    ));
}

pub(super) fn update(
    mut cmds: Commands,
    time: Res<Time>,
    mut hits: MessageReader<ProgressBarCountUpEvent>,
    mut resets: MessageReader<ProgressBarResetEvent>,
    owners: Query<(Option<&Transform>, Option<&Progress>, Option<&Health>)>,
    camera: Query<(&GlobalTransform, &Camera), With<PinballCamera>>,
    mut bars: Query<(Entity, &mut Bar, &mut Visibility, &mut Node, &Children)>,
    mut fills: Query<&mut Node, Without<Bar>>,
) {
    let hits: EntityHashSet = hits.read().map(|ev| ev.0).collect();
    let resets: EntityHashSet = resets.read().map(|ev| ev.0).collect();
    for (id, mut bar, mut visibility, mut node, children) in &mut bars {
        let owner = bar.owner;
        let Ok((transform, progress, health)) = owners.get(owner) else {
            cmds.entity(id).despawn();
            continue;
        };
        let Some(mut fill) = children.first().and_then(|id| fills.get_mut(*id).ok()) else {
            continue;
        };
        let Val::Percent(width) = fill.width else {
            continue;
        };
        let target = if let Some(timer) = &mut bar.hide {
            let Some(progress) = progress else { continue };
            if resets.contains(&owner) {
                *visibility = Visibility::Hidden;
                fill.width = Val::Percent(0.);
                continue;
            }
            if hits.contains(&owner) {
                *visibility = Visibility::Visible;
                timer.reset();
            }
            if timer.tick(time.delta()).is_finished() || width >= 100. && progress.0 >= 1. {
                *visibility = Visibility::Hidden;
            }
            progress.0
        } else {
            let Some(health) = health else { continue };
            health.fraction()
        };
        let step = time.delta_secs() * 100.;
        let delta = (target * 100. - width).clamp(-step, step);
        if delta != 0. {
            fill.width = Val::Percent(width + delta);
        }
        if let (Some(transform), Ok((cam, camera))) = (transform, camera.single()) {
            let screen = project_3d_to_2d_screen(transform.translation, cam, camera);
            node.left = Val::Px(screen.x);
            node.top = Val::Px(screen.y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn setup() -> App {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<ProgressBarCountUpEvent>()
            .add_message::<ProgressBarResetEvent>()
            .add_systems(Update, (spawn, update).chain());
        app
    }

    fn tower() -> (App, Entity) {
        let mut app = setup();
        let owner = app
            .world_mut()
            .spawn((Tower::new(Vec3::ZERO), Progress(0.5)))
            .id();
        app.update();
        (app, owner)
    }

    fn bar(app: &mut App) -> (Entity, Visibility, Color, Val) {
        let world = app.world_mut();
        let (bar, vis, children) = world
            .query::<(&Bar, &Visibility, &Children)>()
            .single(world)
            .unwrap();
        let fill = world.entity(*children.first().unwrap());
        (
            bar.owner,
            *vis,
            fill.get::<BackgroundColor>().unwrap().0,
            fill.get::<Node>().unwrap().width,
        )
    }

    fn hit(app: &mut App, owner: Entity) {
        app.world_mut()
            .write_message(ProgressBarCountUpEvent(owner, 0.25));
        app.update();
    }

    #[test]
    fn transient_bar_spawns_orange_and_hidden() {
        let (mut app, owner) = tower();
        assert_eq!(
            bar(&mut app),
            (
                owner,
                Visibility::Hidden,
                UPGRADE_PROGRESS_COLOR,
                Val::Percent(50.)
            )
        );
    }

    #[test]
    fn enemy_health_bar_spawns_red() {
        let mut app = setup();
        let owner = app
            .world_mut()
            .spawn((Enemy::new(1, default()), Health::new(100.)))
            .id();
        app.update();
        assert_eq!(
            bar(&mut app),
            (
                owner,
                Visibility::Inherited,
                ENEMY_HEALTH_COLOR,
                Val::Percent(100.)
            )
        );
    }

    #[test]
    fn transient_bar_shown_on_hit_and_resets_timer() {
        let (mut app, owner) = tower();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(1));
        hit(&mut app, owner);
        hit(&mut app, owner);
        assert_eq!(bar(&mut app).1, Visibility::Visible);
    }

    #[test]
    fn transient_bar_hides_after_timeout() {
        let (mut app, owner) = tower();
        hit(&mut app, owner);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(VISIBLE_SECS));
        app.update();
        assert_eq!(bar(&mut app).1, Visibility::Hidden);
    }

    #[test]
    fn transient_bar_hidden_and_reset_on_progress_reset_event() {
        let (mut app, owner) = tower();
        hit(&mut app, owner);
        app.world_mut().write_message(ProgressBarResetEvent(owner));
        app.update();
        assert_eq!(bar(&mut app).1, Visibility::Hidden);
        assert_eq!(bar(&mut app).3, Val::Percent(0.));
    }
}

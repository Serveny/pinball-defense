use super::TowerSightSensor;
use crate::game::enemy::Enemy;
use crate::prelude::*;
use crate::utils::RelEntity;
use bevy::platform::collections::HashSet;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub(super) struct SightRadius(pub f32);

#[derive(Component, Default)]
pub(super) struct AimFirstEnemy {
    enemy: Option<Entity>,
    pub position: Option<Vec3>,
}

#[derive(Component, Default)]
pub(super) struct EnemiesWithinReach(pub HashSet<Entity>);

#[derive(Component, Default)]
pub(super) struct Targets(pub HashSet<Entity>);

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct TargetAllInReach;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct ConeFov(pub f32);

#[derive(Component)]
pub struct ConeAim(pub Vec3);

pub(super) fn select_targets_system(
    mut towers: Query<(
        &EnemiesWithinReach,
        &mut Targets,
        Option<&mut AimFirstEnemy>,
        Has<ConeFov>,
        Has<TargetAllInReach>,
    )>,
    enemies: Query<&Transform, With<Enemy>>,
) {
    for (reach, mut targets, aim, cone, all) in &mut towers {
        if all {
            targets.0.clone_from(&reach.0);
        } else if let Some(mut aim) = aim {
            aim.enemy = match aim.enemy {
                Some(id) => reach.0.contains(&id).then_some(id),
                None => reach.0.iter().next().copied(),
            };
            aim.position = aim
                .enemy
                .and_then(|id| enemies.get(id).ok())
                .map(|tf| tf.translation);
            targets.0.clear();
            if !cone {
                targets.0.extend(aim.enemy);
            }
        }
    }
}

pub(super) fn cone_selection_system(
    mut towers: Query<(&mut Targets, &ConeFov, &AimFirstEnemy, &EnemiesWithinReach)>,
    enemies: Query<&Transform, With<Enemy>>,
    pivots: Query<(&GlobalTransform, &ConeAim, &RelEntity)>,
) {
    for (pivot, axis, tower) in &pivots {
        let Ok((mut targets, fov, aim, reach)) = towers.get_mut(tower.0) else {
            continue;
        };
        if aim.enemy.is_none() {
            continue;
        }
        let beam = pivot.rotation() * axis.0;
        for &enemy in &reach.0 {
            if let Ok(tf) = enemies.get(enemy)
                && is_in_cone(beam, tf.translation - pivot.translation(), fov.0 / 2.)
            {
                targets.0.insert(enemy);
            }
        }
    }
}

pub(super) fn is_in_cone(beam: Vec3, to_enemy: Vec3, half_angle: f32) -> bool {
    beam != Vec3::ZERO && to_enemy != Vec3::ZERO && beam.angle_between(to_enemy) <= half_angle
}

pub(super) fn update_reach_system(
    mut started: MessageReader<CollisionStart>,
    mut ended: MessageReader<CollisionEnd>,
    mut despawned: RemovedComponents<Enemy>,
    mut towers: Query<&mut EnemiesWithinReach>,
    sensors: Query<&ChildOf, With<TowerSightSensor>>,
) {
    let mut update = |a, b, entering| {
        for (sensor, enemy) in [(a, b), (b, a)] {
            if let Ok(tower) = sensors.get(sensor)
                && let Ok(mut reach) = towers.get_mut(tower.parent())
            {
                if entering {
                    reach.0.insert(enemy);
                } else {
                    reach.0.remove(&enemy);
                }
                break;
            }
        }
    };
    for ev in started.read() {
        update(ev.collider1, ev.collider2, true);
    }
    for ev in ended.read() {
        update(ev.collider1, ev.collider2, false);
    }
    for enemy in despawned.read() {
        for mut reach in &mut towers {
            reach.0.remove(&enemy);
        }
    }
}

#[cfg(test)]
mod cone_tests {
    use super::*;

    #[test]
    fn enemy_inside_full_cone_width_is_hit() {
        let beam = Vec3::NEG_Z;
        let to_enemy = Vec3::new(0.1, 0., -0.3);
        assert!(is_in_cone(beam, to_enemy, 45_f32.to_radians() / 2.));
    }

    #[test]
    fn enemy_outside_cone_is_missed() {
        let beam = Vec3::NEG_Z;
        let to_enemy = Vec3::new(0.2, 0., -0.1);
        assert!(!is_in_cone(beam, to_enemy, 45_f32.to_radians() / 2.));
    }

    #[test]
    fn boundary_enemy_is_hit() {
        let beam = Vec3::NEG_Z;
        let to_enemy = beam + Vec3::X * (45_f32.to_radians() / 2. - 1e-4).tan();
        assert!(is_in_cone(beam, to_enemy, 45_f32.to_radians() / 2.));
    }

    #[test]
    fn zero_beam_or_target_never_matches() {
        assert!(!is_in_cone(Vec3::ZERO, Vec3::NEG_Z, 1.));
        assert!(!is_in_cone(Vec3::NEG_Z, Vec3::ZERO, 1.));
    }
}

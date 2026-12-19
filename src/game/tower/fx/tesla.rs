use super::super::TowerReady;
use super::super::target::EnemiesWithinReach;
use super::super::types::tesla::{ELECTRODE_Z, TeslaTower};
use crate::game::enemy::Enemy;
use crate::game::particles::SphereFx;
use crate::prelude::*;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::color::palettes::css::BLUE;
use bevy::light::NotShadowCaster;
use bevy::mesh::VertexAttributeValues;
use bevy_hanabi::{EffectAsset, EffectSpawner, ParticleEffect, SpawnerSettings};

const IMPACT_SEGMENTS: usize = 12;
const MAX_BRANCHES: usize = 3;
const PATH_VERTICES: usize = (IMPACT_SEGMENTS + 1) * 8;
const BOLT_WIDTH: f32 = 0.0018;
const BOLT_JITTER: f32 = 0.014;
const FLASH_RANGE: f32 = 0.1;

#[derive(Resource)]
pub(in super::super) struct TeslaEffectAssets {
    bolt_mat: Handle<StandardMaterial>,
    sparks: Handle<EffectAsset>,
    smoke: Handle<EffectAsset>,
}

impl FromWorld for TeslaEffectAssets {
    fn from_world(world: &mut World) -> Self {
        let bolt_mat = super::additive_material(world, LinearRgba::rgb(1.2, 2.5, 5.));
        let mut effects = world.resource_mut::<Assets<EffectAsset>>();
        let sparks = SphereFx {
            radius: 0.004,
            speed: 0.25,
            lifetime: 0.22,
            drag: 6.,
            acceleration: Vec3::NEG_Z * 0.5,
            ..default()
        }
        .build(
            "tesla_impact_sparks",
            128,
            SpawnerSettings::burst(12.0.into(), 0.04.into()).with_starts_active(false),
            &[
                (0., Vec4::new(0.6, 1.4, 3., 1.)),
                (0.4, Vec4::new(0.2, 0.5, 1.4, 0.7)),
                (1., Vec4::new(0.05, 0.1, 0.4, 0.)),
            ],
            &[(0., 0.004), (1., 0.001)],
        )
        .with_alpha_mode(bevy_hanabi::AlphaMode::Add);
        let smoke = SphereFx {
            radius: 0.008,
            speed: 0.03,
            velocity: Some(Vec3::Z * 0.05),
            lifetime: 0.5,
            drag: 1.5,
            ..default()
        }
        .build(
            "tesla_impact_smoke",
            128,
            SpawnerSettings::rate(20.0.into()).with_starts_active(false),
            &[
                (0., Vec4::new(0.5, 0.55, 0.65, 0.)),
                (0.1, Vec4::new(0.4, 0.45, 0.55, 0.45)),
                (1., Vec4::new(0.3, 0.33, 0.4, 0.)),
            ],
            &[(0., 0.006), (1., 0.03)],
        );
        Self {
            bolt_mat,
            sparks: effects.add(sparks),
            smoke: effects.add(smoke),
        }
    }
}

fn bolt_mesh() -> Mesh {
    let vert_count = PATH_VERTICES * (MAX_BRANCHES + 1);
    let edge_lin = Color::srgb(0.35, 0.65, 1.).to_linear();
    let edge = [edge_lin.red, edge_lin.green, edge_lin.blue, 0.22];
    let core = [2.5, 2.5, 2.5, 1.];
    let colors = [edge, core, core, edge].repeat(vert_count / 4);
    let mut indices = Vec::with_capacity((MAX_BRANCHES + 1) * IMPACT_SEGMENTS * 36);
    for path in 0..=MAX_BRANCHES {
        for seg in 0..IMPACT_SEGMENTS {
            let row = (path * PATH_VERTICES + seg * 8) as u16;
            for col in [0, 1, 2, 4, 5, 6] {
                let base = row + col;
                indices.extend([base, base + 8, base + 1, base + 1, base + 8, base + 9]);
            }
        }
    }
    super::colored_mesh(vec![[0.; 3]; vert_count], colors, indices)
}

#[derive(Component)]
pub(in super::super) struct TeslaBolt;

#[derive(Component)]
pub(in super::super) struct TeslaImpactSlot(usize);

fn hash01(x: f32) -> f32 {
    (x.sin() * 43_758.547).fract().abs()
}

pub(in super::super) fn attach(
    mut cmds: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    assets: Res<TeslaEffectAssets>,
    q_towers: Query<Entity, (With<TeslaTower>, Added<TowerReady>)>,
) {
    for tower_id in &q_towers {
        let bolt_mesh = meshes.add(bolt_mesh());
        cmds.spawn((
            ChildOf(tower_id),
            Name::new("Tesla Branched Bolt"),
            Mesh3d(bolt_mesh),
            MeshMaterial3d(assets.bolt_mat.clone()),
            Transform::from_xyz(0., 0., ELECTRODE_Z),
            Visibility::Hidden,
            NotShadowCaster,
            NoFrustumCulling,
            TeslaBolt,
        ))
        .with_children(|c| {
            for slot in 0..MAX_BRANCHES {
                for (name, effect) in [
                    ("Tesla Impact Sparks", &assets.sparks),
                    ("Tesla Impact Smoke", &assets.smoke),
                ] {
                    c.spawn((
                        Name::new(name),
                        ParticleEffect::new(effect.clone()),
                        TeslaImpactSlot(slot),
                    ));
                }
                c.spawn((
                    Name::new("Tesla Impact Flash"),
                    PointLight {
                        intensity: 0.,
                        color: BLUE.into(),
                        shadow_maps_enabled: false,
                        range: FLASH_RANGE,
                        ..default()
                    },
                    TeslaImpactSlot(slot),
                ));
            }
        });
    }
}

fn select_arc_targets(mut candidates: Vec<(Entity, Vec3)>, pulse: usize) -> Vec<Vec3> {
    if candidates.is_empty() {
        return Vec::new();
    }
    candidates.sort_unstable_by_key(|(id, _)| *id);
    let anchor_index = pulse % candidates.len();
    candidates.swap(0, anchor_index);
    if let Some(((_, anchor), others)) = candidates.split_first_mut() {
        others.sort_unstable_by(|(id_a, a), (id_b, b)| {
            a.distance_squared(*anchor)
                .total_cmp(&b.distance_squared(*anchor))
                .then_with(|| id_a.cmp(id_b))
        });
    }
    candidates.truncate(MAX_BRANCHES);
    candidates.into_iter().map(|(_, pos)| pos).collect()
}

fn write_bolt_path(positions: &mut [[f32; 3]], start: Vec3, end: Vec3, width: f32, seed: f32) {
    let delta = end - start;
    let dir = delta.try_normalize().unwrap_or(Vec3::Z);
    let side = dir.cross(Vec3::Z).try_normalize().unwrap_or(Vec3::X);
    let up = side.cross(dir);
    let jitter = BOLT_JITTER.min(delta.length() * 0.18);
    for (seg, strip) in positions.as_chunks_mut::<8>().0.iter_mut().enumerate() {
        let t = seg as f32 / IMPACT_SEGMENTS as f32;
        let envelope = (t * (1. - t) * 4.).sqrt();
        let jag_side = (hash01(t * 87.72 + seed) - 0.5) * jitter * envelope;
        let jag_up = (hash01(t * 47.64 + seed * 1.3) - 0.5) * jitter * envelope;
        let point = start + delta * t + side * jag_side + up * jag_up;
        let half = width * (1. - t * 0.45);
        for (row, axis) in strip.as_chunks_mut::<4>().0.iter_mut().zip([side, up]) {
            *row = [-1., -0.25, 0.25, 1.].map(|offset| (point + axis * half * offset).to_array());
        }
    }
}

fn update_bolt_positions(positions: &mut [[f32; 3]], targets: &[Vec3], seed: f32) {
    positions.fill([0.; 3]);
    let junction = match targets {
        [] => return,
        [point] => *point,
        _ => targets.iter().sum::<Vec3>() / targets.len() as f32 * 0.78,
    };
    let mut paths = positions.as_chunks_mut::<PATH_VERTICES>().0.iter_mut();
    if let Some(trunk) = paths.next() {
        write_bolt_path(trunk, Vec3::ZERO, junction, BOLT_WIDTH, seed);
    }
    if targets.len() > 1 {
        for (branch, &target) in paths.zip(targets) {
            write_bolt_path(branch, junction, target, BOLT_WIDTH * 0.55, seed + 17.);
        }
    }
}

pub(in super::super) fn update(
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut q_bolts: Query<
        (
            &Children,
            &ChildOf,
            &GlobalTransform,
            &Mesh3d,
            &mut Visibility,
        ),
        With<TeslaBolt>,
    >,
    q_towers: Query<&EnemiesWithinReach, (With<TeslaTower>, With<TowerReady>)>,
    q_targets: Query<&GlobalTransform, With<Enemy>>,
    mut impacts: Query<(
        &TeslaImpactSlot,
        &mut Transform,
        Option<&mut EffectSpawner>,
        Option<&mut PointLight>,
    )>,
) {
    let pulse = (time.elapsed().as_millis() / 120) as usize;
    let frame = (time.elapsed_secs() * 18.).floor();
    let intensity = ((time.elapsed_secs() * 48.).sin() + 1.) * 160.;
    for (children, tower, bolt_gtf, mesh_handle, mut vis) in &mut q_bolts {
        let world_to_bolt = bolt_gtf.affine().inverse();
        let candidates = q_towers
            .get(tower.parent())
            .into_iter()
            .flat_map(|reach| &reach.0)
            .filter_map(|&id| {
                let target = q_targets.get(id).ok()?;
                Some((id, world_to_bolt.transform_point3(target.translation())))
            })
            .collect();
        let targets = select_arc_targets(candidates, pulse);
        *vis = if !targets.is_empty() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Some(mut mesh) = meshes.get_mut(&mesh_handle.0)
            && let Ok(VertexAttributeValues::Float32x3(pos)) =
                mesh.try_attribute_mut(Mesh::ATTRIBUTE_POSITION)
        {
            update_bolt_positions(
                pos,
                &targets,
                frame + bolt_gtf.translation().length() * 137.,
            );
        }
        for &child in children {
            let Ok((slot, mut tf, spawner, light)) = impacts.get_mut(child) else {
                continue;
            };
            let point = targets.get(slot.0).copied();
            tf.translation = point.unwrap_or_default();
            if let Some(mut spawner) = spawner {
                spawner.active = point.is_some();
            }
            if let Some(mut light) = light {
                light.intensity = if point.is_some() { intensity } else { 0. };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::Indices;

    #[test]
    fn branches_share_a_late_junction_and_indices_stay_in_their_path() {
        let mut mesh = bolt_mesh();
        let Indices::U16(indices) = mesh.indices().unwrap() else {
            panic!("expected u16 indices");
        };
        for triangle in indices.as_chunks::<3>().0 {
            let path = usize::from(triangle.first().copied().unwrap()) / PATH_VERTICES;
            assert!(triangle.iter().all(|i| {
                usize::from(*i) < PATH_VERTICES * (MAX_BRANCHES + 1)
                    && usize::from(*i) / PATH_VERTICES == path
            }));
        }
        let VertexAttributeValues::Float32x3(positions) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION).unwrap()
        else {
            panic!("expected positions");
        };
        let targets = [-0.02, 0., 0.02].map(|y| Vec3::new(0.2, y, -0.1));
        update_bolt_positions(positions, &targets, 7.);
        let junction = Vec3::new(0.156, 0., -0.078);
        let center =
            |strip: &[[f32; 3]]| strip.iter().map(|p| Vec3::from_array(*p)).sum::<Vec3>() / 8.;
        let trunk = std::iter::once((Vec3::ZERO, junction));
        let branches = targets.map(|target| (junction, target));
        let paths = positions.as_chunks::<PATH_VERTICES>().0.iter();
        assert_eq!(paths.len(), MAX_BRANCHES + 1);
        for (path, (start, end)) in paths.zip(trunk.chain(branches)) {
            let mut rows = path.as_chunks::<8>().0.iter();
            assert!(center(rows.next().unwrap()).abs_diff_eq(start, 1e-6));
            assert!(center(rows.next_back().unwrap()).abs_diff_eq(end, 1e-6));
            assert!(path.iter().flatten().all(|v| v.is_finite()));
        }
        update_bolt_positions(positions, targets.first_chunk::<1>().unwrap(), 8.);
        let mut branches = positions.iter().skip(PATH_VERTICES);
        assert!(branches.all(|p| *p == [0.; 3]));
        update_bolt_positions(positions, &[], 9.);
        assert!(positions.iter().all(|p| *p == [0.; 3]));
    }

    #[test]
    fn discharge_visits_all_enemies_with_at_most_three_nearby_tips() {
        let mut world = World::new();
        let candidates: Vec<_> = (0_u16..7)
            .map(|i| (world.spawn_empty().id(), Vec3::X * f32::from(i)))
            .collect();
        let mut anchors = Vec::new();
        for pulse in 0..candidates.len() {
            let targets = select_arc_targets(candidates.clone(), pulse);
            let anchor = *targets.first().unwrap();
            anchors.push(anchor);
            let mut reversed = candidates.clone();
            reversed.reverse();
            assert_eq!(targets, select_arc_targets(reversed, pulse));
            assert_eq!(targets.len(), MAX_BRANCHES);
            assert!(targets.iter().all(|p| p.distance(anchor) <= 2.));
        }
        assert!(candidates.iter().all(|(_, pos)| anchors.contains(pos)));
        assert!(select_arc_targets(Vec::new(), 0).is_empty());
    }

    #[test]
    fn one_bolt_is_reused_deactivated_and_recreated_for_a_restored_tower() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Assets<Mesh>>()
            .insert_resource(TeslaEffectAssets {
                bolt_mat: default(),
                sparks: default(),
                smoke: default(),
            })
            .add_systems(Update, (attach, update).chain());
        let enemy = app
            .world_mut()
            .spawn((
                Enemy::new(1, crate::game::enemy::EnemyKind::Normal),
                GlobalTransform::from_translation(Vec3::new(0.1, 0., 0.05)),
            ))
            .id();
        let tower = app
            .world_mut()
            .spawn((
                TeslaTower,
                TowerReady,
                EnemiesWithinReach(std::iter::once(enemy).collect()),
            ))
            .id();
        app.update();
        let world = app.world_mut();
        let mut bolts = world.query_filtered::<Entity, With<TeslaBolt>>();
        let bolt = bolts.single(world).unwrap();
        assert_eq!(world.get::<Visibility>(bolt), Some(&Visibility::Inherited));
        world
            .get_mut::<EnemiesWithinReach>(tower)
            .unwrap()
            .0
            .clear();
        app.update();
        let world = app.world_mut();
        assert_eq!(world.get::<Visibility>(bolt), Some(&Visibility::Hidden));
        assert!(
            world
                .query::<&EffectSpawner>()
                .iter(world)
                .all(|s| !s.active)
        );
        assert_eq!(bolts.single(world).unwrap(), bolt);
        world.despawn(tower);
        assert!(world.get_entity(bolt).is_err());
        world.spawn((TeslaTower, TowerReady, EnemiesWithinReach::default()));
        app.update();
        assert!(bolts.single(app.world()).is_ok());
    }
}

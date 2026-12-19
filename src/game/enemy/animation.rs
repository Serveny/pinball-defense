use super::{Enemy, EnemyKind, FREEZE_TINT, fx::EnemyFxAssets, walk::walk_system};
use crate::game::{
    GameState, IngameTime,
    extra::{ActiveEffects, ExtraFieldKind},
};
use crate::prelude::*;
use bevy::animation::graph::AnimationNodeIndex;
use bevy::gltf::Gltf;
use bevy::world_serialization::WorldInstanceReady;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TURN_SMOOTHING: f32 = 0.1;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<EnemyModels>()
        .add_systems(
            Update,
            prepare_models.run_if(resource_exists::<PinballDefenseAssets>),
        )
        .add_systems(
            Update,
            (attach_models, update_motion, tint_models)
                .chain()
                .after(walk_system)
                .after(prepare_models)
                .run_if(in_state(GameState::Ingame)),
        );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Clip {
    Idle,
    Walk,
    WalkLeft,
    WalkRight,
    TurnLeft,
    TurnRight,
}

struct ModelConfig {
    clips: &'static [(Clip, &'static str)],
    scale: f32,
    orientation: Quat,
    walk_speed: f32,
}

impl EnemyKind {
    fn model(self) -> ModelConfig {
        let upright = Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2);
        match self {
            Self::Normal => ModelConfig {
                clips: &[
                    (Clip::Idle, "IC_Idle"),
                    (Clip::Walk, "IC_Walk"),
                    (Clip::WalkLeft, "IC_Walk_Left"),
                    (Clip::WalkRight, "IC_Walk_Right"),
                    (Clip::TurnLeft, "IC_Turn_Left"),
                    (Clip::TurnRight, "IC_Turn_Right"),
                ],
                scale: 1.2,
                orientation: upright,
                walk_speed: 0.036,
            },
            Self::Tank => ModelConfig {
                clips: &[(Clip::Idle, "BG_Idle"), (Clip::Walk, "BG_Walk")],
                scale: 1.8,
                orientation: upright,
                walk_speed: 0.0056,
            },
            Self::Speeder => ModelConfig {
                clips: &[(Clip::Walk, "SP_Roll")],
                scale: 1.4,
                orientation: Quat::from_rotation_z(PI),
                walk_speed: 0.026_39,
            },
        }
    }
}

struct ModelClip {
    kind: Clip,
    node: AnimationNodeIndex,
    duration: f32,
}

struct EnemyModel {
    scene: Handle<WorldAsset>,
    graph: Handle<AnimationGraph>,
    clips: Vec<ModelClip>,
    config: ModelConfig,
}

#[derive(Resource, Default)]
struct EnemyModels(HashMap<EnemyKind, EnemyModel>);

fn prepare_models(
    assets: Res<PinballDefenseAssets>,
    gltfs: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut models: ResMut<EnemyModels>,
) {
    for (kind, handle) in [
        (EnemyKind::Normal, &assets.normal_enemy),
        (EnemyKind::Tank, &assets.tank_enemy),
        (EnemyKind::Speeder, &assets.speeder_enemy),
    ] {
        if models.0.contains_key(&kind) {
            continue;
        }
        let Some(gltf) = gltfs.get(handle) else {
            continue;
        };
        if gltf.animations.iter().any(|h| !clips.contains(h)) {
            continue;
        }
        match build_model(gltf, &clips, &mut graphs, kind.model()) {
            Ok(model) => {
                models.0.insert(kind, model);
            }
            Err(reason) => error!("Cannot prepare {kind:?} enemy animations: {reason}"),
        }
    }
}

fn build_model(
    gltf: &Gltf,
    clips: &Assets<AnimationClip>,
    graphs: &mut Assets<AnimationGraph>,
    config: ModelConfig,
) -> Result<EnemyModel, String> {
    let scene = gltf
        .default_scene
        .as_ref()
        .or_else(|| gltf.scenes.first())
        .ok_or("model has no scene")?
        .clone();
    let mut graph = AnimationGraph::new();
    let mut nodes = Vec::new();
    for &(kind, name) in config.clips {
        let handle = gltf
            .named_animations
            .get(name)
            .ok_or_else(|| format!("missing clip {name}"))?;
        let duration = clips
            .get(handle)
            .ok_or_else(|| format!("clip {name} not loaded"))?
            .duration();
        if duration <= 0.0 {
            return Err(format!("clip {name} has no duration"));
        }
        nodes.push(ModelClip {
            kind,
            node: graph.add_clip(handle.clone(), 1.0, graph.root),
            duration,
        });
    }
    if !nodes.iter().any(|c| c.kind == Clip::Walk)
        || config.walk_speed <= 0.0
        || config.scale <= 0.0
    {
        return Err("a walk clip and positive reference speed/scale are required".into());
    }
    Ok(EnemyModel {
        scene,
        graph: graphs.add(graph),
        clips: nodes,
        config,
    })
}

#[derive(Component)]
struct ModelAttached;

#[derive(Component, Default)]
struct EnemyVisual {
    kind: EnemyKind,
    players: Vec<Entity>,
    previous_position: Vec3,
    heading: f32,
    phase: f32,
}

#[derive(Component)]
pub(super) struct OriginalColor(pub Color);

fn attach_models(
    mut cmds: Commands,
    models: Res<EnemyModels>,
    enemies: Query<(Entity, &Enemy, &Transform), Without<ModelAttached>>,
    effects: Res<EnemyFxAssets>,
) {
    for (owner, enemy, transform) in &enemies {
        let Some(model) = models.0.get(&enemy.kind) else {
            continue;
        };
        let direction = enemy.step.direction;
        let heading = direction.y.atan2(direction.x);
        cmds.entity(owner).insert(ModelAttached).with_children(|p| {
            p.spawn((
                Name::new("Enemy animated visual"),
                WorldAssetRoot(model.scene.clone()),
                Transform::from_xyz(0.0, 0.0, -0.044)
                    .with_scale(Vec3::splat(model.config.scale))
                    .with_rotation(Quat::from_rotation_z(heading) * model.config.orientation),
                EnemyVisual {
                    kind: enemy.kind,
                    previous_position: transform.translation,
                    heading,
                    ..default()
                },
            ))
            .with_child(effects.smoke(enemy.kind))
            .observe(on_model_ready);
        });
    }
}

fn on_model_ready(
    ready: On<WorldInstanceReady>,
    mut cmds: Commands,
    mut visuals: Query<(&ChildOf, &mut EnemyVisual)>,
    models: Res<EnemyModels>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mesh_materials: Query<&MeshMaterial3d<StandardMaterial>>,
) {
    let Ok((parent, mut visual)) = visuals.get_mut(ready.entity) else {
        return;
    };
    let Some(model) = models.0.get(&visual.kind) else {
        return;
    };
    visual.players.clear();
    let mut copies = HashMap::new();
    for entity in children.iter_descendants(ready.entity) {
        if let Ok(mut player) = players.get_mut(entity) {
            for clip in &model.clips {
                player
                    .play(clip.node)
                    .repeat()
                    .pause()
                    .set_weight(if clip.kind == Clip::Walk { 1.0 } else { 0.0 });
            }
            cmds.entity(entity)
                .insert(AnimationGraphHandle(model.graph.clone()));
            visual.players.push(entity);
        }
        if let Ok(handle) = mesh_materials.get(entity) {
            let copy = copies.entry(handle.0.id()).or_insert_with(|| {
                materials.get(&handle.0).cloned().map(|material| {
                    let color = material.base_color;
                    (materials.add(material), color)
                })
            });
            if let Some((copy, color)) = copy {
                cmds.entity(entity)
                    .insert((MeshMaterial3d(copy.clone()), OriginalColor(*color)));
            }
        }
    }
    cmds.entity(parent.parent())
        .remove::<(Mesh3d, MeshMaterial3d<StandardMaterial>, OriginalColor)>();
}

fn signed_angle(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

fn motion(previous: Vec3, current: Vec3, heading: f32, dt: f32) -> (f32, f32, f32) {
    let delta = (current - previous).truncate();
    if dt <= 0.0 || delta.length_squared() < 1e-12 {
        return (0.0, heading, 0.0);
    }
    let blend = 1.0 - (-dt / TURN_SMOOTHING).exp();
    let turn = (signed_angle(delta.y.atan2(delta.x) - heading) * blend).clamp(-8.0 * dt, 8.0 * dt);
    (delta.length() / dt, signed_angle(heading + turn), turn / dt)
}

fn update_motion(
    time: Res<Time>,
    models: Res<EnemyModels>,
    enemies: Query<&Transform, With<Enemy>>,
    mut visuals: Query<(&ChildOf, &mut EnemyVisual, &mut Transform), Without<Enemy>>,
    mut players: Query<&mut AnimationPlayer>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    let blend = 1.0 - (-dt / 0.08).exp();
    for (parent, mut visual, mut transform) in &mut visuals {
        let Ok(actor) = enemies.get(parent.parent()) else {
            continue;
        };
        let Some(model) = models.0.get(&visual.kind) else {
            continue;
        };
        let (speed, heading, yaw) = motion(
            visual.previous_position,
            actor.translation,
            visual.heading,
            dt,
        );
        visual.previous_position = actor.translation;
        visual.heading = heading;
        transform.rotation = Quat::from_rotation_z(heading) * model.config.orientation;
        let (rate, weights) = model.animation(speed, yaw);
        visual.phase = (visual.phase + dt * rate).fract();
        for &id in &visual.players {
            let Ok(mut player) = players.get_mut(id) else {
                continue;
            };
            for clip in &model.clips {
                let active = player.play(clip.node);
                let target = weight(&weights, clip.kind);
                let weight = active.weight() + (target - active.weight()) * blend;
                active
                    .set_weight(weight)
                    .seek_to(visual.phase * clip.duration);
            }
        }
    }
}

fn weight(weights: &[(Clip, f32)], kind: Clip) -> f32 {
    weights
        .iter()
        .find(|(clip, _)| *clip == kind)
        .map_or(0., |(_, value)| *value)
}

impl EnemyModel {
    fn animation(&self, speed: f32, yaw: f32) -> (f32, [(Clip, f32); 2]) {
        use Clip::*;
        let clip = |kind| self.clips.iter().find(|c| c.kind == kind);
        let (turn, curve) = if yaw >= 0. {
            (TurnLeft, WalkLeft)
        } else {
            (TurnRight, WalkRight)
        };
        let (kind, rate) = if speed >= 1e-4 {
            (Walk, speed / (self.config.walk_speed * self.config.scale))
        } else if yaw.abs() > 0.01 {
            (turn, yaw.abs())
        } else {
            (Idle, 1.)
        };
        let Some(primary) = clip(kind) else {
            let fallback = if clip(Idle).is_some() { Idle } else { Walk };
            return (0., [(fallback, 1.), (curve, 0.)]);
        };
        let amount = if kind == Walk && clip(curve).is_some() {
            (yaw.abs() / (0.5 * rate)).clamp(0., 1.)
        } else {
            0.
        };
        (
            rate / primary.duration,
            [(kind, 1. - amount), (curve, amount)],
        )
    }
}

fn tint_models(
    effects: Res<ActiveEffects>,
    ig_time: Res<IngameTime>,
    originals: Query<(&MeshMaterial3d<StandardMaterial>, &OriginalColor)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let frozen = effects.is_active(**ig_time, ExtraFieldKind::SlowDown);
    for (handle, color) in &originals {
        let target = if frozen { FREEZE_TINT } else { color.0 };
        if materials
            .get(&handle.0)
            .is_some_and(|mat| mat.base_color != target)
            && let Some(mut mat) = materials.get_mut(&handle.0)
        {
            mat.base_color = target;
        }
    }
}

#[cfg(test)]
mod tests;

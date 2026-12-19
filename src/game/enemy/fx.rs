use super::EnemyKind;
use crate::game::particles::SphereFx;
use crate::prelude::*;
use bevy_hanabi::{EffectAsset, ParticleEffect, SpawnerSettings};

const DESPAWN_SECS: f32 = 1.5;

#[derive(Resource)]
pub(in crate::game) struct EnemyFxAssets {
    smoke: Handle<EffectAsset>,
    normal: Handle<EffectAsset>,
    tank: Handle<EffectAsset>,
    speeder_burst: Handle<EffectAsset>,
    speeder_trail: Handle<EffectAsset>,
}

impl FromWorld for EnemyFxAssets {
    fn from_world(world: &mut World) -> Self {
        let mut effects = world.resource_mut::<Assets<EffectAsset>>();
        Self {
            smoke: effects.add(smoke_asset()),
            normal: effects.add(burst_asset("enemy_explosion", 32., 0.12, 0.35)),
            tank: effects.add(burst_asset("tank_explosion", 96., 0.22, 0.6)),
            speeder_burst: effects.add(burst_asset("speeder_explosion", 24., 0.1, 0.3)),
            speeder_trail: effects.add(trail_asset()),
        }
    }
}

fn smoke_asset() -> EffectAsset {
    SphereFx {
        radius: 0.006,
        speed: 0.012,
        velocity: Some(Vec3::Z * 0.06),
        lifetime: 0.7,
        acceleration: Vec3::Z * 0.05,
        drag: 0.8,
        ..default()
    }
    .build(
        "enemy_smoke",
        64,
        SpawnerSettings::rate(7.0.into()),
        &[
            (0., Vec4::new(0.4, 0.38, 0.36, 0.)),
            (0.15, Vec4::new(0.4, 0.38, 0.36, 0.35)),
            (1., Vec4::new(0.35, 0.33, 0.31, 0.)),
        ],
        &[(0., 0.012), (1., 0.045)],
    )
}

impl EnemyFxAssets {
    pub fn smoke(&self, kind: EnemyKind) -> impl Bundle + use<> {
        let offset = match kind {
            EnemyKind::Normal => Vec3::new(0.012, 0.052, 0.),
            EnemyKind::Tank => Vec3::new(-0.0134, 0.0694, 0.0023),
            EnemyKind::Speeder => Vec3::new(-0.0154, -0.0054, 0.0368),
        };
        (
            Name::new("Enemy Smoke"),
            ParticleEffect::new(self.smoke.clone()),
            Transform::from_translation(offset),
        )
    }
}

fn burst_asset(name: &str, count: f32, radius: f32, speed: f32) -> EffectAsset {
    SphereFx {
        radius: 0.01,
        speed,
        lifetime: 0.6,
        drag: 1.5,
        drag_first: true,
        acceleration: Vec3::Z * 0.05,
        ..default()
    }
    .build(
        name,
        256,
        SpawnerSettings::once(count.into()),
        &[
            (0., Vec4::new(10., 6., 1.5, 1.)),
            (0.2, Vec4::new(5., 1.8, 0.4, 0.9)),
            (0.6, Vec4::new(0.35, 0.33, 0.31, 0.5)),
            (1., Vec4::new(0.3, 0.28, 0.26, 0.)),
        ],
        &[(0., radius * 0.3), (0.15, radius), (1., radius * 0.4)],
    )
}

const TRAIL_LIFETIME: f32 = 0.4;

fn trail_asset() -> EffectAsset {
    SphereFx {
        radius: 0.004,
        speed: 0.01,
        lifetime: TRAIL_LIFETIME,
        drag: 1.,
        ..default()
    }
    .build(
        "speeder_trail",
        64,
        SpawnerSettings::rate(40.0.into()),
        &[
            (0., Vec4::new(0.9, 0.5, 0.1, 0.8)),
            (0.3, Vec4::new(0.6, 0.25, 0.05, 0.6)),
            (1., Vec4::new(0.2, 0.18, 0.16, 0.)),
        ],
        &[(0., 0.015), (1., 0.03)],
    )
}

#[derive(Component)]
pub(super) struct ExplosionFx(Timer);

pub(super) fn spawn_explosion(
    cmds: &mut Commands,
    assets: &EnemyFxAssets,
    pos: Vec3,
    kind: EnemyKind,
) {
    let mut spawn = |name, handle: &Handle<EffectAsset>, seconds| {
        cmds.spawn((
            Name::new(name),
            ParticleEffect::new(handle.clone()),
            Transform::from_translation(pos),
            ExplosionFx(Timer::from_seconds(seconds, TimerMode::Once)),
        ));
    };
    let burst = match kind {
        EnemyKind::Normal => &assets.normal,
        EnemyKind::Tank => &assets.tank,
        EnemyKind::Speeder => &assets.speeder_burst,
    };
    spawn("Enemy Explosion", burst, DESPAWN_SECS);
    if kind == EnemyKind::Speeder {
        spawn("Speeder Trail", &assets.speeder_trail, TRAIL_LIFETIME + 0.2);
    }
}

pub(super) fn despawn_explosion_system(
    mut cmds: Commands,
    time: Res<Time>,
    mut q_fx: Query<(Entity, &mut ExplosionFx)>,
) {
    for (fx_id, mut fx) in q_fx.iter_mut() {
        if fx.0.tick(time.delta()).is_finished() {
            cmds.entity(fx_id).try_despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_asset_generates_shader() {
        assert!(bevy_hanabi::EffectShaderSources::generate(&smoke_asset(), None, 0).is_ok());
    }

    #[test]
    fn explosion_assets_generate_shader() {
        for asset in [burst_asset("t", 32., 0.12, 0.35), trail_asset()] {
            assert!(bevy_hanabi::EffectShaderSources::generate(&asset, None, 0).is_ok());
        }
    }
}

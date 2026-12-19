use super::{ActiveEffects, ExtraFieldKind};
use crate::game::IngameTime;
use crate::game::ball::PinBall;
use crate::game::enemy::Enemy;
use crate::game::particles::SphereFx;
use crate::prelude::*;
use bevy::math::{Vec3, Vec4};
use bevy_hanabi::{
    AlphaMode, Attribute, ColorOverLifetimeModifier, ConformToSphereModifier, EffectAsset,
    EffectSpawner, Gradient, LinearDragModifier, Module, ParticleEffect, RoundModifier,
    SetAttributeModifier, SetPositionSphereModifier, ShapeDimension, SimulationSpace,
    SizeOverLifetimeModifier, SpawnerSettings, TangentAccelModifier,
};

const RED_TRAIL: Vec4 = Vec4::new(3., 0.3, 0.2, 1.);
const ORANGE_TRAIL: Vec4 = Vec4::new(3., 1.3, 0.2, 1.);

#[derive(Resource)]
pub(super) struct ExtraFxAssets {
    insta_trail: Handle<EffectAsset>,
    double_upgrade_points_trail: Handle<EffectAsset>,
    snow: Handle<EffectAsset>,
}

impl FromWorld for ExtraFxAssets {
    fn from_world(world: &mut World) -> Self {
        let mut effects = world.resource_mut::<Assets<EffectAsset>>();
        Self {
            insta_trail: effects.add(trail_asset("ball_insta_kill_trail", RED_TRAIL)),
            double_upgrade_points_trail: effects.add(trail_asset(
                "ball_double_upgrade_points_trail",
                ORANGE_TRAIL,
            )),
            snow: effects.add(snow_asset()),
        }
    }
}

fn trail_asset(name: &str, base: Vec4) -> EffectAsset {
    SphereFx {
        radius: 0.008,
        speed: 0.02,
        lifetime: 0.35,
        drag: 2.,
        ..default()
    }
    .build(
        name,
        256,
        SpawnerSettings::rate(200.0.into()).with_starts_active(false),
        &[
            (0., base),
            (0.5, base * Vec4::new(0.6, 0.6, 0.6, 0.7)),
            (1., Vec4::ZERO),
        ],
        &[(0., 0.022), (1., 0.004)],
    )
    .with_alpha_mode(AlphaMode::Add)
}

fn snow_asset() -> EffectAsset {
    let mut module = Module::default();
    let center = module.lit(Vec3::Z * 0.04);
    let radius = module.lit(0.045);
    let age = module.lit(0.);
    let lifetime = module.lit(0.8);
    let drag = module.lit(1.2);
    let round = RoundModifier::ellipse(&mut module);

    let mut color = Gradient::new();
    color.add_key(0., Vec4::new(0.7, 0.85, 1., 0.));
    color.add_key(0.2, Vec4::new(0.8, 0.95, 1.2, 0.6));
    color.add_key(1., Vec4::new(0.6, 0.8, 1., 0.));

    let mut size = Gradient::new();
    size.add_key(0., Vec3::splat(0.004));
    size.add_key(1., Vec3::splat(0.008));

    let z_axis = module.lit(Vec3::Z);
    let tang_accel = module.lit(0.2);
    let conf_infl = module.lit(0.1);
    let conf_att = module.lit(0.5);
    let conf_max = module.lit(0.5);

    EffectAsset::new(
        256,
        SpawnerSettings::rate(80.0.into()).with_starts_active(false),
        module,
    )
    .with_name("freeze_snow")
    .with_simulation_space(SimulationSpace::Local)
    .with_alpha_mode(AlphaMode::Blend)
    .init(SetPositionSphereModifier {
        center,
        radius,
        dimension: ShapeDimension::Surface,
    })
    .init(SetAttributeModifier::new(Attribute::AGE, age))
    .init(SetAttributeModifier::new(Attribute::LIFETIME, lifetime))
    .update(TangentAccelModifier::new(center, z_axis, tang_accel))
    .update(ConformToSphereModifier::new(
        center, radius, conf_infl, conf_att, conf_max,
    ))
    .update(LinearDragModifier::new(drag))
    .render(round)
    .render(ColorOverLifetimeModifier::new(color))
    .render(SizeOverLifetimeModifier {
        gradient: size,
        screen_space_size: false,
    })
}

#[derive(Component)]
pub(super) struct EffectKind(ExtraFieldKind);

pub(super) fn spawn_effects_system(
    assets: Res<ExtraFxAssets>,
    mut cmds: Commands,
    actors: Query<(Entity, Has<PinBall>), Or<(Added<PinBall>, Added<Enemy>)>>,
) {
    use ExtraFieldKind::*;
    for (actor, ball) in &actors {
        let mut spawn = |name, handle: &Handle<EffectAsset>, kind| {
            cmds.spawn((
                ChildOf(actor),
                Name::new(name),
                ParticleEffect::new(handle.clone()),
                EffectKind(kind),
                Transform::default(),
            ));
        };
        if ball {
            spawn("InstaKill Trail", &assets.insta_trail, InstaKill);
            spawn(
                "Double Upgrade Points Trail",
                &assets.double_upgrade_points_trail,
                DoubleUpgradePoints,
            );
        } else {
            spawn("Freeze Snow", &assets.snow, SlowDown);
        }
    }
}

pub(super) fn toggle_fx_system(
    effects: Res<ActiveEffects>,
    ig_time: Res<IngameTime>,
    mut spawners: Query<(&mut EffectSpawner, &EffectKind)>,
) {
    let now = **ig_time;
    let insta = effects.is_active(now, ExtraFieldKind::InstaKill);
    for (mut spawner, kind) in &mut spawners {
        let active = effects.is_active(now, kind.0)
            && !(insta && kind.0 == ExtraFieldKind::DoubleUpgradePoints);
        if spawner.active != active {
            spawner.active = active;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particle_assets_generate_shaders() {
        let asset1 = trail_asset("test", Vec4::new(1., 0., 0., 1.));
        let asset2 = snow_asset();

        assert!(bevy_hanabi::EffectShaderSources::generate(&asset1, None, 0).is_ok());
        assert!(bevy_hanabi::EffectShaderSources::generate(&asset2, None, 0).is_ok());
    }
}

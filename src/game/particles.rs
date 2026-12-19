use bevy::math::{Vec3, Vec4};
use bevy_hanabi::Gradient;
use bevy_hanabi::prelude::*;

#[derive(Default)]
pub(super) struct SphereFx {
    pub radius: f32,
    pub speed: f32,
    pub velocity_origin: Vec3,
    pub velocity: Option<Vec3>,
    pub acceleration: Vec3,
    pub drag: f32,
    pub drag_first: bool,
    pub lifetime: f32,
}

impl SphereFx {
    pub fn build(
        self,
        name: &str,
        capacity: u32,
        spawner: SpawnerSettings,
        colors: &[(f32, Vec4)],
        sizes: &[(f32, f32)],
    ) -> EffectAsset {
        let mut module = Module::default();
        let position = SetPositionSphereModifier {
            center: module.lit(Vec3::ZERO),
            radius: module.lit(self.radius),
            dimension: ShapeDimension::Volume,
        };
        let spread = SetVelocitySphereModifier {
            center: module.lit(self.velocity_origin),
            speed: module.lit(self.speed),
        };
        let velocity = self.velocity.map(|v| module.lit(v));
        let age = module.lit(0.);
        let lifetime = module.lit(self.lifetime);
        let drag = module.lit(self.drag);
        let accel = AccelModifier::constant(&mut module, self.acceleration);
        let round = RoundModifier::ellipse(&mut module);
        let mut effect = EffectAsset::new(capacity, spawner, module)
            .with_name(name)
            .with_simulation_space(SimulationSpace::Global)
            .with_alpha_mode(AlphaMode::Blend)
            .init(position)
            .init(spread);
        if let Some(velocity) = velocity {
            effect = effect.init(SetAttributeModifier::new(Attribute::VELOCITY, velocity));
        }
        effect = effect
            .init(SetAttributeModifier::new(Attribute::AGE, age))
            .init(SetAttributeModifier::new(Attribute::LIFETIME, lifetime));
        if self.drag_first {
            effect = effect.update(LinearDragModifier::new(drag));
        }
        if self.acceleration != Vec3::ZERO {
            effect = effect.update(accel);
        }
        if !self.drag_first {
            effect = effect.update(LinearDragModifier::new(drag));
        }
        effect
            .render(round)
            .render(ColorOverLifetimeModifier::new(Gradient::from_keys(
                colors.iter().copied(),
            )))
            .render(SizeOverLifetimeModifier {
                gradient: Gradient::from_keys(
                    sizes.iter().map(|&(t, size)| (t, Vec3::splat(size))),
                ),
                screen_space_size: false,
            })
    }
}

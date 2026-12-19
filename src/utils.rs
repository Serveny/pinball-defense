use crate::prelude::*;
use bevy::ecs::entity::{EntityMapper, MapEntities};
use bevy::ecs::reflect::ReflectMapEntities;

#[derive(Component, Clone, Deref, DerefMut, Reflect)]
#[reflect(Component, MapEntities)]
pub struct RelEntity(#[entities] pub Entity);

impl Default for RelEntity {
    fn default() -> Self {
        RelEntity(Entity::PLACEHOLDER)
    }
}

impl MapEntities for RelEntity {
    fn map_entities<M: EntityMapper>(&mut self, mapper: &mut M) {
        self.0 = mapper.get_mapped(self.0);
    }
}

pub struct GameColor;

impl GameColor {
    pub const WHITE: Color = Color::srgb(1., 254. / 255., 236. / 255.);
    pub const GRAY: Color = Color::srgb(65. / 255., 69. / 255., 72. / 255.);
    pub const GOLD: Color = Color::srgb(188. / 255., 148. / 255., 87. / 255.);
    pub const BACKGROUND: Color = Color::srgba(23. / 255., 24. / 255., 26. / 255., 120. / 255.);
}

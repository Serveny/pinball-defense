use super::audio::SoundEvent;
use super::ball::CollisionWithBallEvent;
use super::extra::field_sensor;
use super::level::LevelHub;
use super::tower::TowerType;
use super::world::QueryWorld;
use super::{GameState, events_active};
use crate::prelude::*;

pub fn plugin(app: &mut App) {
    app.register_type::<TowerUnlocks>()
        .add_message::<TowerUnlockedEvent>()
        .add_systems(OnEnter(GameState::Init), |mut cmds: Commands| {
            cmds.insert_resource(TowerUnlocks::default());
        })
        .add_systems(
            Update,
            (spawn_fields_system, on_field_hit_system).run_if(events_active),
        );
}

#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct TowerUnlocks {
    tesla: bool,
    microwave: bool,
}

#[derive(Message)]
pub struct TowerUnlockedEvent(pub TowerType, pub Vec3);

impl TowerUnlocks {
    pub fn available(&self) -> impl Iterator<Item = TowerType> {
        [
            Some(TowerType::Gun),
            self.tesla.then_some(TowerType::Tesla),
            self.microwave.then_some(TowerType::Microwave),
        ]
        .into_iter()
        .flatten()
    }

    fn is_unlocked(&self, kind: TowerType) -> bool {
        self.available().any(|available| available == kind)
    }

    fn unlock(&mut self, kind: TowerType) -> bool {
        let unlocked = match kind {
            TowerType::Gun => return false,
            TowerType::Tesla => &mut self.tesla,
            TowerType::Microwave => &mut self.microwave,
        };
        !std::mem::replace(unlocked, true)
    }
}

#[derive(Component)]
struct UnlockField(TowerType);

fn spawn_fields_system(
    mut cmds: Commands,
    mut mats: ResMut<Assets<StandardMaterial>>,
    assets: Res<PinballDefenseGltfAssets>,
    textures: Res<PinballDefenseAssets>,
    level: Res<LevelHub>,
    unlocks: Res<TowerUnlocks>,
    q_fields: Query<&UnlockField>,
    q_world: QueryWorld,
) {
    if !level.is_changed() && !unlocks.is_changed() && !q_fields.is_empty() {
        return;
    }
    let Ok(world) = q_world.single() else { return };
    let fields = [
        (
            TowerType::Tesla,
            2,
            -0.35,
            Color::srgb_u8(35, 190, 245),
            &textures.tesla_unlock_icon,
        ),
        (
            TowerType::Microwave,
            3,
            -0.2,
            Color::srgb_u8(245, 110, 90),
            &textures.microwave_unlock_icon,
        ),
    ];
    for (kind, required_level, y, color, texture) in fields {
        if level.level() < required_level
            || unlocks.is_unlocked(kind)
            || q_fields.iter().any(|field| field.0 == kind)
        {
            continue;
        }
        cmds.spawn((
            ChildOf(world),
            Name::new("Tower Unlock Field"),
            UnlockField(kind),
            Transform::from_xyz(0.1, y, -0.048),
            Mesh3d(assets.extra_field_ring.clone()),
            MeshMaterial3d(mats.add(StandardMaterial {
                base_color: color,
                emissive: color.to_linear() * 4.,
                ..default()
            })),
            field_sensor(),
        ))
        .with_child((
            Mesh3d(assets.extra_field.clone()),
            MeshMaterial3d(mats.add(StandardMaterial {
                base_color_texture: Some(texture.clone()),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            })),
            Transform::from_xyz(0., 0., 0.009),
        ));
    }
}

fn on_field_hit_system(
    mut cmds: Commands,
    mut hits: MessageReader<CollisionWithBallEvent>,
    q_fields: Query<(&UnlockField, &Transform)>,
    mut unlocks: ResMut<TowerUnlocks>,
    mut events: MessageWriter<TowerUnlockedEvent>,
    mut sounds: MessageWriter<SoundEvent>,
) {
    for CollisionWithBallEvent(_, id) in hits.read() {
        if let Ok((field, transform)) = q_fields.get(*id) {
            if unlocks.unlock(field.0) {
                events.write(TowerUnlockedEvent(field.0, transform.translation));
                sounds.write(SoundEvent::PbMenuActive);
            }
            cmds.entity(*id).try_despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_hit_unlocks_once_and_removes_field() {
        let mut app = App::new();
        app.add_message::<CollisionWithBallEvent>()
            .add_message::<TowerUnlockedEvent>()
            .add_message::<SoundEvent>()
            .insert_resource(TowerUnlocks::default())
            .add_systems(Update, on_field_hit_system);
        let field = app
            .world_mut()
            .spawn((UnlockField(TowerType::Tesla), Transform::default()))
            .id();
        let ball = app.world_mut().spawn_empty().id();
        app.world_mut()
            .write_message(CollisionWithBallEvent(ball, field));
        app.update();
        assert!(app.world().resource::<TowerUnlocks>().tesla);
        assert!(!app.world().resource::<TowerUnlocks>().microwave);
        assert!(app.world().get_entity(field).is_err());
    }
}

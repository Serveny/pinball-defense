use super::GameState;
use super::health::{Health, HealthRecovery};
use super::world::QueryWorld;
use crate::prelude::*;
use moonshine_save::prelude::Save;

pub fn plugin(app: &mut App) {
    app.register_type::<LifeBar>().add_systems(
        Update,
        (reattach_life_bar_system, game_over).run_if(in_state(GameState::Ingame)),
    );
}

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Save)]
pub struct LifeBar;

pub fn spawn_life_bar(spawner: &mut ChildSpawnerCommands, trans: Transform) {
    spawner.spawn((
        Name::new("Life Bar"),
        trans,
        LifeBar,
        Health::new(100.),
        HealthRecovery::new(4., 6.),
        Visibility::Inherited,
    ));
}

fn reattach_life_bar_system(
    mut cmds: Commands,
    assets: Res<PinballDefenseGltfAssets>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    q_world: QueryWorld,
    q_life_bars: Query<(Entity, &Health), (With<LifeBar>, Without<Children>)>,
) {
    let Ok(world) = q_world.single() else { return };
    for (life_bar_id, health) in q_life_bars.iter() {
        cmds.entity(life_bar_id)
            .insert(ChildOf(world))
            .with_children(|spawner| {
                super::progress::spawn(
                    spawner,
                    &assets,
                    &mut mats,
                    life_bar_id,
                    Transform::default(),
                    super::progress::PLAYER_HEALTH_COLOR,
                    health.fraction(),
                );
            });
    }
}

fn game_over(
    health: Single<Ref<Health>, With<LifeBar>>,
    time: Res<Time>,
    mut remaining: Local<f32>,
    mut state: ResMut<NextState<GameState>>,
) {
    if !health.is_empty() {
        return;
    }
    if health.is_changed() {
        *remaining = 2.;
    }
    *remaining -= time.delta_secs();
    if *remaining <= 0. {
        state.set(GameState::GameOver);
    }
}

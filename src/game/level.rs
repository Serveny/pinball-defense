use super::{
    GameState, events_active,
    light::{FlashLight, LevelUpLamp},
    wave::{Wave, WaveStartedEvent},
};
use crate::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_message::<PointsEvent>()
        .add_message::<LevelUpEvent>()
        .register_type::<PointHub>()
        .register_type::<LevelHub>()
        .add_systems(OnEnter(GameState::Init), init_resources)
        .add_systems(
            Update,
            (level_up_system, level_up_animation_system).run_if(in_state(GameState::Ingame)),
        )
        .add_systems(Update, on_add_points_system.run_if(events_active));
}

fn init_resources(mut cmds: Commands) {
    cmds.insert_resource(PointHub::default());
    cmds.insert_resource(LevelHub::default());
}

#[derive(Clone, Copy)]
#[repr(u32)]
pub enum PointsKind {
    EnemyDied = 85,
    TowerUpgrade = 500,
    TowerBuild = 1000,
}

#[derive(Message, Clone, Copy)]
pub struct PointsEvent {
    pub points: Points,
    pub pos: Vec3,
}

impl PointsEvent {
    pub fn new(kind: PointsKind, pos: Vec3) -> Self {
        Self {
            points: kind as Points,
            pos,
        }
    }

    pub fn with_points(points: Points, pos: Vec3) -> Self {
        Self { points, pos }
    }
}

fn on_add_points_system(mut evr: MessageReader<PointsEvent>, mut points: ResMut<PointHub>) {
    for ev in evr.read() {
        points.0 += ev.points;
    }
}

pub type Points = u32;
pub type Level = u32;

#[derive(Component, Clone, Copy)]
pub struct BallCollisionPoints(pub Points);

#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct PointHub(pub Points);

#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct LevelHub {
    level: Level,
}

impl LevelHub {
    pub fn foundation_hit_progress(&self) -> f32 {
        1. / (self.level as f32 * 3.)
    }

    pub fn level(&self) -> Level {
        self.level
    }
}

#[derive(Message, Clone, Copy)]
pub struct LevelUpEvent(pub Level);

fn level_up_system(
    mut lvl_up_ev: MessageWriter<LevelUpEvent>,
    mut level: ResMut<LevelHub>,
    wave: Res<Wave>,
) {
    let new_level = Level::try_from(wave.number()).unwrap_or(Level::MAX);
    if level.level != new_level {
        level.level = new_level;
        lvl_up_ev.write(LevelUpEvent(new_level));
        log!("🥳 Level up: {new_level}!");
    }
}

#[derive(Component)]
struct LevelUpAnimation(Timer);

fn level_up_animation_system(
    mut cmds: Commands,
    mut lamps: Query<(Entity, &mut Visibility, Option<&mut LevelUpAnimation>), With<LevelUpLamp>>,
    mut waves: MessageReader<WaveStartedEvent>,
    time: Res<Time>,
) {
    let Ok((id, mut visibility, animation)) = lamps.single_mut() else {
        return;
    };
    if waves.read().count() > 0 {
        *visibility = Visibility::Inherited;
        cmds.entity(id).insert((
            FlashLight,
            LevelUpAnimation(Timer::from_seconds(4., TimerMode::Once)),
        ));
    } else if let Some(mut animation) = animation {
        if animation.0.is_finished() {
            *visibility = Visibility::Hidden;
            cmds.entity(id).remove::<(FlashLight, LevelUpAnimation)>();
        } else {
            animation.0.tick(time.delta());
        }
    }
}

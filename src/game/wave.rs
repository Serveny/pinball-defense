use super::GameState;
use super::IngameTime;
use super::ball_starter::BallStarterFireEndEvent;
use super::cfg::CONFIG;
use super::enemy::{Enemy, EnemyKind, SpawnEnemyEvent};
use crate::prelude::*;
use moonshine_save::load::Loaded;
use rand::RngExt;

pub fn plugin(app: &mut App) {
    app.add_message::<WaveStartedEvent>()
        .register_type::<Wave>()
        .add_observer(on_loaded_sync_wave)
        .add_systems(OnEnter(GameState::Init), init_resources)
        .add_systems(Update, wave_system.run_if(in_state(GameState::Ingame)));
}

#[derive(Message, Clone, Copy)]
pub struct WaveStartedEvent {
    pub number: usize,
    pub kind: EnemyKind,
}

fn init_resources(mut cmds: Commands) {
    cmds.insert_resource(Wave {
        time_between_enemies: 1.,
        special_cooldown: SPECIAL_COOLDOWN,
        ..default()
    });
}

#[derive(Resource, Reflect, Default)]
#[reflect(Resource)]
pub struct Wave {
    number: usize,
    enemies_count: usize,
    next_enemy_spawn_time: f32,
    time_between_enemies: f32,
    started: bool,
    kind: EnemyKind,
    special_cooldown: usize,
    announce_pending: bool,
}

impl Wave {
    pub fn number(&self) -> usize {
        self.number
    }

    fn prepare_next_wave(&mut self, now: f32) {
        self.number += 1;
        self.kind = decide_wave_kind(self.number, self.special_cooldown, &mut rand::rng());
        self.special_cooldown = if self.kind == EnemyKind::Normal {
            self.special_cooldown + 1
        } else {
            0
        };
        self.enemies_count = enemies_per_wave(self.number);
        if self.kind == EnemyKind::Tank {
            self.enemies_count /= CONFIG.tank_wave_enemy_divisor;
        }
        self.time_between_enemies = CONFIG
            .enemy_interval_decay_per_wave
            .powi(self.number as i32)
            .max(0.3);
        self.schedule_wave(now);
    }

    fn schedule_wave(&mut self, now: f32) {
        if self.number > 0 {
            self.started = true;
            self.announce_pending = self.enemies_count > 0;
            self.next_enemy_spawn_time = now + TIME_BETWEEN_WAVES;
        }
    }
}

const SPECIAL_COOLDOWN: usize = 10;
const SPECIAL_UNLOCK: usize = 10;
const TIME_BETWEEN_WAVES: f32 = 4.;

fn decide_wave_kind(number: usize, cooldown: usize, rng: &mut impl RngExt) -> EnemyKind {
    if number < SPECIAL_UNLOCK || cooldown < SPECIAL_COOLDOWN || !rng.random_bool(0.25) {
        EnemyKind::Normal
    } else if rng.random_bool(0.5) {
        EnemyKind::Speeder
    } else {
        EnemyKind::Tank
    }
}

fn spawn_kind(wave_kind: EnemyKind, number: usize) -> EnemyKind {
    if wave_kind != EnemyKind::Normal || number < SPECIAL_UNLOCK {
        return wave_kind;
    }
    let mut rng = rand::rng();
    if rng.random_bool(0.05) {
        EnemyKind::Speeder
    } else if rng.random_bool(0.2) {
        EnemyKind::Tank
    } else {
        EnemyKind::Normal
    }
}

fn enemies_per_wave(wave: usize) -> usize {
    (wave as f32).powf(CONFIG.enemies_per_wave_exponent) as usize
}

fn on_loaded_sync_wave(_: On<Loaded>, mut wave: ResMut<Wave>, ig_timer: Res<IngameTime>) {
    wave.schedule_wave(**ig_timer);
}

fn wave_system(
    mut wave: ResMut<Wave>,
    mut launches: MessageReader<BallStarterFireEndEvent>,
    mut spawn: MessageWriter<SpawnEnemyEvent>,
    mut announce: MessageWriter<WaveStartedEvent>,
    ig_timer: Res<IngameTime>,
    enemies: Query<(), With<Enemy>>,
) {
    let now = **ig_timer;
    if !wave.started {
        if launches.read().next().is_some() {
            wave.prepare_next_wave(now);
        }
        return;
    }
    if now < wave.next_enemy_spawn_time {
        return;
    }
    if wave.enemies_count == 0 {
        if enemies.is_empty() {
            wave.prepare_next_wave(now);
        }
        return;
    }
    if wave.announce_pending {
        if !enemies.is_empty() {
            wave.next_enemy_spawn_time = now + 1.;
            return;
        }
        announce.write(WaveStartedEvent {
            number: wave.number,
            kind: wave.kind,
        });
        wave.announce_pending = false;
    }
    wave.enemies_count -= 1;
    wave.next_enemy_spawn_time = now + wave.time_between_enemies;
    spawn.write(SpawnEnemyEvent {
        wave: wave.number,
        kind: spawn_kind(wave.kind, wave.number),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    fn test_app(wave: Wave) -> App {
        let mut app = App::new();
        app.add_message::<SpawnEnemyEvent>()
            .add_message::<BallStarterFireEndEvent>()
            .add_message::<WaveStartedEvent>()
            .insert_resource(IngameTime(10.))
            .insert_resource(wave)
            .add_systems(Update, wave_system);
        app
    }

    #[test]
    fn next_level_waits_four_seconds_after_last_enemy() {
        let mut app = test_app(Wave {
            started: true,
            number: 1,
            next_enemy_spawn_time: 11.,
            ..default()
        });
        app.update();
        assert_eq!(app.world().resource::<Wave>().number, 1);
        app.world_mut().resource_mut::<IngameTime>().0 = 11.;
        app.update();
        let wave = app.world().resource::<Wave>();
        assert_eq!(wave.number, 2);
        assert!((wave.next_enemy_spawn_time - 15.).abs() < 0.0001);
        app.world_mut().resource_mut::<IngameTime>().0 = 14.9;
        app.update();
        assert!(app.world().resource::<Wave>().announce_pending);
    }

    #[test]
    fn enemy_count_follows_configured_growth() {
        for (wave, count) in [(1, 1), (2, 2), (5, 7), (10, 17), (50, 132), (100, 316)] {
            assert_eq!(enemies_per_wave(wave), count);
            assert!(count > enemies_per_wave(wave - 1));
        }
    }

    #[test]
    fn loaded_fully_spawned_wave_announces_next_wave_without_underflow() {
        let mut wave = Wave {
            number: 5,
            ..default()
        };
        wave.schedule_wave(10.);
        assert!(wave.started);
        assert!(!wave.announce_pending);
        let mut app = test_app(wave);
        for t in [14., 15.] {
            app.world_mut().resource_mut::<IngameTime>().0 = t;
            app.update();
        }
        assert_eq!(app.world().resource::<Wave>().number, 6);
    }

    #[test]
    fn no_specials_before_wave_ten() {
        let mut rng = StdRng::seed_from_u64(42);
        for number in 1..10 {
            assert_eq!(decide_wave_kind(number, 50, &mut rng), EnemyKind::Normal);
        }
    }

    #[test]
    fn cooldown_blocks_specials() {
        let mut rng = StdRng::seed_from_u64(42);
        assert_eq!(
            decide_wave_kind(100, SPECIAL_COOLDOWN - 1, &mut rng),
            EnemyKind::Normal
        );
    }

    #[test]
    fn no_speeder_special_before_ten() {
        let mut rng = StdRng::seed_from_u64(7);
        for _ in 0..200 {
            assert_ne!(decide_wave_kind(9, 50, &mut rng), EnemyKind::Speeder);
        }
    }

    #[test]
    fn specials_only_after_cooldown_with_probability() {
        let mut rng = StdRng::seed_from_u64(3);
        let specials = (0..1000)
            .filter(|_| decide_wave_kind(50, 50, &mut rng) != EnemyKind::Normal)
            .count();
        assert!((200..400).contains(&specials), "specials: {specials}");
    }

    #[test]
    fn mixed_waves_respect_unlocks() {
        for n in 0..10 {
            assert_eq!(spawn_kind(EnemyKind::Normal, n), EnemyKind::Normal);
        }
        for kind in [EnemyKind::Tank, EnemyKind::Speeder] {
            assert_eq!(spawn_kind(kind, 5), kind);
            assert_eq!(spawn_kind(kind, 25), kind);
            assert!((0..2000).any(|_| spawn_kind(EnemyKind::Normal, 25) == kind));
        }
    }
}

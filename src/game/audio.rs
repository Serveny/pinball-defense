use super::{GameState, ball::PinBall, events_active};
use crate::{AppState, prelude::*, settings::SoundSettings};
use bevy::audio::Volume;
use rand::seq::IndexedRandom;

pub fn plugin(app: &mut App) {
    app.add_message::<SoundEvent>()
        .add_systems(OnEnter(GameState::Init), (start_round, play_music).chain())
        .add_systems(OnEnter(AppState::MainMenu), play_music)
        .add_systems(OnEnter(GameState::Pause), pause_sounds)
        .add_systems(OnEnter(GameState::GameOver), pause_sounds)
        .add_systems(OnEnter(GameState::Ingame), resume_sounds)
        .add_systems(Update, rolling_volume.run_if(in_state(GameState::Ingame)))
        .add_systems(Update, play_effects.run_if(events_active))
        .add_systems(
            Update,
            adjust_volume.run_if(resource_changed::<SoundSettings>),
        );
}

#[derive(Message)]
pub enum SoundEvent {
    BallSpawn,
    FlipperPress,
    FlipperRelease,
    TowerHit,
    BallHitsEnd,
    BallHitsEnemy,
    BallHitsFoundation,
    BallHitsWall,
    EnemyReachEnd,
    TowerBuild,
    TowerUpgradeRange,
    CounterTick,
    BallStarterCharge,
    BallStarterFire,
    PbMenuFadeIn,
    PbMenuFadeOut,
    PbMenuActive,
    ExtraFieldHit,
    ExtraFieldFire,
}

#[derive(Component)]
struct Music;

#[derive(Component)]
struct BallRollingSound;

fn play_effects(
    mut cmds: Commands,
    mut events: MessageReader<SoundEvent>,
    assets: Res<PinballDefenseAudioAssets>,
    settings: Res<SoundSettings>,
) {
    use SoundEvent::*;
    for event in events.read() {
        if settings.fx_volume <= 0. {
            continue;
        }
        let mut speed = 1.;
        let mut variation = |clips: &[Handle<AudioSource>]| {
            speed = rand::random_range(0.9..1.1);
            clips.choose(&mut rand::rng()).cloned()
        };
        let clip = match event {
            BallSpawn => Some(assets.ball_release.clone()),
            FlipperPress => variation(&assets.flipper_press),
            FlipperRelease => variation(&assets.flipper_release),
            TowerHit => variation(&assets.tower_hit),
            BallHitsEnd => Some(assets.ball_hits_end.clone()),
            BallHitsEnemy => Some(assets.ball_hits_enemy.clone()),
            BallHitsFoundation | ExtraFieldHit => variation(&assets.ball_hits_foundation),
            BallHitsWall => variation(&assets.ball_hits_wall),
            EnemyReachEnd => Some(assets.enemy_reach_end.clone()),
            TowerBuild => Some(assets.tower_build.clone()),
            TowerUpgradeRange => Some(assets.tower_upgrade_range.clone()),
            CounterTick => variation(&assets.analog_counter_tick),
            BallStarterCharge => Some(assets.ball_starter_charge.clone()),
            BallStarterFire => Some(assets.ball_starter_fire.clone()),
            PbMenuFadeIn => Some(assets.pb_menu_fade_in.clone()),
            PbMenuFadeOut => Some(assets.pb_menu_fade_out.clone()),
            PbMenuActive | ExtraFieldFire => Some(assets.pb_menu_active.clone()),
        };
        if let Some(clip) = clip {
            cmds.spawn((
                AudioPlayer(clip),
                PlaybackSettings::DESPAWN
                    .with_volume(Volume::Linear(settings.fx_volume))
                    .with_speed(speed),
                DespawnOnExit(AppState::Game),
            ));
        }
    }
}

fn pause_sounds(sounds: Query<&AudioSink, Without<Music>>) {
    for sound in &sounds {
        sound.pause();
    }
}

fn resume_sounds(sounds: Query<&AudioSink, Without<Music>>) {
    for sound in &sounds {
        sound.play();
    }
}

fn adjust_volume(
    settings: Res<SoundSettings>,
    sounds: Query<(&mut AudioSink, Has<Music>), Without<BallRollingSound>>,
) {
    for (mut sink, music) in sounds {
        sink.set_volume(Volume::Linear(if music {
            settings.music_volume
        } else {
            settings.fx_volume
        }));
    }
}

fn play_music(
    mut cmds: Commands,
    assets: Res<PinballDefenseAudioAssets>,
    settings: Res<SoundSettings>,
    music: Query<(), With<Music>>,
) {
    if music.is_empty() {
        cmds.spawn((
            AudioPlayer(assets.background_music.clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(settings.music_volume)),
            Music,
        ));
    }
}

fn start_round(
    mut cmds: Commands,
    assets: Res<PinballDefenseAudioAssets>,
    players: Query<Entity, With<AudioPlayer>>,
) {
    for entity in &players {
        cmds.entity(entity).despawn();
    }
    cmds.spawn((
        AudioPlayer(assets.ball_rolling.clone()),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
        BallRollingSound,
        DespawnOnExit(AppState::Game),
    ));
}

fn rolling_volume(
    mut sound: Single<&mut AudioSink, With<BallRollingSound>>,
    balls: Query<&LinearVelocity, With<PinBall>>,
    settings: Res<SoundSettings>,
) {
    let speed = balls.iter().next().map_or(0., |v| v.length() / 12.);
    sound.set_volume(Volume::Linear(speed * settings.fx_volume));
    sound.set_speed(0.9 + speed / 2.);
}

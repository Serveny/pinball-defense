use crate::AppState;
use crate::game::enemy::EnemyKind;
use crate::game::extra::{ExtraFieldFireEvent, ExtraFieldKind, ExtraFieldUnlockEvent};
use crate::game::health::Health;
use crate::game::level::{Level, LevelUpEvent};
use crate::game::player_life::LifeBar;
use crate::game::tower::{TowerUpgradedEvent, level_numeral};
use crate::game::wave::WaveStartedEvent;
use crate::menu::tools::label;
use crate::prelude::*;
use bevy::color::Hsva;
use bevy::ui::{BackgroundGradient, BoxShadow, ColorStop, Gradient, LinearGradient};

const BANNER_SECS: f32 = 2.;
const LEVEL_UP_EXTRA_SECS: f32 = 3.;
const SLIDE_DIST_PX: f32 = 24.;
const SLIDE_IN_SECS: f32 = 0.25;
const FADE_OUT_FRACTION: f32 = 0.8;
const TOP_MARGIN_PX: f32 = 16.;
const MAX_TOP_PX: f32 = 220.;
const GAP_PX: f32 = 8.;
const BASE_HIT_THRESHOLD: f32 = 0.3;

#[derive(Component)]
pub(super) struct EventBanner {
    hue: f32,
    timer: Timer,
}

#[derive(Component)]
pub(super) struct UnlockList;

pub(super) fn spawn(
    mut cmds: Commands,
    assets: Res<PinballDefenseAssets>,
    mut levels: MessageReader<LevelUpEvent>,
    mut waves: MessageReader<WaveStartedEvent>,
    mut upgrades: MessageReader<TowerUpgradedEvent>,
    mut extras: MessageReader<ExtraFieldFireEvent>,
    life: Query<&Health, (With<LifeBar>, Changed<Health>)>,
    mut warned: Local<bool>,
    banners: Query<(), With<EventBanner>>,
) {
    let mut show = |title, subtitle, hue, level_up| {
        spawn_banner(&mut cmds, &assets, title, subtitle, hue, level_up);
    };
    for LevelUpEvent(level) in levels.read() {
        if *level >= 2 {
            show("LEVEL UP".into(), Some(level_up_unlocks(*level)), 45., true);
        }
    }
    for wave in waves.read() {
        let (title, subtitle, hue) = match wave.kind {
            EnemyKind::Normal => (format!("WAVE {}", wave.number), None, 35.),
            EnemyKind::Tank => (
                "SPECIAL WAVE".into(),
                Some("ARMORED TANKS INCOMING".into()),
                15.,
            ),
            EnemyKind::Speeder => (
                "SPECIAL WAVE".into(),
                Some("SPEEDERS INCOMING".into()),
                285.,
            ),
        };
        show(title, subtitle, hue, false);
    }
    for TowerUpgradedEvent(_, level) in upgrades.read() {
        let title = format!("TOWER LEVEL {}", level_numeral(*level));
        show(title, None, 0., false);
    }
    for ExtraFieldFireEvent(kind) in extras.read() {
        let (effect, hue) = match kind {
            ExtraFieldKind::ExtraBall => ("BONUS BALL SPAWNED", 50.),
            ExtraFieldKind::SlowDown => ("ENEMIES SLOWED FOR 5s", 210.),
            ExtraFieldKind::DoubleUpgradePoints => ("DOUBLE UPGRADE POINTS FOR 5s", 30.),
            ExtraFieldKind::InstaKill => ("INSTA-KILL FOR 5s", 0.),
        };
        let subtitle = format!("EXTRA TRIGGERED\n{effect}");
        show(kind.label().into(), Some(subtitle), hue, false);
    }
    for health in &life {
        let fraction = health.fraction();
        if fraction > BASE_HIT_THRESHOLD + 0.05 {
            *warned = false;
        } else if fraction <= BASE_HIT_THRESHOLD && !*warned && banners.is_empty() {
            *warned = true;
            show("BASE UNDER ATTACK".into(), None, 0., false);
        }
    }
}

pub(super) fn add_unlocks(
    mut events: MessageReader<ExtraFieldUnlockEvent>,
    mut lists: Query<&mut Text, With<UnlockList>>,
) {
    for ExtraFieldUnlockEvent(kind) in events.read() {
        let line = format!("EXTRA FIELD: {}", kind.label());
        for mut text in &mut lists {
            if !text.contains(&line) {
                if !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&line);
            }
        }
    }
}

fn hue_shifted(hue: f32, alpha: f32) -> Color {
    Color::from(Hsva::new(hue.rem_euclid(360.), 0.85, 1., alpha))
}

fn level_up_unlocks(level: Level) -> String {
    let mut unlocks = Vec::new();
    if crate::game::tower::foundation::spawns_on_level_up(level) {
        unlocks.push("NEW TOWER FOUNDATION");
    }
    if level == 2 {
        unlocks.push("TESLA UNLOCK FIELD AVAILABLE");
    } else if level == 3 {
        unlocks.push("MICROWAVE UNLOCK FIELD AVAILABLE");
    }
    format!("\nUnlocks\n{}", unlocks.join("\n"))
}

fn gradient(left: Color, right: Color) -> BackgroundGradient {
    let stops = [Color::NONE, left, right, Color::NONE].map(ColorStop::auto);
    BackgroundGradient(vec![Gradient::Linear(LinearGradient::to_right(
        stops.to_vec(),
    ))])
}

fn hue_gradient_line(hue: f32, alpha: f32) -> BackgroundGradient {
    gradient(hue_shifted(hue, alpha), hue_shifted(hue + 40., alpha))
}

fn banner_background(hue: f32, alpha: f32) -> BackgroundGradient {
    gradient(
        Hsva::new(hue, 0.8, 0.4, 0.07 * alpha).into(),
        Hsva::new(hue + 30., 0.8, 0.5, 0.13 * alpha).into(),
    )
}

fn spawn_banner(
    cmds: &mut Commands,
    assets: &PinballDefenseAssets,
    title: String,
    subtitle: Option<String>,
    hue: f32,
    level_up: bool,
) {
    let duration = if level_up {
        BANNER_SECS + LEVEL_UP_EXTRA_SECS
    } else {
        BANNER_SECS
    };
    let text = |value: String, size| {
        bsn! {
            @label(assets, value, size, hue_shifted(hue, 1.))
            TextLayout::justify(Justify::Center)
            TextShadow
        }
    };
    cmds.spawn_scene(bsn! {
        Name::new("Event Banner")
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(TOP_MARGIN_PX),
            left: Val::Percent(30.),
            width: Val::Percent(40.),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(2.),
            border: UiRect::all(Val::Px(1.)),
            border_radius: BorderRadius::all(Val::Px(8.)),
            padding: UiRect::new(Val::Px(6.), Val::Px(18.), Val::Px(8.), Val::Px(8.)),
        }
        GlobalZIndex(5)
        Children [ @text(title, 36.) ]
    })
    .insert((
        DespawnOnExit(AppState::Game),
        EventBanner {
            hue,
            timer: Timer::from_seconds(duration, TimerMode::Once),
        },
        banner_background(hue, 1.),
        Pickable::IGNORE,
        BoxShadow::new(
            hue_shifted(hue, 0.35),
            Val::ZERO,
            Val::ZERO,
            Val::Px(10.),
            Val::Px(18.),
        ),
    ))
    .with_children(|p| {
        if let Some(subtitle) = subtitle {
            let mut child = p.spawn_empty();
            child.apply_scene(text(subtitle, 16.));
            if level_up {
                child.insert(UnlockList);
            }
        }
        p.spawn((
            Node {
                width: Val::Percent(70.),
                height: Val::Px(2.),
                ..default()
            },
            hue_gradient_line(hue, 1.),
            Pickable::IGNORE,
        ));
    });
}

pub(super) fn update(
    mut cmds: Commands,
    time: Res<Time>,
    mut banners: Query<(
        Entity,
        &mut EventBanner,
        &mut UiTransform,
        &ComputedNode,
        &mut BoxShadow,
        &Children,
    )>,
    mut nodes: Query<&mut Node, With<EventBanner>>,
    mut gradients: Query<&mut BackgroundGradient>,
    mut texts: Query<&mut TextColor>,
) {
    let mut order = Vec::new();
    for (id, mut banner, mut transform, computed, mut glow, children) in &mut banners {
        banner.timer.tick(time.delta());
        if banner.timer.is_finished() {
            cmds.entity(id).despawn();
            continue;
        }
        let t = banner.timer.elapsed_secs();
        let fraction = banner.timer.fraction();

        let (alpha, scale, slide) = if t < SLIDE_IN_SECS {
            let k = t / SLIDE_IN_SECS;
            (k, 1.15 - 0.15 * k, (1. - k) * SLIDE_DIST_PX)
        } else if fraction > FADE_OUT_FRACTION {
            let k = (fraction - FADE_OUT_FRACTION) / (1. - FADE_OUT_FRACTION);
            (1. - k, 1., k * SLIDE_DIST_PX)
        } else {
            (1., 1., 0.)
        };

        let hue = banner.hue + t * 60.;
        order.push((t, id, computed.unrounded_size.y, slide));
        if let Ok(mut gradient) = gradients.get_mut(id) {
            *gradient = banner_background(hue, alpha);
        }
        if let Some(glow_style) = glow.0.first_mut() {
            glow_style.color = hue_shifted(hue, 0.5 * alpha);
        }

        for &child in children {
            if let Ok(mut color) = texts.get_mut(child) {
                color.0 = hue_shifted(hue, alpha);
            }
            if let Ok(mut gradient) = gradients.get_mut(child) {
                *gradient = hue_gradient_line(hue, alpha);
            }
        }
        transform.scale = Vec2::splat(scale);
    }

    order.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut next_top = TOP_MARGIN_PX;
    for (_, id, height, slide) in order {
        let top = (next_top - slide).min(MAX_TOP_PX);
        next_top = top + slide + height + GAP_PX;
        if let Ok(mut node) = nodes.get_mut(id) {
            node.top = Val::Px(top);
        }
    }
}

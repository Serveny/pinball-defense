use super::project_3d_to_2d_screen;
use crate::game::camera::PinballCamera;
use crate::game::level::PointsEvent;
use crate::game::tower::{Tower, TowerType, TowerUpgradedEvent, level_numeral};
use crate::game::unlock::TowerUnlockedEvent;
use crate::menu::tools::label;
use crate::prelude::*;
use crate::utils::GameColor;

const FLOAT_DURATION_SECS: f32 = 1.2;
const RISE_PX: f32 = 40.;

#[derive(Component)]
pub struct FloatingPoints {
    world_pos: Vec3,
    timer: Timer,
    offset: Vec2,
}

fn floating(world_pos: Vec3, secs: f32, width: Val, top: f32) -> impl Bundle {
    let left = if let Val::Px(px) = width {
        -px * 0.5
    } else {
        0.
    };
    (
        FloatingPoints {
            world_pos,
            timer: Timer::from_seconds(secs, TimerMode::Once),
            offset: Vec2::new(left, top),
        },
        Node {
            position_type: PositionType::Absolute,
            width,
            ..default()
        },
        DespawnOnExit(crate::AppState::Game),
        TextLayout::justify(Justify::Center),
        Pickable::IGNORE,
    )
}

pub(crate) fn spawn_tower_build(
    cmds: &mut Commands,
    pos: Vec3,
    tower_type: TowerType,
    assets: &PinballDefenseAssets,
) {
    let title = format!("New {tower_type:?} Tower");
    cmds.spawn_scene(label(assets, title, 22., Color::WHITE))
        .insert((
            Name::new("Tower Build Label"),
            floating(pos, 2., Val::Px(220.), -48.),
            TextShadow::default(),
        ));
}

pub(super) fn spawn_system(
    mut cmds: Commands,
    mut evr: MessageReader<PointsEvent>,
    mut unlocks: MessageReader<TowerUnlockedEvent>,
    mut upgrades: MessageReader<TowerUpgradedEvent>,
    towers: Query<&GlobalTransform, With<Tower>>,
    assets: Res<PinballDefenseAssets>,
) {
    let mut show = |pos, text: String, color, duration| {
        cmds.spawn_scene(label(&assets, text, 32., color)).insert((
            Name::new("Floating Text"),
            floating(pos, duration, Val::Auto, 0.),
        ));
    };
    for ev in evr.read() {
        show(
            ev.pos,
            format!("+{}", ev.points),
            GameColor::GOLD,
            FLOAT_DURATION_SECS,
        );
    }
    for TowerUnlockedEvent(kind, pos) in unlocks.read() {
        let (text, color) = match kind {
            TowerType::Tesla => ("TESLA TOWER UNLOCKED", Color::srgb_u8(35, 190, 245)),
            TowerType::Microwave => ("MICROWAVE TOWER UNLOCKED", Color::srgb_u8(245, 110, 90)),
            TowerType::Gun => continue,
        };
        show(*pos, text.into(), color, 2.);
    }
    for TowerUpgradedEvent(tower, level) in upgrades.read() {
        let Ok(transform) = towers.get(*tower) else {
            continue;
        };
        cmds.spawn_scene(label(&assets, level_numeral(*level), 27., Color::WHITE))
            .insert((
                Name::new("Tower Level Hint"),
                floating(
                    transform.translation(),
                    FLOAT_DURATION_SECS * 2.,
                    Val::Px(96.),
                    -56.,
                ),
                TextShadow::default(),
                GlobalZIndex(2),
            ));
    }
}

pub(super) fn update_system(
    mut cmds: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Node, &mut TextColor, &mut FloatingPoints)>,
    q_cam: Query<(&GlobalTransform, &Camera), With<PinballCamera>>,
) {
    let Ok((cam_trans, cam)) = q_cam.single() else {
        return;
    };
    for (id, mut node, mut color, mut fp) in q.iter_mut() {
        fp.timer.tick(time.delta());
        let t = fp.timer.fraction();
        let screen = project_3d_to_2d_screen(fp.world_pos, cam_trans, cam);
        node.left = Val::Px(screen.x + fp.offset.x);
        node.top = Val::Px(screen.y + fp.offset.y - t * RISE_PX);
        color.0 = color.0.with_alpha(1. - t);
        if fp.timer.just_finished() {
            cmds.entity(id).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::text::FontSize;
    use std::time::Duration;

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            bevy::app::TaskPoolPlugin::default(),
            AssetPlugin::default(),
            bevy::scene::ScenePlugin,
        ))
        .add_message::<PointsEvent>()
        .add_message::<TowerUnlockedEvent>()
        .add_message::<TowerUpgradedEvent>()
        .init_resource::<Time>()
        .insert_resource(PinballDefenseAssets::default())
        .add_systems(Update, (spawn_system, update_system).chain());
        app
    }

    #[test]
    fn tower_levels_float_only_on_upgrade_at_half_the_points_speed() {
        let mut app = test_app();
        app.world_mut()
            .spawn((PinballCamera, Camera::default(), GlobalTransform::default()));
        let tower = app
            .world_mut()
            .spawn((Tower::new(Vec3::ZERO), GlobalTransform::default()))
            .id();
        app.update();
        let mut labels = app.world_mut().query::<(
            &FloatingPoints,
            &Text,
            &TextFont,
            &Node,
            &TextColor,
            Option<&BackgroundColor>,
        )>();
        assert_eq!(labels.iter(app.world()).count(), 0);
        for level in 1..=crate::game::tower::MAX_TOWER_LEVEL {
            app.world_mut()
                .write_message(TowerUpgradedEvent(tower, level));
        }
        app.update();
        let numerals = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
        assert_eq!(labels.iter(app.world()).count(), numerals.len());
        for numeral in numerals {
            let (floating, _, font, node, color, background) = labels
                .iter(app.world())
                .find(|(_, text, _, _, _, _)| text.0 == numeral)
                .unwrap();
            assert_eq!(floating.timer.duration(), Duration::from_secs_f32(2.4));
            assert_eq!(font.font_size, FontSize::Px(27.));
            assert_eq!(node.width, Val::Px(96.));
            assert_eq!(floating.offset, Vec2::new(-48., -56.));
            assert_eq!(color.0, Color::WHITE);
            assert!(background.is_none_or(|bg| bg.0.alpha() < 0.0001));
            assert_eq!(node.border, UiRect::default());
        }
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(0.6));
        app.update();
        for (floating, _, _, node, color, _) in labels.iter(app.world()) {
            assert!((floating.timer.fraction() - 0.25).abs() < 0.0001);
            assert_eq!(node.top, Val::Px(-66.));
            assert!((color.0.alpha() - 0.75).abs() < 0.0001);
        }
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(labels.iter(app.world()).count(), 0);
        app.update();
        assert_eq!(labels.iter(app.world()).count(), 0);
    }

    #[test]
    fn tower_unlock_floats_for_two_seconds() {
        let mut app = test_app();
        let pos = Vec3::new(0.45, -0.18, -0.048);
        app.world_mut()
            .write_message(TowerUnlockedEvent(TowerType::Tesla, pos));
        app.update();
        let mut texts = app.world_mut().query::<(&FloatingPoints, &Text)>();
        let (floating, text) = texts.single(app.world()).unwrap();
        assert_eq!(floating.world_pos, pos);
        assert_eq!(floating.timer.duration(), Duration::from_secs(2));
        assert_eq!(text.0, "TESLA TOWER UNLOCKED");
    }
}

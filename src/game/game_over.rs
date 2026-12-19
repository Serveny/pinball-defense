use super::GameState;
use super::level::{LevelHub, PointHub};
use super::stats::GameStats;
use crate::AppState;
use crate::menu::MenuAction;
use crate::menu::tools::{
    label,
    menu_btn::{self, ButtonStyle},
};
use crate::prelude::*;
use crate::utils::GameColor;

#[derive(Component, Clone, Default)]
pub struct GameOverScreen;

pub fn spawn(
    mut cmds: Commands,
    assets: Res<PinballDefenseAssets>,
    stats: Res<GameStats>,
    points: Res<PointHub>,
    level: Res<LevelHub>,
) {
    cmds.spawn_scene(bsn! {
        GameOverScreen
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        BackgroundColor(GameColor::BACKGROUND)
        Children [ @label(&assets, "GAME OVER", 100., GameColor::WHITE) ]
    })
    .with_children(|p| {
        p.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.),
            margin: UiRect::vertical(Val::Px(40.)),
            align_items: AlignItems::Stretch,
            ..default()
        })
        .with_children(|p| {
            for (name, value) in [
                ("Score", points.0.to_string()),
                ("Level", level.level().to_string()),
                ("Damage Dealt", format!("{:.0}", stats.damage_dealt)),
                ("Towers Built", stats.towers_built.to_string()),
                ("Upgrades", stats.upgrades_performed.to_string()),
            ] {
                p.spawn_empty().apply_scene(bsn! {
                    Node {
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: Val::Px(60.),
                    }
                    Children [
                        @label(&assets, name, 30., GameColor::GRAY)
                        --
                        @label(&assets, value, 30., GameColor::WHITE)
                    ]
                });
            }
        });
        p.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            max_width: Val::Px(500.),
            ..default()
        })
        .with_children(|p| {
            let margin = UiRect::vertical(Val::Px(10.));
            for (action, style) in [
                (MenuAction::NewGame, ButtonStyle::Primary),
                (MenuAction::LoadGame, ButtonStyle::Primary),
                (MenuAction::BackToMainMenu, ButtonStyle::Secondary),
            ] {
                p.spawn_empty()
                    .apply_scene(menu_btn::scene(action, style, &assets, margin));
            }
        });
    });
}

pub(super) fn action_handler(
    mut cmds: Commands,
    mut evr: MessageReader<MenuAction>,
    mut game_state: ResMut<NextState<GameState>>,
    mut app_state: ResMut<NextState<AppState>>,
) {
    for action in evr.read() {
        match action {
            MenuAction::NewGame => game_state.set(GameState::Init),
            MenuAction::BackToMainMenu => app_state.set(AppState::MainMenu),
            MenuAction::LoadGame => {
                cmds.insert_resource(crate::menu::GoToLoadGame);
                app_state.set(AppState::MainMenu);
            }
            _ => {}
        }
    }
}

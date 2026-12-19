use super::{
    MenuAction, MenuLayout, MenuState,
    tools::{
        label,
        menu_btn::{self, ButtonStyle},
    },
};
use crate::prelude::*;
use crate::utils::GameColor;

pub fn sidebar(mut cmds: Commands, assets: Res<PinballDefenseAssets>, menu: Res<State<MenuState>>) {
    use MenuAction::*;
    let (title, items, footer) = match **menu {
        MenuState::MainMenu => ("Pinball Defense", Some([NewGame, LoadGame, Settings]), Quit),
        MenuState::PauseMenu => (
            "Pause",
            Some([Continue, SaveGame, Settings]),
            BackToMainMenu,
        ),
        MenuState::Settings => ("Settings", Some([Controls, Graphics, Sound]), Back),
        MenuState::LoadGame => ("Load Game", None, Back),
        MenuState::SaveGame => ("Save Game", None, Back),
        MenuState::None => return,
    };
    let (height, size) = if **menu == MenuState::PauseMenu {
        (80., 80.)
    } else {
        (50., 36.)
    };
    cmds.spawn_scene(bsn! {
        Node {
            display: Display::Grid,
            width: Val::Percent(100.),
            max_width: Val::Px(300.),
            height: Val::Percent(100.),
            grid_template_rows: vec![GridTrack::px(height), GridTrack::fr(1.)],
            align_content: AlignContent::Stretch,
        }
        BackgroundColor({GameColor::BACKGROUND})
        MenuLayout
        Children [
            Node {
                width: Val::Percent(100.),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            Children [ @label(&assets, title, size, GameColor::WHITE) ]
        ]
    })
    .insert(DespawnOnExit(**menu))
    .with_children(|p| {
        p.spawn(Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::horizontal(Val::Percent(5.)),
            ..default()
        })
        .with_children(|p| {
            p.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Percent(5.),
                flex_grow: 1.,
                ..default()
            })
            .with_children(|p| {
                for (i, action) in items.into_iter().flatten().enumerate() {
                    let margin = if i == 0 {
                        UiRect::bottom(Val::Px(10.))
                    } else {
                        default()
                    };
                    p.spawn_empty().apply_scene(menu_btn::scene(
                        action,
                        ButtonStyle::Primary,
                        &assets,
                        margin,
                    ));
                }
            });
            p.spawn_empty().apply_scene(menu_btn::scene(
                footer,
                ButtonStyle::Secondary,
                &assets,
                UiRect::bottom(Val::Px(20.)),
            ));
        });
    });
}

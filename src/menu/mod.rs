use self::settings::SettingsMenuState;
use crate::AppState;
use crate::game::GameState;
use crate::prelude::*;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;
use bevy::ui_widgets::ScrollArea;

mod actions;
mod confirm_popup;
mod gamepad;
mod layout;
mod load_game;
mod settings;
pub(crate) mod tools;

pub use actions::MenuAction;

#[derive(States, Clone, Copy, Eq, PartialEq, Debug, Hash, Default)]
pub enum MenuState {
    #[default]
    None,
    MainMenu,
    Settings,
    PauseMenu,
    LoadGame,
    SaveGame,
}

pub fn plugin(app: &mut App) {
    use MenuState::*;
    app.init_state::<MenuState>()
        .init_state::<SettingsMenuState>()
        .add_message::<MenuAction>()
        .add_plugins(bevy::input_focus::directional_navigation::DirectionalNavigationPlugin)
        .add_systems(OnEnter(AppState::MainMenu), enter_main_menu)
        .add_systems(
            OnExit(Settings),
            |mut next: ResMut<NextState<SettingsMenuState>>| next.set(SettingsMenuState::None),
        )
        .add_systems(
            OnTransition {
                exited: None,
                entered: PauseMenu,
            },
            |mut cmds: Commands| cmds.remove_resource::<SavedInPauseMenu>(),
        )
        .add_systems(
            Update,
            (
                tools::menu_btn::system,
                tools::menu_btn::focus_system,
                tools::hover_focus_system,
                gamepad::navigation_system,
                gamepad::activate_system,
                focus_first_widget,
            )
                .run_if(in_menu.or_else(in_state(GameState::GameOver))),
        )
        .add_systems(
            Update,
            (
                ensure_menu_camera.run_if(in_state(AppState::MainMenu)),
                actions::on_menu_action,
                gamepad::back_system,
                tools::sliders::update_thumbs,
                tools::checkbox::update_marks,
                tools::scrollbar::update_visibility,
                confirm_popup::restrict_navigation,
            )
                .run_if(in_menu),
        )
        .add_systems(
            Update,
            settings::on_changed_graphics_settings.run_if(in_state(SettingsMenuState::Graphics)),
        );
    for state in [MainMenu, PauseMenu, Settings, LoadGame, SaveGame] {
        app.add_systems(OnEnter(state), layout::sidebar);
    }
    for state in [LoadGame, SaveGame] {
        app.add_systems(OnEnter(state), load_game::layout);
    }
    for state in [
        SettingsMenuState::KeyboardControls,
        SettingsMenuState::Graphics,
        SettingsMenuState::Sound,
    ] {
        app.add_systems(OnEnter(state), settings::layout);
    }
}

fn in_menu(state: Res<State<MenuState>>) -> bool {
    *state.get() != MenuState::None
}

fn focus_first_widget(
    mut focus: ResMut<InputFocus>,
    panels: Query<Entity, With<ScrollArea>>,
    widgets: Query<Entity, With<AutoDirectionalNavigation>>,
    children: Query<&Children>,
) {
    if focus.get().is_some_and(|id| widgets.contains(id)) {
        return;
    }
    let first = panels
        .iter()
        .flat_map(|id| children.iter_descendants(id))
        .find(|id| widgets.contains(*id))
        .or_else(|| widgets.iter().next());
    if let Some(first) = first {
        focus.set(first, FocusCause::Navigated);
    }
}

fn ensure_menu_camera(mut cmds: Commands, cameras: Query<(), With<Camera2d>>) {
    if cameras.is_empty() {
        cmds.spawn((
            Camera2d,
            Camera {
                order: 1,
                ..default()
            },
            DespawnOnExit(AppState::MainMenu),
        ));
    }
}

fn enter_main_menu(
    mut cmds: Commands,
    mut menu_state: ResMut<NextState<MenuState>>,
    go_to_load: Option<Res<GoToLoadGame>>,
) {
    if go_to_load.is_some() {
        menu_state.set(MenuState::LoadGame);
        cmds.remove_resource::<GoToLoadGame>();
    } else {
        menu_state.set(MenuState::MainMenu);
    }
}

#[derive(Resource)]
pub struct GoToLoadGame;

#[derive(Component, Clone, Default)]
pub struct MenuLayout;

#[derive(Resource, Default)]
pub struct SavedInPauseMenu;

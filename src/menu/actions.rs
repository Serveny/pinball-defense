use super::confirm_popup::{self, ConfirmPopup};
use super::{MenuLayout, MenuState, SavedInPauseMenu, SettingsMenuState};
use crate::AppState;
use crate::game::GameState;
use crate::game::{load_game, save_game, spawn_save_screenshot};
use crate::prelude::*;
use bevy::app::AppExit;
use bevy::input_focus::{FocusCause, InputFocus};

#[derive(Message, Component, Debug, Clone, Default, PartialEq)]
pub enum MenuAction {
    #[default]
    Continue,
    NewGame,
    LoadGame,
    SaveGame,
    Save(String),
    Load(String),
    Settings,
    Back,
    Controls,
    Graphics,
    Sound,
    Quit,
    BackToMainMenu,
    ConfirmBackToMainMenu,
    CancelBackToMainMenu,
}

impl MenuAction {
    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            MenuAction::Continue => "Continue",
            MenuAction::NewGame => "New Game",
            MenuAction::LoadGame => "Load Game",
            MenuAction::SaveGame => "Save Game",
            MenuAction::Save(_) => "Save",
            MenuAction::Load(_) => "Load",
            MenuAction::Settings => "Settings",
            MenuAction::Back => "Back",
            MenuAction::Controls => "Controls",
            MenuAction::Graphics => "Graphics",
            MenuAction::Sound => "Sound",
            MenuAction::Quit => "Quit",
            MenuAction::BackToMainMenu => "Main Menu",
            MenuAction::ConfirmBackToMainMenu => "Back to Main Menu",
            MenuAction::CancelBackToMainMenu => "Cancel",
        }
    }
}

pub fn on_menu_action(
    mut evr: MessageReader<MenuAction>,
    menu_state: Res<State<MenuState>>,
    mut next_menu_state: ResMut<NextState<MenuState>>,
    mut app_state: ResMut<NextState<AppState>>,
    mut exit_ev: MessageWriter<AppExit>,
    settings_state: Res<State<SettingsMenuState>>,
    mut next_settings_state: ResMut<NextState<SettingsMenuState>>,
    mut settings_return: Local<MenuState>,
    mut game_state: ResMut<NextState<GameState>>,
    mut cmds: Commands,
    assets: Res<PinballDefenseAssets>,
    q_popup: Query<Entity, With<ConfirmPopup>>,
    mut q_layout: Query<&mut Visibility, With<MenuLayout>>,
    q_btn: Query<(Entity, &MenuAction)>,
    saved_in_pause_menu: Option<Res<SavedInPauseMenu>>,
    mut focus: ResMut<InputFocus>,
) {
    use MenuAction::*;
    for action in evr.read() {
        match action {
            Continue => {
                next_menu_state.set(MenuState::None);
                game_state.set(GameState::Ingame);
            }
            NewGame | Load(_) => {
                if let Load(path) = action {
                    load_game(&mut cmds, path.clone());
                }
                next_menu_state.set(MenuState::None);
                app_state.set(AppState::Game);
            }
            LoadGame => next_menu_state.set(MenuState::LoadGame),
            SaveGame => next_menu_state.set(MenuState::SaveGame),
            Save(path) => {
                save_game(&mut cmds, path.clone());
                for mut vis in &mut q_layout {
                    *vis = Visibility::Hidden;
                }
                spawn_save_screenshot(&mut cmds, path.clone().into());
            }
            Settings => {
                *settings_return = **menu_state;
                next_menu_state.set(MenuState::Settings);
            }
            Back if !q_popup.is_empty() => confirm_popup::despawn(&mut cmds, &q_popup),
            Back => {
                let button = match **settings_state {
                    SettingsMenuState::KeyboardControls => Controls,
                    SettingsMenuState::Graphics => Graphics,
                    SettingsMenuState::Sound => Sound,
                    SettingsMenuState::None => {
                        next_menu_state.set(match **menu_state {
                            MenuState::SaveGame => MenuState::PauseMenu,
                            MenuState::PauseMenu => {
                                game_state.set(GameState::Ingame);
                                MenuState::None
                            }
                            MenuState::Settings => *settings_return,
                            _ => MenuState::MainMenu,
                        });
                        continue;
                    }
                };
                next_settings_state.set(SettingsMenuState::None);
                if let Some((id, _)) = q_btn.iter().find(|(_, action)| **action == button) {
                    focus.set(id, FocusCause::Navigated);
                }
            }
            Controls => next_settings_state.set(SettingsMenuState::KeyboardControls),
            Graphics => next_settings_state.set(SettingsMenuState::Graphics),
            Sound => next_settings_state.set(SettingsMenuState::Sound),
            Quit => {
                exit_ev.write(AppExit::Success);
            }
            BackToMainMenu if **menu_state != MenuState::PauseMenu => (),
            BackToMainMenu if saved_in_pause_menu.is_none() => {
                confirm_popup::spawn(&mut cmds, &assets)
            }
            BackToMainMenu | ConfirmBackToMainMenu => {
                confirm_popup::despawn(&mut cmds, &q_popup);
                next_menu_state.set(MenuState::None);
                app_state.set(AppState::MainMenu);
            }
            CancelBackToMainMenu => confirm_popup::despawn(&mut cmds, &q_popup),
        }
    }
}

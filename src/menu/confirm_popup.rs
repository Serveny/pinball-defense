use super::actions::MenuAction;
use super::tools::{
    label,
    menu_btn::{self, ButtonStyle},
};
use crate::prelude::*;
use crate::utils::GameColor;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;

#[derive(Component, Clone, Default)]
pub struct ConfirmPopup;

pub fn spawn(cmds: &mut Commands, assets: &PinballDefenseAssets) {
    let msg = "Unsaved progress will be lost.\nReturn to main menu anyway?".to_string();
    cmds.spawn_scene(bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.),
            right: Val::Px(0.),
            top: Val::Px(0.),
            bottom: Val::Px(0.),
            display: Display::Flex,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
        }
        BackgroundColor(Color::srgba_u8(0, 0, 0, 160))
        ConfirmPopup
        Children [
            Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                width: Val::Px(600.),
                padding: UiRect::all(Val::Px(20.)),
                row_gap: Val::Px(20.),
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.)),
             }
             BorderColor::from(GameColor::GOLD)
             BackgroundColor(Color::srgb_u8(23, 24, 26))
             Children [
                  Node {
                     width: Val::Percent(100.),
                     justify_content: JustifyContent::Center,
                     align_items: AlignItems::Center,
                  }
                  Children [
                      @label(assets, msg, 24., GameColor::WHITE)
                  ]
                  --
                  @menu_btn::scene(MenuAction::ConfirmBackToMainMenu, ButtonStyle::Primary, assets, UiRect::default())
                  --
                  @menu_btn::scene(MenuAction::CancelBackToMainMenu, ButtonStyle::Secondary, assets, UiRect::default())
             ]
        ]
    }).insert(DespawnOnExit(super::MenuState::PauseMenu));
}

pub fn despawn(cmds: &mut Commands, q: &Query<Entity, With<ConfirmPopup>>) {
    for id in q.iter() {
        cmds.entity(id).despawn();
    }
}

pub fn restrict_navigation(
    q_popup: Query<Entity, With<ConfirmPopup>>,
    buttons: Query<(Entity, &MenuAction, Has<AutoDirectionalNavigation>)>,
    mut focus: ResMut<InputFocus>,
    mut cmds: Commands,
) {
    let modal = !q_popup.is_empty();
    let mut popup_focused = false;
    let mut first = None;
    for (id, action, navigable) in &buttons {
        let in_popup = matches!(
            action,
            MenuAction::ConfirmBackToMainMenu | MenuAction::CancelBackToMainMenu
        );
        if in_popup {
            popup_focused |= focus.get() == Some(id);
            if *action == MenuAction::ConfirmBackToMainMenu {
                first = Some(id);
            }
        }
        if modal && !in_popup && navigable {
            cmds.entity(id).remove::<AutoDirectionalNavigation>();
        } else if (!modal || in_popup) && !navigable {
            cmds.entity(id).insert(AutoDirectionalNavigation::default());
        }
    }
    if !popup_focused && let Some(id) = first {
        focus.set(id, FocusCause::Navigated);
    }
}

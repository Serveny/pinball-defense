use super::actions::MenuAction;
use crate::prelude::*;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::math::CompassOctant;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigator;
use bevy::ui_widgets::{
    Checkbox, ScrollIntoView, SetSliderValue, Slider, SliderValueChange, ToggleChecked,
};

pub fn navigation_system(
    gamepads: Query<&Gamepad>,
    keys: Res<ButtonInput<KeyCode>>,
    q_slider: Query<(), With<Slider>>,
    q_nav: Query<Entity, With<AutoDirectionalNavigation>>,
    mut navigator: AutoDirectionalNavigator,
    mut commands: Commands,
) {
    use CompassOctant::{East, North, South, West};
    use GamepadButton::{DPadDown, DPadLeft, DPadRight, DPadUp};
    use KeyCode::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, KeyA, KeyD, KeyS, KeyW};
    let slider = navigator.input_focus().filter(|id| q_slider.contains(*id));
    let directions = [
        (North, DPadUp, [KeyW, ArrowUp]),
        (South, DPadDown, [KeyS, ArrowDown]),
        (West, DPadLeft, [KeyA, ArrowLeft]),
        (East, DPadRight, [KeyD, ArrowRight]),
    ];
    let Some((dir, _, _)) = directions.into_iter().find(|(dir, button, key)| {
        keys.any_just_pressed(*key)
            || (slider.is_some() || matches!(dir, North | South))
                && gamepads.iter().any(|pad| pad.just_pressed(*button))
    }) else {
        return;
    };
    if let Some(entity) = slider
        && matches!(dir, East | West)
    {
        commands.trigger(SetSliderValue {
            entity,
            change: SliderValueChange::RelativeStep(if dir == East { 1. } else { -1. }),
        });
        return;
    }
    if navigator.input_focus().is_none()
        && let Some(first) = q_nav.iter().next()
    {
        navigator
            .manual_directional_navigation
            .focus
            .set(first, FocusCause::Navigated);
    }

    let _ = navigator.navigate(dir);
    if let Some(focused) = navigator.input_focus() {
        commands.trigger(ScrollIntoView { entity: focused });
    }
}

pub fn activate_system(
    gamepads: Query<&Gamepad>,
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<InputFocus>,
    q_btn: Query<&MenuAction>,
    q_checkbox: Query<(), With<Checkbox>>,
    mut action_ev: MessageWriter<MenuAction>,
    mut commands: Commands,
) {
    let gamepad_pressed = gamepads
        .iter()
        .any(|g| g.just_pressed(GamepadButton::South));
    let key_pressed = keys.just_pressed(KeyCode::Enter);
    if !gamepad_pressed && !key_pressed {
        return;
    }
    let Some(focused) = focus.get() else {
        return;
    };
    if let Ok(data) = q_btn.get(focused) {
        action_ev.write(data.clone());
    } else if q_checkbox.contains(focused) && gamepad_pressed {
        commands.trigger(ToggleChecked { entity: focused });
    }
}

pub fn back_system(
    gamepads: Query<&Gamepad>,
    keys: Res<ButtonInput<KeyCode>>,
    mut action_ev: MessageWriter<MenuAction>,
) {
    let pressed = gamepads.iter().any(|g| g.just_pressed(GamepadButton::East))
        || keys.just_pressed(KeyCode::Escape);
    if pressed {
        action_ev.write(MenuAction::Back);
    }
}

use super::label;
use crate::menu::MenuAction;
use crate::prelude::*;
use crate::utils::GameColor;
use bevy::input_focus::InputFocus;
use bevy::picking::hover::Hovered;
use bevy::ui::Pressed;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;
use bevy::ui_widgets::Button;

#[derive(Component, Clone, Copy, Default)]
pub enum ButtonStyle {
    #[default]
    Primary,
    Secondary,
}

impl ButtonStyle {
    fn resting_color(self) -> Color {
        match self {
            Self::Primary => GameColor::GOLD,
            Self::Secondary => GameColor::GRAY,
        }
    }
}

pub fn button(
    action: MenuAction,
    style: ButtonStyle,
    margin: UiRect,
    justify: JustifyContent,
) -> impl Scene {
    let color = style.resting_color();
    let (padding, gap) = if justify == JustifyContent::FlexStart {
        (UiRect::horizontal(Val::Px(20.)), Val::Px(15.))
    } else {
        (UiRect::default(), Val::ZERO)
    };
    bsn! {
        #Button
        Button
        action
        style
        AutoDirectionalNavigation
        Hovered::default()
        Node {
            width: Val::Percent(100.),
            height: Val::Px(65.),
            border: UiRect::bottom(Val::Px(2.)),
            margin: {margin},
            padding: {padding},
            column_gap: {gap},
            justify_content: {justify},
            align_items: AlignItems::Center,
        }
        BorderColor::from(color)
        BackgroundColor(Color::NONE)
    }
}

pub fn scene(
    action: MenuAction,
    style: ButtonStyle,
    assets: &PinballDefenseAssets,
    margin: UiRect,
) -> impl Scene {
    let title = action.label();
    bsn! {
        @button(action, style, margin, JustifyContent::Center)
        Children [ @label(assets, title, 40., style.resting_color()) ]
    }
}

pub fn system(
    buttons: Query<&MenuAction, Changed<Pressed>>,
    mut action_ev: MessageWriter<MenuAction>,
) {
    action_ev.write_batch(buttons.iter().cloned());
}

pub fn focus_system(
    focus: Res<InputFocus>,
    mut widgets: Query<
        (
            Entity,
            &mut BorderColor,
            Option<&Hovered>,
            Option<&ButtonStyle>,
            &Children,
        ),
        With<AutoDirectionalNavigation>,
    >,
    mut texts: Query<&mut TextColor>,
) {
    for (entity, mut border, hovered, style, children) in &mut widgets {
        let color = if focus.get() == Some(entity) || hovered.is_some_and(|h| h.0) {
            GameColor::WHITE
        } else {
            style.copied().unwrap_or_default().resting_color()
        };
        border.set_all(color);
        if style.is_some() {
            for &child in children {
                let Ok(mut text) = texts.get_mut(child) else {
                    continue;
                };
                text.0 = color;
            }
        }
    }
}

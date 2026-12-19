use crate::prelude::*;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::picking::hover::Hovered;
use bevy::text::{FontSize, FontSourceTemplate};
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;

pub mod checkbox;
pub mod menu_btn;
pub mod scrollbar;
pub mod sliders;

pub fn label(
    assets: &PinballDefenseAssets,
    text: impl Into<String>,
    size: f32,
    color: Color,
) -> impl Scene {
    let font = FontSourceTemplate::Handle(assets.menu_font.clone().into());
    let text = text.into();
    bsn! {
        Text({text})
        TextFont { font: {font}, font_size: FontSize::Px({size}) }
        TextColor({color})
    }
}

pub fn hover_focus_system(
    hovered: Query<(Entity, &Hovered), (Changed<Hovered>, With<AutoDirectionalNavigation>)>,
    mut focus: ResMut<InputFocus>,
) {
    if let Some((id, _)) = hovered.iter().find(|(_, hovered)| hovered.0) {
        focus.set(id, FocusCause::Navigated);
    }
}

use crate::prelude::*;
use crate::settings::SoundSettings;
use crate::utils::GameColor;
use bevy::ecs::observer::On;
use bevy::input_focus::InputFocus;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::hover::Hovered;
use bevy::ui::Pressed;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;
use bevy::ui_widgets::{
    Slider, SliderOrientation, SliderRange, SliderStep, SliderThumb, SliderValue, TrackClick,
    ValueChange, slider_self_update,
};

const THUMB_SIZE: f32 = 30.;

pub fn scene(init_val: f32, field: fn(&mut SoundSettings) -> &mut f32) -> impl Scene {
    bsn! {
        Name::new("Slider")
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Stretch,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            min_width: Val::Px(120.),
        }
        Slider {
            track_click: TrackClick::Drag,
            orientation: SliderOrientation::Horizontal,
        }
        SliderValue(init_val)
        SliderRange::new(0., 1.)
        SliderStep(0.05)
        Hovered::default()
        TabIndex(0)
        AutoDirectionalNavigation
        on(slider_self_update)
        on(move |change: On<ValueChange<f32>>, mut settings: ResMut<SoundSettings>| {
            *field(&mut settings) = change.value;
        })
        Children [
            Name::new("Slider Track")
            Node {
                height: Val::Px(10.),
                width: Val::Percent(100.),
                border_radius: BorderRadius::all(Val::Px(5.)),
            }
            BackgroundColor(GameColor::GRAY)
            --
            Name::new("Slider Thumb Track")
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.),
                right: Val::Px({THUMB_SIZE}),
                top: Val::Px(0.),
                bottom: Val::Px(0.),
             }
             Children [
                  Name::new("Slider Thumb")
                  SliderThumb
                  Node {
                      position_type: PositionType::Absolute,
                      top: Val::Px(0.),
                      bottom: Val::Px(0.),
                      left: Val::Percent({init_val * 100.}),
                      width: Val::Px({THUMB_SIZE}),
                      height: Val::Px({THUMB_SIZE}),
                      margin: UiRect::vertical(Val::Auto),
                      border: UiRect::all(Val::Px(4.)),
                      border_radius: BorderRadius::MAX,
                  }
                  BorderColor::from(GameColor::GOLD)
                  BackgroundColor(GameColor::WHITE)
             ]
        ]
    }
}

pub fn update_thumbs(
    focus: Res<InputFocus>,
    sliders: Query<(Entity, &SliderValue, &SliderRange, &Hovered, Has<Pressed>), With<Slider>>,
    children: Query<&Children>,
    mut thumbs: Query<(&mut Node, &mut BorderColor), With<SliderThumb>>,
) {
    for (id, value, range, hovered, pressed) in &sliders {
        let color = if pressed || hovered.0 || focus.get() == Some(id) {
            GameColor::WHITE
        } else {
            GameColor::GOLD
        };
        for child in children.iter_descendants(id) {
            if let Ok((mut node, mut border)) = thumbs.get_mut(child) {
                node.left = Val::Percent(range.thumb_position(value.0) * 100.);
                border.set_all(color);
            }
        }
    }
}

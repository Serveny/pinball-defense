use crate::prelude::*;
use crate::settings::GraphicsSettings;
use crate::utils::GameColor;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::hover::Hovered;
use bevy::ui::Checked;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;
use bevy::ui_widgets::{Checkbox, ValueChange, checkbox_self_update};

pub type Field = fn(&mut GraphicsSettings) -> &mut bool;

#[derive(Component, Clone, Copy)]
pub struct CheckboxField(Field);

pub fn scene(field: Field) -> impl Scene {
    let binding = CheckboxField(field);
    bsn! {
        Name::new("Checkbox")
        Checkbox
        Node {
            width: Val::Px(40.),
            height: Val::Px(40.),
            border: UiRect::all(Val::Px(5.)),
            margin: UiRect::all(Val::Auto),
            border_radius: BorderRadius::all(Val::Px(4.)),
        }
        BorderColor::from(GameColor::GOLD)
        BackgroundColor(Color::NONE)
        Hovered::default()
        TabIndex(0)
        AutoDirectionalNavigation
        on(checkbox_self_update)
        binding
        on(move |change: On<ValueChange<bool>>, mut settings: ResMut<GraphicsSettings>| {
            *field(&mut settings) = change.value;
        })
        Children [
            Name::new("Checkbox Mark")
            Node {
                width: Val::Px(20.),
                height: Val::Px(20.),
                margin: UiRect::all(Val::Auto),
            }
            BackgroundColor(GameColor::GOLD)
        ]
    }
}

pub fn update_marks(
    mut cmds: Commands,
    mut settings: ResMut<GraphicsSettings>,
    boxes: Query<(Entity, &CheckboxField, Has<Checked>, &Children)>,
    mut marks: Query<&mut Visibility>,
) {
    for (id, field, checked, children) in &boxes {
        let active = *(field.0)(settings.bypass_change_detection());
        if active != checked {
            if active {
                cmds.entity(id).insert(Checked);
            } else {
                cmds.entity(id).remove::<Checked>();
            }
        }
        for &child in children {
            if let Ok(mut vis) = marks.get_mut(child) {
                *vis = if active {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
        }
    }
}

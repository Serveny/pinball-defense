use crate::{AppState, prelude::*};
use bevy::text::FontSize;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Loading), spawn_layout);
}

fn spawn_layout(mut cmds: Commands) {
    cmds.spawn((Camera2d, DespawnOnExit(AppState::Loading)));
    cmds.spawn_scene(bsn! {
        Node { border: UiRect::percent(10., 0., 25., 25.) }
        Children [
            Text("Loading...")
            TextFont { font_size: FontSize::Px(100.0) }
            TextColor({Color::WHITE})
            Node { width: Val::Percent(100.), height: Val::Percent(100.), justify_content: JustifyContent::Center }
        ]
    }).insert(DespawnOnExit(AppState::Loading));
}

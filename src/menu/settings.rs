use super::tools::{checkbox, label, scrollbar, sliders};
use crate::game::KeyboardControls;
use crate::prelude::*;
use crate::settings::{GraphicsSettings, SoundSettings};
use crate::utils::GameColor;
use bevy::camera::Hdr;
use bevy::input_focus::InputFocus;
use bevy::post_process::bloom::Bloom;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;
use bevy::ui_widgets::Button;

#[derive(States, Clone, Copy, Eq, PartialEq, Debug, Hash, Default)]
pub enum SettingsMenuState {
    #[default]
    None,
    KeyboardControls,
    Sound,
    Graphics,
}

pub fn layout(
    mut cmds: Commands,
    mut focus: ResMut<InputFocus>,
    state: Res<State<SettingsMenuState>>,
    assets: Res<PinballDefenseAssets>,
    keys: Res<KeyboardControls>,
    sound: Res<SoundSettings>,
) {
    focus.clear();
    let panel = scrollbar::panel(&mut cmds, **state);
    cmds.entity(panel).with_children(|p| match **state {
        SettingsMenuState::KeyboardControls => {
            header(p, &assets, "Keyboard");
            for (name, code) in [
                ("menu", keys.menu),
                ("flipper left", keys.flipper_left),
                ("flipper right", keys.flipper_right),
                ("charge ball starter", keys.charge_ball_starter),
                ("pause", keys.pause),
                ("toggle key ui", keys.toggle_key_ui),
                ("nudge", keys.nudge),
            ] {
                let key = format!("{code:?}").replace("Key", "");
                row(
                    p,
                    &assets,
                    name,
                    keybox(&assets, key, bevy::color::palettes::css::GRAY.into()),
                );
            }
            header(p, &assets, "Controller");
            for (action, button) in [
                ("Flipper Left", "L2"),
                ("Flipper Right", "R2"),
                ("Start", "East"),
                ("Charge / Fire", "South"),
                ("Pause", "Start"),
                ("Menu", "Start"),
            ] {
                row(
                    p,
                    &assets,
                    action,
                    keybox(&assets, button.into(), Color::NONE),
                );
            }
        }
        SettingsMenuState::Graphics => {
            let fields: [(&str, checkbox::Field); 4] = [
                ("shadows", |s| &mut s.is_shadows),
                ("hdr", |s| &mut s.is_hdr),
                ("bloom", |s| &mut s.is_bloom),
                ("fullscreen", |s| &mut s.is_fullscreen),
            ];
            for (name, field) in fields {
                row(p, &assets, name, checkbox::scene(field));
            }
        }
        SettingsMenuState::Sound => {
            row(
                p,
                &assets,
                "music volume",
                sliders::scene(sound.music_volume, |s| &mut s.music_volume),
            );
            row(
                p,
                &assets,
                "fx volume",
                sliders::scene(sound.fx_volume, |s| &mut s.fx_volume),
            );
        }
        SettingsMenuState::None => (),
    });
}

fn header(p: &mut ChildSpawnerCommands, assets: &PinballDefenseAssets, text: &str) {
    p.spawn_empty().apply_scene(bsn! {
        Node {
            width: Val::Percent(100.),
            height: Val::Px(50.),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::bottom(Val::Px(2.)),
        }
        BorderColor::from(GameColor::GOLD)
        Children [ @label(assets, text, 40., GameColor::GOLD) ]
    });
}

fn keybox(assets: &PinballDefenseAssets, key: String, background: Color) -> impl Scene {
    bsn! {
        Button
        AutoDirectionalNavigation
        Node {
            width: Val::Px(195.),
            height: Val::Px(55.),
            border: UiRect::all(Val::Px(5.)),
            margin: UiRect::all(Val::Auto),
            padding: UiRect::all(Val::Auto),
            align_content: AlignContent::Center,
            justify_content: JustifyContent::Center,
        }
        BorderColor::from(GameColor::GOLD)
        BackgroundColor({background})
        Children [ @label(assets, key, 32., GameColor::WHITE) ]
    }
}

fn row(
    p: &mut ChildSpawnerCommands,
    assets: &PinballDefenseAssets,
    text: &str,
    widget: impl Scene,
) {
    p.spawn_empty().apply_scene(bsn! {
        Name::new("UI Row")
        Node {
            display: Display::Grid,
            grid_template_columns: vec![GridTrack::px(400.), GridTrack::flex(1.), GridTrack::px(20.)],
            align_items: AlignItems::Stretch,
            border: UiRect::bottom(Val::Px(2.)),
            height: Val::Px(65.),
            width: Val::Percent(100.),
        }
        BorderColor::from(GameColor::GRAY)
        BackgroundColor(GameColor::BACKGROUND)
        Children [
            Node { margin: UiRect::all(Val::Auto) }
            @label(assets, text, 40., GameColor::WHITE)
            --
            Node { width: Val::Percent(100.) }
            Children [ @widget ]
        ]
    });
}

pub fn on_changed_graphics_settings(
    mut cmds: Commands,
    graphics: Res<GraphicsSettings>,
    cameras: Query<(Entity, Has<Hdr>), With<Camera>>,
    mut spots: Query<&mut SpotLight>,
    mut points: Query<&mut PointLight>,
    mut blooms: Query<&mut Bloom>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
) {
    if !graphics.is_changed() {
        return;
    }
    if let Ok(mut window) = windows.single_mut()
        && window.mode != graphics.window_mode()
    {
        window.mode = graphics.window_mode();
    }
    for mut light in &mut points {
        light.shadow_maps_enabled = graphics.is_shadows;
    }
    for mut light in &mut spots {
        light.shadow_maps_enabled = graphics.is_shadows;
    }
    if let Ok((id, hdr)) = cameras.single() {
        let enabled = graphics.is_hdr || graphics.is_bloom;
        if enabled && !hdr {
            cmds.entity(id).insert(Hdr);
        } else if !enabled && hdr {
            cmds.entity(id).remove::<Hdr>();
        }
    }
    for mut bloom in &mut blooms {
        bloom.intensity = graphics.bloom_intensity();
    }
}

use super::{
    MenuAction, MenuState,
    tools::{
        label,
        menu_btn::{self, ButtonStyle},
        scrollbar,
    },
};
use crate::game::{list_saves, next_save_path, thumbnail_path};
use crate::prelude::*;
use crate::utils::GameColor;

pub fn layout(
    mut cmds: Commands,
    menu: Res<State<MenuState>>,
    assets: Res<PinballDefenseAssets>,
    mut images: ResMut<Assets<Image>>,
) {
    let saving = **menu == MenuState::SaveGame;
    let paths = list_saves();
    let panel = scrollbar::panel(&mut cmds, **menu);
    cmds.entity(panel).with_children(|p| {
        for path in &paths {
            let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Save");
            let thumbnail = image::open(thumbnail_path(path))
                .ok()
                .map(|img| images.add(Image::from_dynamic(img, true, default())))
                .unwrap_or_default();
            let path = path.to_string_lossy().into_owned();
            let action = if saving {
                MenuAction::Save(path)
            } else {
                MenuAction::Load(path)
            };
            p.spawn_empty()
                .apply_scene(entry(name, thumbnail, action, &assets));
        }
        if saving {
            p.spawn_empty().apply_scene(entry(
                "New Save",
                default(),
                MenuAction::Save(next_save_path()),
                &assets,
            ));
        } else if paths.is_empty() {
            p.spawn_empty().apply_scene(bsn! {
                Node {
                    width: Val::Percent(100.),
                    height: Val::Px(65.),
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(Val::Px(20.)),
                }
                Children [ @label(&assets, "No saves found", 40., GameColor::GRAY) ]
            });
        }
    });
}

fn entry(
    name: &str,
    thumbnail: Handle<Image>,
    action: MenuAction,
    assets: &PinballDefenseAssets,
) -> impl Scene {
    bsn! {
        @menu_btn::button(action, ButtonStyle::Primary, default(), JustifyContent::FlexStart)
        Children [
            Node {
                width: Val::Px(110.),
                height: Val::Px(55.),
                flex_shrink: 0.,
            }
            ImageNode { image: {thumbnail} }
            --
            @label(assets, name, 40., GameColor::GOLD)
        ]
    }
}

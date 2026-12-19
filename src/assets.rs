use crate::{AppState, CliArgs, prelude::*};
use bevy::gltf::{Gltf, GltfAssetLabel, GltfMesh};
use bevy_asset_loader::prelude::*;

#[derive(AssetCollection, Resource, Default)]
pub struct PinballDefenseAssets {
    #[asset(path = "models/world.glb")]
    world: Handle<Gltf>,
    #[asset(path = "models/normal_iron_cage.glb")]
    pub normal_enemy: Handle<Gltf>,
    #[asset(path = "models/boiler_golem.glb")]
    pub tank_enemy: Handle<Gltf>,
    #[asset(path = "models/speeder_enemy.glb")]
    pub speeder_enemy: Handle<Gltf>,
    #[asset(path = "textures/skybox.png")]
    pub skybox: Handle<Image>,
    #[asset(path = "fonts/hemi_head.otf")]
    pub menu_font: Handle<Font>,
    #[asset(path = "textures/extra_fields/extra_ball.png")]
    pub extra_ball_icon: Handle<Image>,
    #[asset(path = "textures/extra_fields/slow_down.png")]
    pub slow_down_icon: Handle<Image>,
    #[asset(path = "textures/extra_fields/double_damage.png")]
    pub double_upgrade_points_icon: Handle<Image>,
    #[asset(path = "textures/extra_fields/instakill.png")]
    pub insta_kill_icon: Handle<Image>,
    #[asset(path = "textures/unlock_fields/tesla_tower.png")]
    pub tesla_unlock_icon: Handle<Image>,
    #[asset(path = "textures/unlock_fields/microwave_tower.png")]
    pub microwave_unlock_icon: Handle<Image>,
}

#[derive(AssetCollection, Resource)]
pub struct PinballDefenseAudioAssets {
    #[asset(path = "audio/flipper_press", collection(typed))]
    pub flipper_press: Vec<Handle<AudioSource>>,
    #[asset(path = "audio/flipper_release", collection(typed))]
    pub flipper_release: Vec<Handle<AudioSource>>,
    #[asset(path = "audio/background_music.ogg")]
    pub background_music: Handle<AudioSource>,
    #[asset(path = "audio/ball_release.ogg")]
    pub ball_release: Handle<AudioSource>,
    #[asset(path = "audio/tower_hit", collection(typed))]
    pub tower_hit: Vec<Handle<AudioSource>>,
    #[asset(path = "audio/ball_hits_end.ogg")]
    pub ball_hits_end: Handle<AudioSource>,
    #[asset(path = "audio/ball_hits_enemy.ogg")]
    pub ball_hits_enemy: Handle<AudioSource>,
    #[asset(path = "audio/enemy_reach_end.ogg")]
    pub enemy_reach_end: Handle<AudioSource>,
    #[asset(path = "audio/tower_build.ogg")]
    pub tower_build: Handle<AudioSource>,
    #[asset(path = "audio/tower_upgrade_range.ogg")]
    pub tower_upgrade_range: Handle<AudioSource>,
    #[asset(path = "audio/ball_hits_foundation", collection(typed))]
    pub ball_hits_foundation: Vec<Handle<AudioSource>>,
    #[asset(path = "audio/ball_hits_wall", collection(typed))]
    pub ball_hits_wall: Vec<Handle<AudioSource>>,
    #[asset(path = "audio/ball_rolling.ogg")]
    pub ball_rolling: Handle<AudioSource>,
    #[asset(path = "audio/analog_counter_tick", collection(typed))]
    pub analog_counter_tick: Vec<Handle<AudioSource>>,
    #[asset(path = "audio/ball_starter_charge.ogg")]
    pub ball_starter_charge: Handle<AudioSource>,
    #[asset(path = "audio/ball_starter_fire.ogg")]
    pub ball_starter_fire: Handle<AudioSource>,
    #[asset(path = "audio/pb_menu_fade_in.ogg")]
    pub pb_menu_fade_in: Handle<AudioSource>,
    #[asset(path = "audio/pb_menu_fade_out.ogg")]
    pub pb_menu_fade_out: Handle<AudioSource>,
    #[asset(path = "audio/pb_menu_active.ogg")]
    pub pb_menu_active: Handle<AudioSource>,
}

pub fn load_assets(app: &mut App) {
    let args = app.world().resource::<CliArgs>();
    let next = if args.load.is_some() || args.save.is_some() {
        AppState::Game
    } else {
        AppState::MainMenu
    };
    app.add_loading_state(
        LoadingState::new(AppState::Loading)
            .continue_to_state(next)
            .load_collection::<PinballDefenseAssets>()
            .load_collection::<PinballDefenseAudioAssets>(),
    )
    .add_systems(OnExit(AppState::Loading), prepare_world);
}

fn prepare_world(
    mut cmds: Commands,
    args: Res<CliArgs>,
    assets: Res<PinballDefenseAssets>,
    worlds: Res<Assets<Gltf>>,
    meshes: Res<Assets<GltfMesh>>,
    server: Res<AssetServer>,
) {
    if let Some(path) = &args.load {
        crate::game::load_game(&mut cmds, path);
    }
    if let Some(world) = worlds.get(&assets.world) {
        cmds.insert_resource(PinballDefenseGltfAssets::load(world, &meshes, &server));
    } else {
        error!("Missing loaded world.glb");
        cmds.init_resource::<PinballDefenseGltfAssets>();
    }
}

macro_rules! world_assets {
    (meshes: [$($mesh:ident),* $(,)?], materials: [$($material:ident),* $(,)?]) => {
        #[derive(Resource, Default)]
        pub struct PinballDefenseGltfAssets {
            $(pub $mesh: Handle<Mesh>,)*
            $(pub $material: Handle<StandardMaterial>,)*
        }

        impl PinballDefenseGltfAssets {
            fn load(world: &Gltf, meshes: &Assets<GltfMesh>, server: &AssetServer) -> Self {
                let mesh = |name: &str| {
                    let mesh = meshes.get(world.named_meshes.get(name)?)?;
                    Some(mesh.primitives.first()?.mesh.clone())
                };
                let material = |name: &str| {
                    let handle = world.named_materials.get(name)?;
                    let index = world.materials.iter().position(|h| h == handle)?;
                    let label = GltfAssetLabel::Material { index, is_scale_inverted: false };
                    Some(server.load(format!("models/world.glb#{label}/std")))
                };
                Self {
                    $($mesh: named(stringify!($mesh), mesh),)*
                    $($material: named(stringify!($material), material),)*
                }
            }
        }
    };
}

fn named<T: Asset>(name: &str, find: impl FnOnce(&str) -> Option<Handle<T>>) -> Handle<T> {
    find(name).unwrap_or_else(|| {
        warn!("Missing world.glb asset {name}");
        Handle::default()
    })
}

world_assets! {
    meshes: [
        analog_counter_10_digit_casing, analog_counter_cylinder, point_sign,
        analog_counter_casing_2_digit, level_sign, analog_counter_10_digit_cover,
        analog_counter_2_digit_cover,
        flipper_left, flipper_right,
        pinball_menu_element,
        world_1, world_1_menu_glass,
        progress_bar, progress_bar_frame,
        radial_progress_bar, radial_progress_casing,
        road_mesh,
        extra_field, extra_field_ring,
        tower_base, tower_base_brass, tower_base_dark_iron, tower_base_ivory, mg_tower_mounting,
        mg_tower_head, mg_tower_barrels, mg_tower_trim, tesla_glass_tubes, tesla_brass_parts,
        tesla_copper_parts, tesla_gauge_face, tesla_dome,
        mw_boiler, mw_boiler_trim, mw_pipes, mw_gauges, mw_dish_assembly, mw_dish_rim,
        mw_mount_iron, mw_mount_brass, mw_mount_copper,
        foundation_lid_bottom, foundation_lid_top, foundation_ring, build_mark,
        lamp_bulb, lamp_thread,
        starter_plate, starter_spring, starter_balance_rod,
    ],
    materials: [
        analog_counter_casing_10_digit_material, analog_counter_cylinder_material,
        analog_counter_casing_2_digit_material, points_sign_material, level_sign_material,
        analog_counter_cover_material,
        flipper_material,
        pinball_menu_element_gun_material, pinball_menu_element_tesla_material,
        pinball_menu_element_microwave_material,
        world_1_material,
        road_material,
        tower_base_material, tower_base_brass_material, tower_base_dark_iron_material,
        tower_base_ivory_material, mg_tower_dark_iron_material, mg_tower_copper_material,
        mg_tower_steel_material, mg_tower_brass_material, tesla_glass_material,
        tesla_brass_material, tesla_copper_material, tesla_enamel_material,
        microwave_dark_iron_material, microwave_brass_material, microwave_copper_material,
        microwave_ivory_material,
        foundation_lid_material, foundation_ring_material, build_mark_material,
        lamp_thread_material,
        starter_plate_material, starter_spring_material, starter_balance_rod_material,
    ]
}

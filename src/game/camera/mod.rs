use self::fps::LookDirection;
use super::GameState;
use super::ball::NudgeEvent;
use super::ball_starter::{BallSpawn, BallStarterFireEndEvent, BallStarterState};
use crate::prelude::*;
use crate::settings::GraphicsSettings;
use bevy::camera::Hdr;
use bevy::core_pipeline::Skybox;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::post_process::bloom::Bloom;
use bevy::render::render_resource::{TextureViewDescriptor, TextureViewDimension};
use bevy_tweening::lens::TransformPositionLens;
use bevy_tweening::{Lens, Tween, TweenAnim};
use std::time::Duration;

mod fps;

pub fn plugin(app: &mut App) {
    app.init_state::<CameraState>()
        .add_systems(OnEnter(GameState::Init), spawn)
        .add_systems(
            Update,
            fps::move_camera.run_if(in_state(CameraState::FpsCamera)),
        )
        .add_systems(
            Update,
            (follow_starter, on_nudge_system).run_if(in_state(CameraState::Dynamic)),
        );
}

#[derive(States, Debug, Clone, Eq, PartialEq, Hash, Default)]
pub enum CameraState {
    #[default]
    Dynamic,
    FpsCamera,
}

#[derive(Component)]
pub struct PinballCamera;

fn spawn(
    mut cmds: Commands,
    assets: Res<PinballDefenseAssets>,
    images: ResMut<Assets<Image>>,
    g_setting: Res<GraphicsSettings>,
) {
    let start = Transform::from_translation(START_POS).looking_at(Vec3::ZERO, Vec3::Z);
    cmds.spawn((
        Name::new("Camera"),
        PinballCamera,
        start,
        Camera3d::default(),
        Tonemapping::TonyMcMapface,
        Bloom {
            intensity: g_setting.bloom_intensity(),
            ..default()
        },
        IsDefaultUiCamera,
        Skybox {
            image: Some(assets.skybox.clone()),
            brightness: 1600.,
            rotation: Quat::from_rotation_x(90.),
        },
        EnvironmentMapLight {
            diffuse_map: assets.skybox.clone(),
            specular_map: assets.skybox.clone(),
            intensity: 3200.,
            ..default()
        },
        LookDirection::default(),
        tracking_shot((START_POS, LOOK_POS), (CAM_LOW_POS, LOOK_POS), 4),
        Hdr,
    ));
    place_skybox(assets, images);
}

const START_POS: Vec3 = Vec3::new(2.9, 1.8, 1.9);
const LOOK_POS: Vec3 = Vec3::new(0.7, 0., 0.);
const CAM_LOW_POS: Vec3 = Vec3::new(1.9, 0., 0.9);
type View = (Vec3, Vec3);
struct CamTransformLens {
    start: View,
    end: View,
}

impl Lens<Transform> for CamTransformLens {
    fn lerp(&mut self, mut target: Mut<Transform>, ratio: f32) {
        target.translation = self.start.0.lerp(self.end.0, ratio);
        target.look_at(self.start.1.lerp(self.end.1, ratio), Vec3::Z);
    }
}

fn tracking_shot(start: View, end: View, seconds: u64) -> TweenAnim {
    TweenAnim::new(Tween::new(
        EaseFunction::CubicOut,
        Duration::from_secs(seconds),
        CamTransformLens { start, end },
    ))
}

fn follow_starter(
    mut cmds: Commands,
    camera: Single<Entity, With<PinballCamera>>,
    starter: Res<State<BallStarterState>>,
    mut fired: MessageReader<BallStarterFireEndEvent>,
    spawn: Res<BallSpawn>,
) {
    let table = (CAM_LOW_POS, LOOK_POS);
    let launcher = (Vec3::new(1.7, 0.9, 1.4), spawn.0);
    if starter.is_changed() && *starter == BallStarterState::Charge {
        cmds.entity(*camera)
            .insert(tracking_shot(table, launcher, 1));
    } else if fired.read().next().is_some() {
        cmds.entity(*camera)
            .insert(tracking_shot(launcher, table, 1));
    }
}

fn on_nudge_system(
    mut cmds: Commands,
    mut evr: MessageReader<NudgeEvent>,
    q_cam: Query<(Entity, &Transform), With<PinballCamera>>,
) {
    if evr.read().next().is_none() {
        return;
    }
    let Ok((cam, transform)) = q_cam.single() else {
        return;
    };
    let pos = transform.translation;
    let left = pos + Vec3::new(0., -0.05, 0.);
    let right = pos + Vec3::new(0., 0.05, 0.);
    let step = |start, end| {
        Tween::new(
            EaseFunction::QuadraticInOut,
            Duration::from_millis(60),
            TransformPositionLens { start, end },
        )
    };
    let shake = step(pos, left)
        .then(step(left, right))
        .then(step(right, pos));
    cmds.entity(cam).insert(TweenAnim::new(shake));
}

// NOTE: PNGs do not have any metadata that could indicate they contain a cubemap texture,
// so they appear as one texture. The following code reconfigures the texture as necessary.
fn place_skybox(assets: Res<PinballDefenseAssets>, mut images: ResMut<Assets<Image>>) {
    let Some(mut image) = images.get_mut(&assets.skybox) else {
        error!("Skybox image not found");
        return;
    };
    if image.texture_descriptor.array_layer_count() == 1 {
        // Read the layer count into a local first so we don't hold an
        // immutable borrow of `image` while calling a `&mut self` method.
        let layers = image.texture_descriptor.size.height / image.texture_descriptor.size.width;
        if let Err(e) = image.reinterpret_stacked_2d_as_array(layers) {
            error!("Failed to reinterpret skybox as array: {e}");
        }
        image.texture_view_descriptor = Some(TextureViewDescriptor {
            dimension: Some(TextureViewDimension::Cube),
            ..default()
        });
    }
}

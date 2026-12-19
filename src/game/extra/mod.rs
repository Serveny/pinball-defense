mod charge;
pub(crate) mod effects;
mod field;
mod fx;

pub use effects::ActiveEffects;
pub(super) use field::field_sensor;
pub use field::spawn_fields;

use super::{GameState, events_active};
use crate::prelude::*;
use bevy::color::palettes::css::{BLUE, GOLD, ORANGE, RED};

pub fn plugin(app: &mut App) {
    app.add_message::<ExtraFieldFireEvent>()
        .add_message::<ExtraFieldUnlockEvent>()
        .init_resource::<ActiveEffects>()
        .init_resource::<fx::ExtraFxAssets>()
        .add_systems(OnEnter(GameState::Init), init_resources)
        .add_systems(
            Update,
            (
                field::update_fields_system,
                charge::on_charge_system,
                charge::on_fire_system,
                field::button_press_system,
                effects::on_extra_field_fire_system.after(charge::on_fire_system),
            )
                .run_if(events_active),
        )
        .add_systems(
            Update,
            (
                field::sync_effects_system,
                fx::spawn_effects_system,
                fx::toggle_fx_system,
            )
                .run_if(in_state(GameState::Ingame)),
        );
}

fn init_resources(mut cmds: Commands) {
    cmds.insert_resource(ActiveEffects::default());
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExtraFieldKind {
    ExtraBall,
    SlowDown,
    DoubleUpgradePoints,
    InstaKill,
}

impl ExtraFieldKind {
    pub fn color(self) -> Color {
        match self {
            Self::ExtraBall => GOLD.into(),
            Self::SlowDown => BLUE.into(),
            Self::DoubleUpgradePoints => ORANGE.into(),
            Self::InstaKill => RED.into(),
        }
    }

    pub fn hits_needed(self) -> u32 {
        match self {
            Self::ExtraBall => 12,
            Self::SlowDown => 4,
            Self::DoubleUpgradePoints => 8,
            Self::InstaKill => 16,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ExtraBall => "EXTRA BALL FIELD",
            Self::SlowDown => "SLOW-DOWN FIELD",
            Self::DoubleUpgradePoints => "DOUBLE UPGRADE POINTS FIELD",
            Self::InstaKill => "INSTA-KILL FIELD",
        }
    }

    pub fn icon(self, tex: &PinballDefenseAssets) -> &Handle<Image> {
        match self {
            Self::ExtraBall => &tex.extra_ball_icon,
            Self::SlowDown => &tex.slow_down_icon,
            Self::DoubleUpgradePoints => &tex.double_upgrade_points_icon,
            Self::InstaKill => &tex.insta_kill_icon,
        }
    }
}

#[derive(Message)]
pub struct ExtraFieldFireEvent(pub ExtraFieldKind);

#[derive(Message)]
pub struct ExtraFieldUnlockEvent(pub ExtraFieldKind);

const KINDS: [ExtraFieldKind; 4] = [
    ExtraFieldKind::ExtraBall,
    ExtraFieldKind::SlowDown,
    ExtraFieldKind::DoubleUpgradePoints,
    ExtraFieldKind::InstaKill,
];

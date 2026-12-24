#![allow(clippy::type_complexity, reason = "bevy queries get big")]
#![allow(clippy::too_many_arguments, reason = "bevy functions also get big")]
#![allow(async_fn_in_trait, reason = "allowed if in your own code only")]
#![allow(
    internal_features,
    reason = "its fine if we need to update the code, its not a library"
)]
#![feature(gen_blocks)]
#![feature(nonpoison_rwlock)]
#![feature(sync_nonpoison)]
#![feature(nonzero_internals)]
#![feature(str_as_str)]
#![feature(integer_widen_truncate)]
#![feature(anonymous_lifetime_in_impl_trait)]

pub mod audio;
pub mod debug;
pub mod game;
pub mod macros;
pub mod main_menu;
pub mod math;
pub mod physics;
pub mod prelude;
pub mod registry;
pub mod state;
pub mod ui;

use crate::prelude::*;

/// Physics update rate
pub const PHYSICS_HZ: f64 = 60.;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    // We want to intercept the exit so that we can save settings.
                    exit_condition: bevy::window::ExitCondition::DontExit,

                    primary_window: Some(Window {
                        title: "platformer".into(),
                        name: Some("platformer".into()),
                        position: WindowPosition::Centered(MonitorSelection::Current),
                        composite_alpha_mode: bevy::window::CompositeAlphaMode::PreMultiplied,
                        transparent: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest())
                .set(bevy::audio::AudioPlugin {
                    default_spatial_scale: bevy::audio::SpatialScale::new_2d(
                        1. / (TILE_SIZE_F * 15.),
                    ),
                    ..default()
                }),
            audio::AudioPlugin,
            bevy::settings::SettingsPlugin::new("dev.dooshii.platformer"),
            game::GamePlugin,
            ui::UiPlugin,
            physics::PhysicsPlugin,
            debug::DebugPlugin,
            main_menu::MainMenuPlugin,
            state::StatePlugin,
        ))
        .insert_resource(Time::<Fixed>::from_duration(Duration::from_secs_f64(
            1. / PHYSICS_HZ,
        )))
        .add_systems(Update, on_window_close)
        .run();
}

fn on_window_close(
    mut close: MessageReader<bevy::window::WindowCloseRequested>,
    mut commands: Commands,
) {
    // Save settings immediately, then quit.
    if close.read().next().is_some() {
        commands.queue(bevy::settings::SaveSettingsSync::Always);
        commands.write_message(AppExit::Success);
    }
}

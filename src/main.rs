#![allow(clippy::type_complexity, reason = "bevy queries get big")]
#![feature(gen_blocks)]
#![feature(get_mut_unchecked)]

mod debug;
mod level;
mod macros;
mod math;
mod physics;
mod prelude;
mod ui;

use crate::prelude::*;

/// Physics update rate
pub const PHYSICS_HZ: f64 = 60.;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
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
            }),
            bevy::settings::SettingsPlugin::new("dev.dooshii.platformer"),
            level::LevelPlugin,
            ui::UiPlugin,
            physics::PhysicsPlugin,
            debug::DebugPlugin,
        ))
        .insert_resource(Time::<Fixed>::from_duration(
            std::time::Duration::from_secs_f64(1. / PHYSICS_HZ),
        ))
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

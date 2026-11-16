mod debug;
mod level;
mod macros;
mod math;
mod prelude;
mod ui;

#[allow(unused_imports)]
#[cfg(debug_assertions)]
#[allow(clippy::single_component_path_imports)]
use bevy_dylib;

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
                    title: "Platformer".into(),
                    name: Some("Platformer".into()),
                    position: WindowPosition::Centered(MonitorSelection::Current),
                    composite_alpha_mode: bevy::window::CompositeAlphaMode::PreMultiplied,
                    transparent: true,
                    ..default()
                }),
                ..default()
            }),
            bevy::settings::SettingsPlugin::new("dev.dooshii.platformer"),
            PhysicsPlugins::new(FixedUpdate).set(PhysicsInterpolationPlugin::interpolate_all()),
            level::LevelPlugin,
            ui::UiPlugin,
            // Note: this changes all systems. leave it last.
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

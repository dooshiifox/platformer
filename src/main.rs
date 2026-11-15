mod debug;
mod prelude;

#[allow(unused_imports)]
#[cfg(debug_assertions)]
#[allow(clippy::single_component_path_imports)]
use bevy_dylib;

use crate::prelude::*;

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
            debug::DebugPlugin,
            bevy::settings::SettingsPlugin::new("dev.dooshii.platformer"),
            PhysicsPlugins::default(),
        ))
        .insert_resource(ClearColor(Color::srgba(0., 0., 0., 0.)))
        .add_systems(Startup, setup_camera)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((Camera2d,));
}

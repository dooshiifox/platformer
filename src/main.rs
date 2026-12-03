#![allow(clippy::type_complexity, reason = "bevy queries get big")]
#![allow(async_fn_in_trait, reason = "allowed if in your own code only")]
#![feature(gen_blocks)]
#![feature(ptr_cast_slice)]
#![feature(nonpoison_rwlock)]
#![feature(sync_nonpoison)]

mod debug;
mod helper_types;
mod level;
mod macros;
mod main_menu;
mod math;
mod physics;
mod player;
mod prelude;
mod state;
mod ui;

use crate::prelude::*;

/// Physics update rate
pub const PHYSICS_HZ: f64 = 60.;

fn main() {
    level::entity::GameEntityRegistry::register_all();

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
            player::PlayerPlugin,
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

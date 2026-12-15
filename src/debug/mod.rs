mod colliders;
mod dog_keyboard;

use crate::{physics::position::PixelAlign, prelude::*};
use bevy::dev_tools::fps_overlay::{FpsOverlayConfig, FpsOverlayPlugin, FrameTimeGraphConfig};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

pub struct DebugPlugin;
impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(DebugFlag(cfg!(debug_assertions)))
            .add_systems(
                Update,
                (
                    DebugFlag::toggle,
                    DebugFlag::update_externals
                        .run_if(resource_changed::<DebugFlag>)
                        .before(bevy::dev_tools::fps_overlay::FpsOverlaySystems::Customize),
                    DebugFlag::show_hide,
                )
                    .chain(),
            )
            .add_plugins((
                FpsOverlayPlugin {
                    config: FpsOverlayConfig {
                        text_config: TextFont {
                            // Here we define size of our overlay
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        text_color: Color::srgb(0.0, 1.0, 1.0),
                        refresh_interval: core::time::Duration::from_millis(300),
                        enabled: false,
                        frame_time_graph_config: FrameTimeGraphConfig {
                            enabled: false,
                            // The minimum acceptable fps
                            min_fps: 30.0,
                            // The target fps
                            target_fps: 120.0,
                        },
                    },
                },
                EguiPlugin::default(),
                WorldInspectorPlugin::new().run_if(DebugFlag::is_enabled),
                colliders::DebugCollidersPlugin,
            ))
            .register_type::<PixelAlign>();

        #[cfg(debug_assertions)]
        {
            app.add_systems(Startup, dog_keyboard::game_layer_on_startup)
                .add_systems(
                    Update,
                    dog_keyboard::close_game_dog
                        .after(bevy::app::TerminalCtrlCHandlerPlugin::exit_on_flag),
                );
        }
    }

    fn finish(&self, app: &mut App) {
        #[cfg(debug_assertions)]
        {
            use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};
            app.configure_schedules(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Warn,
                // use_shortnames: false,
                ..default()
            });
        }
    }
}

resource!(
    /// Whether debug mode is currently enabled in the project.
    #[derive(Copy, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct DebugFlag(pub bool);
);
impl DebugFlag {
    fn is_enabled(res: Option<Res<DebugFlag>>) -> bool {
        res.is_some_and(|x| x.0)
    }

    fn toggle(keyboard: Res<ButtonInput<KeyCode>>, mut flag: ResMut<DebugFlag>) {
        if keyboard.just_pressed(KeyCode::KeyD) {
            flag.0 = !flag.0;
        }
    }

    fn update_externals(flag: Res<DebugFlag>, mut fps: ResMut<FpsOverlayConfig>) {
        fps.frame_time_graph_config.enabled = flag.0;
    }

    fn show_hide(flag: Res<DebugFlag>, mut hideable: Query<&mut Visibility, With<DebugHideable>>) {
        for mut visibility in hideable.iter_mut() {
            *visibility = if **flag {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }
}

component!(
    /// Only render the element when the [`DebugFlag`] flag is enabled.
    pub struct DebugHideable;
);

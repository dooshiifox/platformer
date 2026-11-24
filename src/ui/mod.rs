use crate::{level::TILE_SIZE, prelude::*};

pub const GAME_SIZE: Vec2 = vec2(40. * TILE_SIZE as f32, 18. * TILE_SIZE as f32);
pub const ASPECT_RATIO: f32 = GAME_SIZE.x / GAME_SIZE.y;
pub const CAMERA_DECAY_RATE: f32 = 3.;

pub struct UiPlugin;
impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera)
            .add_systems(
                PostUpdate,
                (update_camera_and_ui, update_camera_zoom)
                    .chain()
                    .before(TransformSystems::Propagate),
            )
            .insert_resource(ClearColor(Color::srgb(0.5, 0.5, 0.5)));
    }
}

component!(
    /// A single wrapper for all UI in the game.
    pub struct Ui;
);

pub fn setup_camera(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    const BORDER_SIZE: f32 = 1_000_000f32;
    let mesh = meshes.add(bevy::prelude::Rectangle::from_length(BORDER_SIZE));
    let material = materials.add(Color::srgb(0., 0., 0.));

    commands.spawn((
        Name::new("ui"),
        Ui,
        Transform::default(),
        Visibility::default(),
        children![
            Camera2d,
            // Left border
            (
                Name::new("left border"),
                Transform::from_translation(vec3(-(BORDER_SIZE + GAME_SIZE.x) / 2., 0., 999.)),
                Mesh2d(mesh.clone()),
                MeshMaterial2d(material.clone()),
            ),
            // Right border
            (
                Name::new("right border"),
                Transform::from_translation(vec3((BORDER_SIZE + GAME_SIZE.x) / 2., 0., 999.)),
                Mesh2d(mesh.clone()),
                MeshMaterial2d(material.clone()),
            ),
            // Top border
            (
                Name::new("top border"),
                Transform::from_translation(vec3(0., (BORDER_SIZE + GAME_SIZE.y) / 2., 999.)),
                Mesh2d(mesh.clone()),
                MeshMaterial2d(material.clone()),
            ),
            // Bottom border
            (
                Name::new("bottom border"),
                Transform::from_translation(vec3(0., -(BORDER_SIZE + GAME_SIZE.y) / 2., 999.)),
                Mesh2d(mesh),
                MeshMaterial2d(material),
            )
        ],
    ));
}

/// Update the camera position by tracking the player
fn update_camera_and_ui(mut ui: Single<&mut Transform, With<Ui>>, time: Res<Time>) {
    let move_to = Vec3::ZERO.with_z(ui.translation.z);
    ui.translation
        .smooth_nudge(&move_to, CAMERA_DECAY_RATE, time.delta_secs());
}

/// Update the camera so that its zoomed out enough to fit everything on screen
fn update_camera_zoom(mut camera: Single<&mut Transform, With<Camera2d>>, window: Single<&Window>) {
    let mut w = window.width();
    let h = window.height();
    let ratio = w / h;

    if ratio > ASPECT_RATIO {
        // width too big
        w = h * ASPECT_RATIO;
    }
    let scale = GAME_SIZE.x / w;

    // scale the game down to fit the window.
    // basically css contain
    camera.scale = vec3(scale, scale, 1.);
}

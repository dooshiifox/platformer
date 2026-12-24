pub mod text;

use bevy::asset::io::embedded::GetAssetServer;

use crate::prelude::*;

pub const GAME_SIZE: Vec2 = vec2(40. * TILE_SIZE_F, 20. * TILE_SIZE_F);
pub const ASPECT_RATIO: f32 = GAME_SIZE.x / GAME_SIZE.y;

pub struct UiPlugin;
impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        let text_fonts = TextFonts::init(app.get_asset_server());
        app.insert_resource(Zoom(1.0))
            .add_systems(Startup, setup_camera)
            .add_systems(
                PostUpdate,
                (
                    update_camera_and_ui.run_in_level_physics(),
                    update_camera_zoom,
                )
                    .chain()
                    .before(TransformSystems::Propagate),
            )
            .insert_resource(ClearColor(Color::srgb(0.5, 0.5, 0.5)))
            .insert_resource(text_fonts);
    }
}

resource!(
    /// The main zoom level of the game.
    /// - `< 1.0` zooms in the camera, making objects larger
    /// - `1.0` is the base zoom level.
    /// - `> 1.0` zooms out the camera, making objects smaller
    pub struct Zoom(pub f32);
);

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
            (
                Camera2d,
                UiPickingCamera,
                // not sure why it needs to be negative but this is how im
                // getting it to play on the correct ear.
                SpatialListener::new(-TILE_SIZE_F)
            ),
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
pub fn update_camera_and_ui(
    mut ui: Single<&mut Transform, With<Ui>>,
    players: Query<&Transform, (With<Player>, Without<Ui>)>,
) {
    let Some(player_pos) = players.iter().next() else {
        return;
    };
    const TOLERANCE: Vec2 = vec2(TILE_SIZE_F * 5., TILE_SIZE_F * 4.);
    let difference = player_pos.translation - ui.translation;
    let target_x = (difference.x.abs() - TOLERANCE.x).max(0.) * difference.x.signum();
    let target_y = (difference.y.abs() - TOLERANCE.y).max(0.) * difference.y.signum();
    let move_to = vec2(target_x, target_y);
    ui.translation += move_to.extend(0.);
}

/// Update the camera so that its zoomed out enough to fit everything on screen
fn update_camera_zoom(
    mut ui: Single<&mut Transform, (With<Ui>, Without<Camera>)>,
    mut camera: Single<&mut Transform, (Without<Ui>, With<Camera>)>,
    window: Single<&Window>,
    zoom: Res<Zoom>,
) {
    let zoom = **zoom;
    let mut w = window.width();
    let h = window.height();
    let ratio = w / h;

    if ratio > ASPECT_RATIO {
        // width too big
        w = h * ASPECT_RATIO;
    }
    let scale = GAME_SIZE.x / w;

    let ui_scale = zoom;
    let cam_scale = scale;
    ui.scale = vec3(ui_scale, ui_scale, 1.);
    camera.scale = vec3(cam_scale, cam_scale, 1.);
}

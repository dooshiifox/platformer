use bevy::{
    asset::{AssetPath, embedded_asset, embedded_path},
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use crate::prelude::*;

pub struct EditorGridPlugin;
impl Plugin for EditorGridPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "grid_material.wesl");
        app.add_plugins(Material2dPlugin::<GridMaterial>::default())
            .add_systems(OnEnterEditor, spawn_grid)
            .add_systems(Update, update_grid)
            .add_systems(OnExitEditor, despawn_grid);
    }
}

component!(
    /// A marker for the background grid
    #[require(Position, Depth::EditorGrid)]
    pub struct EditorGrid;
);

pub fn spawn_grid(
    mut commands: Commands,
    level: Single<Entity, With<crate::game::level::LevelParent>>,
    camera: Single<(&GlobalTransform, &Camera)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<GridMaterial>>,
) {
    let size = TileCoords(ivec2(50, 50));
    let mesh = meshes.add(bevy::shape::Rectangle::from_size(
        size.to_pixel_position().as_raw(),
    ));

    let zero_zero_in_viewport = camera
        .1
        .world_to_viewport(camera.0, vec3(0., 0., 0.))
        .unwrap();
    let one_one_in_viewport = camera
        .1
        .world_to_viewport(camera.0, vec3(1., 1., 0.))
        .unwrap();
    let scale = (one_one_in_viewport - zero_zero_in_viewport).abs();
    info!(?scale);
    let material = materials.add(GridMaterial { scale });

    commands.spawn((
        ChildOf(level.entity()),
        EditorGrid,
        Mesh2d(mesh),
        MeshMaterial2d(material),
    ));
}

pub fn update_grid(
    mut grids: Query<&mut Position, With<EditorGrid>>,
    camera: Single<&GlobalTransform, With<Camera>>,
) {
    let position = Position::new(camera.translation().xy());
    for mut grid_pos in grids.iter_mut() {
        *grid_pos = position;
    }
}

pub fn despawn_grid(mut commands: Commands, grids: Query<Entity, With<EditorGrid>>) {
    for grid in grids {
        commands.entity(grid).despawn();
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct GridMaterial {
    #[uniform(0)]
    scale: Vec2,
}
impl Material2d for GridMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("grid_material.wesl")).with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

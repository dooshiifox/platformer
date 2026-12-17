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
    let size = TileCoords(ivec2(1, 1));
    let mesh = meshes.add(bevy::shape::Rectangle::from_size(
        size.to_pixel_position().as_raw(),
    ));
    let material = materials.add(GridMaterial {
        unit_size: physical_size_of_one_unit(camera.1, camera.0),
    });

    commands.spawn((
        ChildOf(level.entity()),
        EditorGrid,
        Mesh2d(mesh),
        MeshMaterial2d(material),
        Transform::from_scale(vec3(1., 1., 1.)),
    ));
}

pub fn physical_size_of_one_unit(camera: &Camera, transform: &GlobalTransform) -> Vec2 {
    let zero_zero_in_viewport = camera
        .world_to_viewport(transform, vec3(0., 0., 0.))
        .unwrap();
    let one_one_in_viewport = camera
        .world_to_viewport(transform, vec3(1., 1., 0.))
        .unwrap();
    (one_one_in_viewport - zero_zero_in_viewport).abs()
}

pub fn update_grid(
    mut grids: Query<
        (&mut Transform, &mut Position, &MeshMaterial2d<GridMaterial>),
        With<EditorGrid>,
    >,
    mut materials: ResMut<Assets<GridMaterial>>,
    camera: Single<(&GlobalTransform, &Camera)>,
    mut prev_unit_size: Local<Vec2>,
) {
    let position = Position::new(camera.0.translation().xy());
    let display_size = camera.1.logical_viewport_rect().unwrap();
    let scale = (display_size.size() * 1.5).extend(1.);
    let unit_size = physical_size_of_one_unit(camera.1, camera.0);

    for (mut transform, mut pos, material) in grids.iter_mut() {
        transform.scale = scale;
        *pos = position;
        if *prev_unit_size != unit_size
            && let Some(mut material) = materials.get_mut(&material.0)
        {
            material.unit_size = unit_size;
        }
    }

    *prev_unit_size = unit_size;
}

pub fn despawn_grid(mut commands: Commands, grids: Query<Entity, With<EditorGrid>>) {
    for grid in grids {
        commands.entity(grid).despawn();
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct GridMaterial {
    #[uniform(0)]
    unit_size: Vec2,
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

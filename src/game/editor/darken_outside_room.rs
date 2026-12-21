use bevy::{
    asset::{AssetPath, embedded_asset, embedded_path},
    render::{render_resource::AsBindGroup, storage::ShaderBuffer},
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use crate::{game::level::LevelParent, prelude::*};

pub struct EditorDarkenOutsideRoomPlugin;
impl Plugin for EditorDarkenOutsideRoomPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "darken_outside_room_material.wesl");
        app.add_plugins(Material2dPlugin::<DarkenOutsideRoomMaterial>::default())
            .add_systems(OnEnterEditor, spawn_material)
            .add_systems(Update, (update_material, resize_material))
            .add_systems(OnExitEditor, despawn_material);
    }
}

component!(
    /// A marker for a material that darkens any pixels outside of a room.
    #[require(Position, Depth::DarkenedBackgroundOutsideRoom)]
    pub struct EditorDarkenOutsideRoom;
);

pub fn spawn_material(
    mut commands: Commands,
    level: Single<(Entity, &LevelParent)>,
    levels: Res<Assets<Level>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<DarkenOutsideRoomMaterial>>,
    mut shader_buffers: ResMut<Assets<ShaderBuffer>>,
) {
    let size = TileCoords(ivec2(1, 1));
    let mesh = meshes.add(bevy::shape::Rectangle::from_size(
        size.to_pixel_position().as_raw(),
    ));

    let level_entity = level.0;
    let Some(level): Option<&Level> = levels.get(&level.1.0) else {
        return;
    };
    let rooms = level
        .rooms
        .iter()
        .map(|(_, r)| ivec4(r.left(), r.top(), r.right(), r.bottom()))
        .collect::<Vec<IVec4>>();
    let rooms = shader_buffers.add(ShaderBuffer::new(rooms, default()));

    let material = materials.add(DarkenOutsideRoomMaterial { rooms });

    commands.spawn((
        ChildOf(level_entity),
        EditorDarkenOutsideRoom,
        Mesh2d(mesh),
        MeshMaterial2d(material),
        Transform::from_scale(vec3(1., 1., 1.)),
    ));
}

pub fn resize_material(
    mut entities: Query<(&mut Transform, &mut Position), With<EditorDarkenOutsideRoom>>,
    camera: Single<(&GlobalTransform, &Camera)>,
) {
    let position = Position::new(camera.0.translation().xy());
    let display_size = camera.1.logical_viewport_rect().unwrap();
    let scale = (display_size.size() * 1.5).extend(1.);

    for (mut transform, mut pos) in entities.iter_mut() {
        transform.scale = scale;
        *pos = position;
    }
}

pub fn update_material(
    entities: Query<(&MeshMaterial2d<DarkenOutsideRoomMaterial>,), With<EditorDarkenOutsideRoom>>,
    materials: Res<Assets<DarkenOutsideRoomMaterial>>,
    mut shader_buffers: ResMut<Assets<ShaderBuffer>>,
    level: Single<&LevelParent>,
    levels: Res<Assets<Level>>,
    mut prev_rooms: Local<Vec<IVec4>>,
    mut asset_events: MessageReader<AssetEvent<Level>>,
) {
    if !asset_events.read().any(|e| {
        matches!(
            e,
            AssetEvent::Modified {
                id
            } if id == &level.0.id()
        )
    }) && !prev_rooms.is_empty()
    {
        // no changes to the rooms
        return;
    }
    asset_events.clear();

    let Some(level): Option<&Level> = levels.get(&level.0) else {
        return;
    };
    let rooms = level
        .rooms
        .iter()
        .map(|(_, r)| ivec4(r.left(), r.top(), r.right(), r.bottom()))
        .collect::<Vec<IVec4>>();
    if rooms == *prev_rooms {
        return;
    }

    for material in entities.iter() {
        if let Some(material) = materials.get(material.0)
            && let Some(mut shader_buffer) = shader_buffers.get_mut(&material.rooms)
        {
            shader_buffer.clear();
            shader_buffer.extend_from_slice(&rooms);
        }
    }

    *prev_rooms = rooms;
}

pub fn despawn_material(
    mut commands: Commands,
    entities: Query<Entity, With<EditorDarkenOutsideRoom>>,
) {
    for mesh in entities {
        commands.entity(mesh).despawn();
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DarkenOutsideRoomMaterial {
    #[storage(0, read_only)]
    rooms: Handle<ShaderBuffer>,
}
impl Material2d for DarkenOutsideRoomMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("darken_outside_room_material.wesl"))
                .with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

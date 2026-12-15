pub mod picking;

use crate::{
    game::level::{LevelParent, RoomParent, room::FgTiles, tilemap::Tilemap},
    prelude::*,
};

pub struct EditorPlugin;
impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlaceBlockMessage>()
            .add_systems(
                Update,
                (
                    toggle_editor
                        .run_in_level()
                        .after(super::level::progress_from_loading),
                    show_grid.run_in_editor().after(toggle_editor),
                    place_blocks.before(Tilemap::update),
                ),
            )
            .add_systems(
                OnEnterEditor,
                (add_level_observers, EditorPickable::on_enter_editor),
            )
            .add_systems(OnExitEditor, EditorPickable::on_leave_editor)
            // .add_systems(OnExitEditor, cleanup_ghost_blocks)
            .add_plugins(picking::RegionPickingPlugin)
            .add_observer(stop_placing_blocks.run_in_editor());
    }
}

fn toggle_editor(
    keyboard: Res<ButtonInput<KeyCode>>,
    cur_state: Res<State<LevelState>>,
    mut next_state: ResMut<NextState<LevelState>>,
) {
    if !keyboard.any_just_pressed([KeyCode::KeyM]) {
        return;
    }

    if cur_state.get() == &LevelState::Editing {
        next_state.set(LevelState::Playing);
    } else if cur_state.get() == &LevelState::Playing {
        next_state.set(LevelState::Editing);
    }
}

fn show_grid(mut gizmos: Gizmos, camera: Single<&GlobalTransform, With<Camera>>) {
    gizmos.grid_2d(
        vec2(TILE_SIZE_F / 2., TILE_SIZE_F / 2.)
            + (camera.translation().xy() / TILE_SIZE_F).round() * TILE_SIZE_F,
        uvec2(60, 40),
        vec2(TILE_SIZE_F, TILE_SIZE_F),
        Color::BLACK,
    );
}

component!(
    /// An entity only pickable when the level is in editing mode.
    ///
    /// This has the side-effect that when the editing mode is toggle on and
    /// off, the `PointerEnter` and `PointerLeave` events get triggered.
    /// Note that for `leave`, don't have `.run_in_editor()`.
    #[require(Pickable, PickableRegion::Component)]
    pub struct EditorPickable;
);
impl EditorPickable {
    pub fn on_enter_editor(mut pickables: Query<&mut Pickable, With<EditorPickable>>) {
        pickables.par_iter_mut().for_each(|mut pickable| {
            pickable.should_block_lower = true;
            pickable.is_hoverable = true;
        });
    }

    pub fn on_leave_editor(mut pickables: Query<&mut Pickable, With<EditorPickable>>) {
        pickables.par_iter_mut().for_each(|mut pickable| {
            pickable.should_block_lower = false;
            pickable.is_hoverable = false;
        });
    }
}

fn add_level_observers(
    mut commands: Commands,
    levels: Query<Entity, (With<LevelParent>, Without<Pickable>)>,
) {
    for level in levels {
        commands
            .entity(level)
            .observe(spawn_ghost_block.run_in_editor())
            .observe(update_ghost_block.run_in_editor())
            .observe(start_placing_blocks.run_in_editor())
            .observe(move_place_blocks.run_in_editor())
            .observe(despawn_ghost_blocks)
            .insert((
                EditorPickable,
                PickableRegion::Custom(Collider::rectangle(1000000., 1000000.)),
            ));
    }
}

component!(
    /// A marker for the entity used to indicate where a block will be placed.
    pub struct EditorGhostBlock;
);

fn spawn_ghost_block(
    event: On<PointerEnter>,
    mut commands: Commands,
    level: Single<Entity, With<LevelParent>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mesh = meshes.add(bevy::prelude::Rectangle::new(TILE_SIZE_F, TILE_SIZE_F));
    let material = materials.add(Color::srgba(1., 1., 1., 0.1));

    commands.spawn((
        Position::new(event.hit.position.unwrap_or_default().xy()).tile_aligned(),
        Depth::FgTileGhostBlock,
        Mesh2d(mesh),
        MeshMaterial2d::<ColorMaterial>(material),
        EditorGhostBlock,
        ChildOf(level.entity()),
    ));
}
fn update_ghost_block(
    event: On<PointerMove>,
    mut existing_ghosts: Query<&mut Position, With<EditorGhostBlock>>,
) {
    for mut pos in existing_ghosts.iter_mut() {
        *pos = Position::new(event.hit.position.unwrap_or_default().xy()).tile_aligned();
    }
}
fn despawn_ghost_blocks(
    _event: On<PointerLeave>,
    mut commands: Commands,
    existing_ghosts: Query<Entity, With<EditorGhostBlock>>,
) {
    for entity in existing_ghosts {
        commands.entity(entity).despawn();
    }
}

fn start_placing_blocks(
    event: On<PointerPress>,
    levels: Res<Assets<Level>>,
    level: Single<&LevelParent>,
    mut state: ResMut<NextState<EditState>>,
    mut writer: MessageWriter<PlaceBlockMessage>,
) {
    if event.button != PointerButton::Primary {
        return;
    }
    let pos: Position = event.hit.position.unwrap().xy().into();

    let Some(level): Option<&Level> = levels.get(&level.0) else {
        return;
    };
    // is the item below the cursor part of a room?
    // if so, should we start deleting or placing blocks?
    let Some((_, room)) = level.room_at(pos) else {
        return;
    };
    let is_air = room.get(pos.to_tile_coords()) == 0;
    let tile_to_place = if is_air { 1 } else { 0 };
    writer.write(PlaceBlockMessage {
        pos: pos.to_tile_coords(),
        block: tile_to_place,
    });
    state.set(EditState::PlacingBlocks(tile_to_place))
}
fn move_place_blocks(
    event: On<PointerMove>,
    state: Res<State<EditState>>,
    mut last_position: Local<Position>,
    mut writer: MessageWriter<PlaceBlockMessage>,
) {
    let pos = Position::new(event.hit.position.unwrap_or_default().xy());
    let EditState::PlacingBlocks(block) = state.get() else {
        *last_position = pos;
        return;
    };

    // this could be optimised but i cant be bothered ngl
    /// A placement will be made every n pixels travelled between last frame and
    /// this frame
    const PIXELS_TO_CHECK: f32 = 4.;
    let difference = pos - *last_position;
    if difference != Position::new(vec2(0., 0.)) {
        let steps = (difference.length() / PIXELS_TO_CHECK) as usize;
        let step_distance = difference / (steps as f32);
        let mut interpolated_pos = *last_position;
        for _ in 0..steps {
            writer.write(PlaceBlockMessage {
                pos: interpolated_pos.to_tile_coords(),
                block: *block,
            });
            interpolated_pos += step_distance;
        }
    }

    writer.write(PlaceBlockMessage {
        pos: pos.to_tile_coords(),
        block: *block,
    });

    *last_position = pos;
}
fn stop_placing_blocks(
    event: On<PointerRelease>,
    current_state: Res<State<EditState>>,
    mut next_state: ResMut<NextState<EditState>>,
) {
    if event.button != PointerButton::Primary {
        return;
    }
    if !matches!(current_state.get(), EditState::PlacingBlocks(_)) {
        return;
    }
    next_state.set(EditState::Neutral);
}

#[derive(Message, Copy, Clone, PartialEq, Debug)]
struct PlaceBlockMessage {
    pub pos: TileCoords,
    pub block: u8,
}
fn place_blocks(
    mut messages: MessageReader<PlaceBlockMessage>,
    mut levels: ResMut<Assets<Level>>,
    level: Single<&LevelParent>,
    rooms: Query<(Entity, &RoomParent)>,
    mut collision_tiles: Query<(&mut Collider, &ChildOf, &mut Tilemap), With<FgTiles>>,
) {
    // my ide cant infer this type for some reason
    let Some(mut level): Option<bevy::asset::AssetMut<'_, Level>> = levels.get_mut(&level.0) else {
        return;
    };

    for place_block in messages.read() {
        let Some((room_id, room)) = level.room_at_mut(place_block.pos.to_pixel_position()) else {
            continue;
        };
        let current_block = room.get(place_block.pos);
        if current_block == place_block.block {
            continue;
        }

        let relative_tile_pos = place_block.pos - room.bottom_left;
        room.set_relative(relative_tile_pos, place_block.block);

        let Some((room_entity, _)) = rooms
            .iter()
            .find(|(_, room_parent)| room_parent.0 == room_id)
        else {
            continue;
        };

        let Some((mut collider, _, mut tilemap)) = collision_tiles
            .iter_mut()
            .find(|(_, parent, _)| parent.0 == room_entity)
        else {
            continue;
        };

        tilemap.blocks = room.blocks.clone();
        if let Some(grid) = collider
            .shapes
            .iter_mut()
            .find_map(|collider| match collider {
                crate::physics::collider::Shape::Grid(grid) => Some(grid),
                _ => None,
            })
        {
            grid.set_tile(relative_tile_pos, place_block.block != 0);
        };
    }
}

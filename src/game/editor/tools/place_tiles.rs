use crate::{
    game::level::{LevelParent, RoomParent, room::FgTiles, tilemap::Tilemap},
    prelude::*,
    state::ToolState,
};

pub struct PlaceTilesPlugin;
impl Plugin for PlaceTilesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlaceBlockMessage>()
            .insert_resource(EditorCursorPos(None))
            .insert_resource(PrevEditorCursorPos(None))
            .add_systems(OnEnterEditor, observe)
            .add_systems(
                Update,
                PlaceBlockMessage::process
                    .before(crate::game::level::tilemap::Tilemap::update)
                    .run_in_editor(),
            )
            .add_systems(OnEnter(ToolState::Tiles), EditorGhostBlock::spawn)
            .add_systems(Update, EditorGhostBlock::update)
            .add_systems(OnExit(ToolState::Tiles), EditorGhostBlock::despawn)
            .add_systems(Last, EditorCursorPos::update)
            .add_observer(stop_placing_blocks.run_in_editor());
    }
}

resource!(
    /// The current position in the editor the cursor is over.
    pub struct EditorCursorPos(pub Option<Position>);
);
resource!(
    /// The position the cursor in the editor was over last frame
    pub struct PrevEditorCursorPos(pub Option<Position>);
);
impl EditorCursorPos {
    pub fn on_enter(event: On<PointerEnter>, mut cursor_pos: ResMut<EditorCursorPos>) {
        **cursor_pos = Some(Position::new(event.hit.position.unwrap_or_default().xy()));
    }

    pub fn on_move(event: On<PointerMove>, mut cursor_pos: ResMut<EditorCursorPos>) {
        let cpos = Position::new(event.hit.position.unwrap_or_default().xy());
        **cursor_pos = Some(cpos);
    }

    pub fn on_leave(_event: On<PointerLeave>, mut cursor_pos: ResMut<EditorCursorPos>) {
        **cursor_pos = None;
    }

    pub fn update(cursor_pos: Res<EditorCursorPos>, mut last_frame: ResMut<PrevEditorCursorPos>) {
        **last_frame = **cursor_pos;
    }
}

component!(
    /// A marker for the entity used to indicate where a block will be placed.
    pub struct EditorGhostBlock;
);
impl EditorGhostBlock {
    fn spawn(
        mut commands: Commands,
        cursor_pos: Res<EditorCursorPos>,
        level: Single<Entity, With<LevelParent>>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<ColorMaterial>>,
    ) {
        let Some(cursor_pos) = **cursor_pos else {
            return;
        };
        let mesh = meshes.add(bevy::prelude::Rectangle::new(TILE_SIZE_F, TILE_SIZE_F));
        let material = materials.add(Color::srgba(1., 1., 1., 0.1));

        commands.spawn((
            cursor_pos.tile_aligned(),
            Depth::FgTileGhostBlock,
            Mesh2d(mesh),
            MeshMaterial2d::<ColorMaterial>(material),
            EditorGhostBlock,
            ChildOf(level.entity()),
        ));
    }

    pub fn update(
        mut commands: Commands,
        cursor_pos: Res<EditorCursorPos>,
        mut existing_ghosts: Query<(Entity, &mut Position), With<EditorGhostBlock>>,
    ) {
        let Some(cursor_pos) = **cursor_pos else {
            Self::despawn_internal(&mut commands, existing_ghosts.iter().map(|x| x.0));
            return;
        };

        for (_, mut pos) in existing_ghosts.iter_mut() {
            *pos = cursor_pos.tile_aligned();
        }
    }

    pub fn despawn(mut commands: Commands, existing_ghosts: Query<Entity, With<EditorGhostBlock>>) {
        Self::despawn_internal(&mut commands, existing_ghosts.iter());
    }

    fn despawn_internal(commands: &mut Commands, existing_ghosts: impl Iterator<Item = Entity>) {
        for entity in existing_ghosts {
            commands.entity(entity).despawn();
        }
    }
}

component!(
    /// A marker for levels that have had these observers registered.
    pub struct PlaceTilesObserved;
);

pub fn observe(
    mut commands: Commands,
    levels: Query<Entity, (With<LevelParent>, Without<PlaceTilesObserved>)>,
) {
    for level in levels {
        commands
            .entity(level)
            .observe(EditorCursorPos::on_enter)
            .observe(EditorCursorPos::on_move)
            .observe(EditorCursorPos::on_leave)
            .observe(spawn_ghost_block.run_in_state(ToolState::Tiles))
            .observe(start_placing_blocks.run_in_state(ToolState::Tiles))
            .observe(move_place_blocks.run_in_state(ToolState::Tiles))
            .insert(PlaceTilesObserved);
    }
}

pub fn spawn_ghost_block(_event: On<PointerEnter>, mut commands: Commands) {
    let system = commands.register_system(EditorGhostBlock::spawn);
    commands.run_system(system);
}

pub fn start_placing_blocks(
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
    let tile_to_place = if is_air { 2 } else { 0 };
    writer.write(PlaceBlockMessage {
        pos: pos.to_tile_coords(),
        block: tile_to_place,
    });
    state.set(EditState::PlacingBlocks(tile_to_place))
}
pub fn move_place_blocks(
    event: On<PointerMove>,
    state: Res<State<EditState>>,
    tool_state: Res<State<ToolState>>,
    last_position: Res<PrevEditorCursorPos>,
    mut writer: MessageWriter<PlaceBlockMessage>,
) {
    if tool_state.get() != &ToolState::Tiles {
        return;
    }
    let EditState::PlacingBlocks(block) = state.get() else {
        return;
    };

    let pos = Position::new(event.hit.position.unwrap_or_default().xy());

    if let Some(last_position) = **last_position {
        // this could be optimised but i cant be bothered ngl
        /// A placement will be made every n pixels travelled between last frame and
        /// this frame
        const PIXELS_TO_CHECK: f32 = 4.;
        let difference = pos - last_position;
        if difference != Position::new(vec2(0., 0.)) {
            let steps = (difference.length() / PIXELS_TO_CHECK) as usize;
            let step_distance = difference / (steps as f32);
            let mut interpolated_pos = last_position;
            for _ in 0..steps {
                writer.write(PlaceBlockMessage {
                    pos: interpolated_pos.to_tile_coords(),
                    block: *block,
                });
                interpolated_pos += step_distance;
            }
        }
    }

    writer.write(PlaceBlockMessage {
        pos: pos.to_tile_coords(),
        block: *block,
    });
}
pub fn stop_placing_blocks(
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
pub struct PlaceBlockMessage {
    pub pos: TileCoords,
    pub block: u8,
}
impl PlaceBlockMessage {
    pub fn process(
        mut messages: MessageReader<PlaceBlockMessage>,
        mut levels: ResMut<Assets<Level>>,
        level: Single<&LevelParent>,
        rooms: Query<(Entity, &RoomParent)>,
        mut collision_tiles: Query<(&mut Collider, &ChildOf, &mut Tilemap), With<FgTiles>>,
    ) {
        // my ide cant infer this type for some reason
        let Some(mut level): Option<bevy::asset::AssetMut<'_, Level>> = levels.get_mut(&level.0)
        else {
            return;
        };

        for place_block in messages.read() {
            let Some((room_id, room)) = level.room_at_mut(place_block.pos.to_pixel_position())
            else {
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
}

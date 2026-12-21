use crate::{
    game::{
        editor::tools::{
            cursor::PrevEditorCursorPos,
            tiles::{EditorGhostBlock, place_tile::PlaceTileMessage},
        },
        level::LevelParent,
    },
    prelude::*,
    state::ToolState,
};

pub fn spawn_ghost_block(_event: On<PointerEnter>, mut commands: Commands) {
    let system = commands.register_system(EditorGhostBlock::spawn);
    commands.run_system(system);
}

pub fn start_placing_blocks(
    event: On<PointerPress>,
    levels: Res<Assets<Level>>,
    level: Single<&LevelParent>,
    selected: Res<super::DrawnTile>,
    mut state: ResMut<NextState<EditState>>,
    mut writer: MessageWriter<PlaceTileMessage>,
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

    let tile_at_pos = room.get_tile_id(room.get(pos.to_tile_coords()));
    let tile_to_place = if tile_at_pos == selected.0.as_ref() {
        // same tile, start deleting
        None
    } else {
        selected.clone()
    };

    writer.write(PlaceTileMessage {
        pos: pos.to_tile_coords(),
        tile: tile_to_place.clone(),
    });
    state.set(EditState::PlacingTiles(tile_to_place))
}
pub fn move_place_blocks(
    event: On<PointerMove>,
    state: Res<State<EditState>>,
    tool_state: Res<State<ToolState>>,
    last_position: Res<PrevEditorCursorPos>,
    mut writer: MessageWriter<PlaceTileMessage>,
) {
    if tool_state.get() != &ToolState::Tiles {
        return;
    }
    let EditState::PlacingTiles(tile) = state.get() else {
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
                writer.write(PlaceTileMessage {
                    pos: interpolated_pos.to_tile_coords(),
                    tile: tile.clone(),
                });
                interpolated_pos += step_distance;
            }
        }
    }

    writer.write(PlaceTileMessage {
        pos: pos.to_tile_coords(),
        tile: tile.clone(),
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
    if !matches!(current_state.get(), EditState::PlacingTiles(_)) {
        return;
    }
    next_state.set(EditState::Neutral);
}

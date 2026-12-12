use crate::prelude::*;

pub struct EditorPlugin;
impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                toggle_editor
                    .run_in_level()
                    .after(super::level::progress_from_loading),
                show_grid.run_in_editor(),
                place_block.run_in_editor(),
            )
                .chain(),
        );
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

fn place_block(mut pointer_events: MessageReader<bevy::picking::pointer::PointerInput>) {
    for pointer_event in pointer_events.read() {
        info!(?pointer_event);
    }
}

pub mod camera;
pub mod grid;
pub mod picking;
pub mod place_blocks;
pub mod save;

use crate::{
    game::level::{LevelParent, tilemap::Tilemap},
    prelude::*,
};

pub struct EditorPlugin;
impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<place_blocks::PlaceBlockMessage>()
            .add_systems(
                Update,
                (
                    toggle_editor
                        .run_in_level()
                        .after(super::level::progress_from_loading),
                    place_blocks::PlaceBlockMessage::process.before(Tilemap::update),
                ),
            )
            .add_systems(
                OnEnterEditor,
                (add_level_observers, EditorPickable::on_enter_editor),
            )
            .add_systems(OnExitEditor, EditorPickable::on_leave_editor)
            .add_plugins((
                picking::RegionPickingPlugin,
                grid::EditorGridPlugin,
                save::SavePlugin,
            ))
            .add_observer(place_blocks::stop_placing_blocks.run_in_editor())
            .add_observer(camera::stop_panning.run_in_editor());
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
            .observe(place_blocks::spawn_ghost_block.run_in_editor())
            .observe(place_blocks::update_ghost_block.run_in_editor())
            .observe(place_blocks::start_placing_blocks.run_in_editor())
            .observe(place_blocks::move_place_blocks.run_in_editor())
            .observe(place_blocks::despawn_ghost_blocks)
            .observe(camera::start_panning.run_in_editor())
            .observe(
                camera::pan_camera
                    .run_in_editor()
                    .run_if(in_state(EditState::Panning)),
            )
            .insert((
                EditorPickable,
                PickableRegion::Custom(Collider::rectangle(1000000., 1000000.)),
            ));
    }
}

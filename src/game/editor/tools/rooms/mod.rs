use crate::{prelude::*, state::ToolState};

mod ui;

pub struct RoomsPlugin;
impl Plugin for RoomsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SelectedRoom::default())
            .add_systems(OnEnter(ToolState::Rooms), (ui::RoomsUi::spawn,))
            .add_systems(
                Update,
                (ui::RoomsButton::update_selection,).run_in_state(ToolState::Rooms),
            )
            .add_systems(OnExit(ToolState::Rooms), (ui::RoomsUi::despawn,));
    }
}

resource!(
    /// The currently-selected room
    #[derive(Default)]
    pub struct SelectedRoom(pub Option<RoomId>);
);

use crate::{game::level::LevelParent, prelude::*};

pub struct EditorCursorPlugin;
impl Plugin for EditorCursorPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(EditorCursorPos(None))
            .insert_resource(PrevEditorCursorPos(None))
            .add_systems(OnEnterEditor, observe)
            .add_systems(Update, EditorCursorPos::debug_show_position)
            .add_systems(Last, EditorCursorPos::update_prev_cursor);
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

    pub fn update_prev_cursor(
        cursor_pos: Res<EditorCursorPos>,
        mut last_frame: ResMut<PrevEditorCursorPos>,
    ) {
        **last_frame = **cursor_pos;
    }

    fn debug_show_position(this: Res<EditorCursorPos>, mut gizmos: Gizmos) {
        let Some(pos) = **this else {
            return;
        };

        gizmos.cross_2d(pos.to_pixel(), 0.5, Color::srgba(1., 1., 0.5, 1.));
    }
}

component!(
    /// A marker for levels that have had these observers registered.
    pub struct CursorObserved;
);

pub fn observe(
    mut commands: Commands,
    levels: Query<Entity, (With<LevelParent>, Without<CursorObserved>)>,
) {
    for level in levels {
        commands
            .entity(level)
            .observe(EditorCursorPos::on_enter)
            .observe(EditorCursorPos::on_move)
            .observe(EditorCursorPos::on_leave)
            .insert(CursorObserved);
    }
}

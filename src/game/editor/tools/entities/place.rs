use crate::{
    game::{editor::tools::entities::message::PlaceEntityMessage, level::LevelParent},
    prelude::*,
    state::ToolState,
};

component!(
    /// A marker for levels that have had these observers registered.
    pub struct PlaceEntityObserved;
);

pub fn observe(
    mut commands: Commands,
    levels: Query<Entity, (With<LevelParent>, Without<PlaceEntityObserved>)>,
) {
    for level in levels {
        commands
            .entity(level)
            .observe(spawn_ghost_entity.run_in_state(ToolState::Entities))
            .observe(place_entity.run_in_state(ToolState::Entities))
            .insert(PlaceEntityObserved);
    }
}

pub struct EditorGhostEntity {}
impl EditorGhostEntity {
    pub fn spawn(world: &mut World) {}

    pub fn update() {}

    pub fn despawn() {}
}

pub fn spawn_ghost_entity(_event: On<PointerEnter>, mut commands: Commands) {
    commands.run_system_cached(EditorGhostEntity::spawn);
}

pub fn place_entity(
    event: On<PointerPress>,
    mut message: MessageWriter<PlaceEntityMessage>,
    selected: Res<super::DrawnEntity>,
) {
    if event.button != PointerButton::Primary {
        return;
    }
    let pos: Position = event.hit.position.unwrap().xy().into();

    message.write(PlaceEntityMessage {
        pos: pos.tile_aligned(),
        type_id: selected.0,
        attrs: selected.1.attrs.clone(),
    });
}

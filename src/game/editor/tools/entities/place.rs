use std::any::TypeId;

use crate::{
    game::{
        editor::tools::{
            cursor::EditorCursorPos,
            entities::{DrawnEntity, message::PlaceEntityMessage},
        },
        entity::SpawnArgs,
        level::LevelParent,
    },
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

#[derive(Component)]
#[component(immutable)]
pub(super) struct EditorGhostEntity(TypeId, IdMap);
impl EditorGhostEntity {
    pub fn spawn(world: &mut World) {
        let selected = world.resource::<DrawnEntity>();

        Self::spawn_child(world, selected.0, selected.1.attrs.clone());
    }

    fn spawn_child(world: &mut World, type_id: TypeId, attrs: IdMap) {
        let Some(cursor_pos) = **world.resource::<EditorCursorPos>() else {
            return;
        };

        let level = world
            .query_filtered::<Entity, With<LevelParent>>()
            .single(world)
            .unwrap();
        let parent = world
            .spawn((
                cursor_pos.tile_aligned_center(),
                ChildOf(level),
                EditorGhostEntity(type_id, attrs.clone()),
            ))
            .id();

        let spawn = GameEntityRegistry::read()
            .get_via_type_id(type_id)
            .unwrap()
            .spawn;
        let args = SpawnArgs {
            parent,
            entity_id: 0,
            pos: vec2(0., 0.),
            attrs,
            ghost: true,
        };

        spawn(world, args);
    }

    pub fn update_position(
        commands: Commands,
        cursor_pos: Res<EditorCursorPos>,
        ghosts: Query<&mut Position, With<EditorGhostEntity>>,
    ) {
        let Some(cursor_pos) = **cursor_pos else {
            Self::despawn(commands);
            return;
        };

        for mut pos in ghosts {
            *pos = cursor_pos.tile_aligned_center();
        }
    }

    pub fn update_display(world: &mut World) {
        let selected = world.resource::<DrawnEntity>().clone();

        world.despawn_all_where::<&Self, ()>(|this| {
            this.0 != selected.0 || this.1 != selected.1.attrs
        });

        let no_ghost_entities = world
            .query_filtered::<(), With<Self>>()
            .query(world)
            .is_empty();
        if !no_ghost_entities {
            return;
        }
        Self::spawn_child(world, selected.0, selected.1.attrs.clone());
    }

    pub fn despawn(mut commands: Commands) {
        commands.despawn_all::<With<EditorGhostEntity>>();
    }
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
        pos: pos.tile_aligned_center(),
        type_id: selected.0,
        attrs: selected.1.attrs.clone(),
    });
}

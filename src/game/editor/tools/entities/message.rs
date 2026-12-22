use std::any::TypeId;

use crate::{
    game::{
        entity::SpawnArgs,
        level::{LevelParent, RoomParent, room::RoomEntity},
    },
    prelude::*,
};

pub struct PlaceEntityPlugin;
impl Plugin for PlaceEntityPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlaceEntityMessage>()
            .add_systems(Update, PlaceEntityMessage::process.run_in_editor());
    }
}

#[derive(Message, Clone, PartialEq, Debug)]
pub struct PlaceEntityMessage {
    pub pos: Position,
    pub type_id: TypeId,
    pub attrs: IdMap,
}
impl PlaceEntityMessage {
    pub fn process(
        world: &mut World,
        system_state: &mut bevy::ecs::system::SystemState<(
            MessageReader<PlaceEntityMessage>,
            ResMut<Assets<Level>>,
            Single<&LevelParent>,
            Query<(Entity, &RoomParent)>,
        )>,
    ) {
        // my ide cant infer this type for some reason
        let (mut messages, mut levels, level, rooms): (
            MessageReader<PlaceEntityMessage>,
            ResMut<Assets<Level>>,
            Single<&LevelParent>,
            Query<(Entity, &RoomParent)>,
        ) = system_state.get_mut(world).unwrap();

        let Some(mut level): Option<bevy::asset::AssetMut<'_, Level>> = levels.get_mut(&level.0)
        else {
            return;
        };

        let mut to_spawn = vec![];
        for place_entity in messages.read() {
            let Some((room_id, room)) = level.room_at_mut(place_entity.pos) else {
                return;
            };
            let Some(parent) = rooms.iter().find(|(_, r)| r.0 == room_id).map(|(e, _)| e) else {
                warn!(
                    "tried placing an entity in a room that hasnt been spawned? room id {room_id}"
                );
                return;
            };

            // generate an id for it
            let entity_id = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("invalid system time")
                .as_nanos()
                .truncate::<u64>();

            let registry = GameEntityRegistry::read();
            let about = registry.get_via_type_id(place_entity.type_id).unwrap();
            let entity_pos = (place_entity.pos - room.bottom_left.to_pixel_position()).as_raw();
            room.entities.insert(
                entity_id,
                RoomEntity {
                    id: about.id.clone(),
                    pos: entity_pos,
                    attrs: place_entity.attrs.clone(),
                },
            );

            to_spawn.push((
                about.spawn,
                parent,
                entity_id,
                entity_pos,
                place_entity.attrs.clone(),
            ));
        }
        drop(level);

        for (func, parent, id, pos, attrs) in to_spawn {
            func(
                world,
                SpawnArgs {
                    parent,
                    entity_id: id,
                    pos,
                    attrs,
                    ghost: false,
                },
            );
        }
    }
}

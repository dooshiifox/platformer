use std::{
    any::{TypeId, type_name},
    sync::{LazyLock, nonpoison::RwLock},
};

use bevy::utils::TypeIdHashMap;

use crate::{
    game::level::{format::IdMap, room::RoomEntity},
    prelude::*,
};

pub mod spikes;

pub trait GameEntity: 'static {
    // entity id is a component on the entity
    fn id() -> Identifier;
    fn spawn(world: &mut World, pos: Vec2, map: &IdMap) -> impl Bundle;
    fn encode() -> IdMap;
}

struct GameEntityFn {
    name: &'static str,
    id: Identifier,
    spawn: Box<dyn Send + Sync + Fn(&mut World, u64, u32, Vec2, &IdMap)>,
    encode: fn() -> IdMap,
}

macro_rules! find_from_id {
    ($lock:expr => $id:expr) => {{
        let id = $id;
        $lock.iter().find(|x| &x.1.id == id)
    }};
}

pub struct GameEntityRegistry(TypeIdHashMap<GameEntityFn>);
static GAME_ENTITY_REGISTRY: LazyLock<RwLock<GameEntityRegistry>> =
    LazyLock::new(|| RwLock::new(GameEntityRegistry(default())));
impl GameEntityRegistry {
    pub fn register_all() {
        Self::register::<spikes::Spikes>();
    }

    pub fn register<T: GameEntity>() {
        let mut lock = GAME_ENTITY_REGISTRY.write();

        let id = T::id();
        let type_id = TypeId::of::<T>();
        if lock.0.contains_key(&type_id) {
            panic!(
                "Trying to double-register an entity with the type `{}`",
                type_name::<T>()
            );
        }
        if let Some(prev) = find_from_id!(lock.0 => &id) {
            panic!(
                "Trying to register a second entity with the ID `{id}`. Previous entity was `{}`",
                prev.1.name
            );
        }

        lock.0.insert(
            type_id,
            GameEntityFn {
                name: type_name::<T>(),
                id,
                spawn: Box::new(|world, entity_id, room_id, pos, attrs| {
                    let bundle = T::spawn(world, pos, attrs);
                    world.spawn((
                        GameEntityComponent {
                            id: entity_id,
                            ty: TypeId::of::<T>(),
                            room: room_id,
                        },
                        Position::new(pos),
                        bundle,
                    ));
                }),
                encode: T::encode,
            },
        );
    }
}

#[derive(Component)]
struct GameEntityComponent {
    id: u64,
    ty: TypeId,
    room: u32,
}

pub fn spawn_entities(world: &mut World, room_id: u32, entities: &HashMap<u64, RoomEntity>) {
    // Spawn all entities
    for (entity_id, entity_data) in entities {
        let lock = GAME_ENTITY_REGISTRY.read();
        let Some((_, fns)) = find_from_id!(lock.0 => &entity_data.ty) else {
            warn!("Unknown entity type `{}`", &entity_data.ty);
            continue;
        };

        (fns.spawn)(
            world,
            *entity_id,
            room_id,
            entity_data.pos,
            &entity_data.attrs,
        )
    }
}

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
    fn spawn(world: &mut World, room_parent: Entity, game_entity_id: u64, pos: Vec2, attrs: &IdMap);
    fn encode() -> IdMap;
}

#[macro_export]
macro_rules! game_entity {
    ($ty:ty as $id:literal, bundle: $bundle:expr) => {
        impl super::GameEntity for $ty {
            fn id() -> Identifier {
                Identifier::const_vanilla($id)
            }

            fn spawn(
                world: &mut World,
                room_parent: Entity,
                game_entity_id: u64,
                pos: Vec2,
                attrs: &IdMap,
            ) {
                let id: bevy::ecs::system::SystemId<InRef<'_, IdMap>, _> =
                    world.register_system($bundle);
                let bundle = world.run_system_with(id, attrs).unwrap();

                world.spawn((
                    $crate::game::entity::GameEntityComponent {
                        id: game_entity_id,
                        ty: std::any::TypeId::of::<Self>(),
                    },
                    Position::new(pos),
                    ChildOf(room_parent),
                    bundle,
                ));
            }

            fn encode() -> IdMap {
                todo!()
            }
        }
    };
}

struct GameEntityFn {
    name: &'static str,
    id: Identifier,
    spawn: fn(&mut World, Entity, u64, Vec2, &IdMap),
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
                spawn: T::spawn,
                encode: T::encode,
            },
        );
    }
}

#[derive(Component)]
#[require(Depth::Entity)]
pub struct GameEntityComponent {
    id: u64,
    ty: TypeId,
}

pub fn spawn_entities(world: &mut World, room_parent: Entity, entities: &HashMap<u64, RoomEntity>) {
    // Spawn all entities
    for (entity_id, entity_data) in entities {
        let lock = GAME_ENTITY_REGISTRY.read();
        let Some((_, fns)) = find_from_id!(lock.0 => &entity_data.ty) else {
            warn!("Unknown entity type `{}`", &entity_data.ty);
            continue;
        };

        (fns.spawn)(
            world,
            room_parent,
            *entity_id,
            entity_data.pos,
            &entity_data.attrs,
        )
    }
}

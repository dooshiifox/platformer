use std::{
    any::{TypeId, type_name},
    sync::{
        LazyLock,
        nonpoison::{RwLock, RwLockReadGuard},
    },
};

use bevy::utils::TypeIdHashMap;

use crate::{game::level::room::RoomEntity, prelude::*};

pub mod debug_sound_emitter;
pub mod grapple_spot;
pub mod spikes;

pub trait GameEntity: 'static {
    fn id() -> Identifier;
    fn icon(world: &mut World, parent: Entity, attrs: &IdMap);
    fn spawn(world: &mut World, args: SpawnArgs);
    fn encode() -> IdMap;
    fn editor_entries(world: &mut World) -> Vec<EditorEntity>;
}

pub struct SpawnArgs {
    /// The entity to spawn as a child of.
    pub parent: Entity,
    /// A unique identifier for this entity
    pub entity_id: u64,
    /// The position relative to the room its in
    pub pos: Vec2,
    pub attrs: IdMap,
    /// Whether this is an entity preview in the editor
    pub ghost: bool,
}
impl SpawnArgs {
    pub fn tint(&self) -> Color {
        if self.ghost {
            Color::srgba(1., 1., 1., 0.5)
        } else {
            Color::WHITE
        }
    }
}

pub struct GameEntityFn {
    pub name: &'static str,
    pub id: Identifier,
    pub icon: fn(&mut World, Entity, &IdMap),
    pub spawn: fn(&mut World, args: SpawnArgs),
    pub encode: fn() -> IdMap,
    pub editor_entries: fn(world: &mut World) -> Vec<EditorEntity>,
}

#[derive(Reflect, PartialEq, Clone, Debug)]
pub struct EditorEntity {
    pub name: String,
    pub attrs: IdMap,
}

#[macro_export]
macro_rules! game_entity {
    ($ty:ty as $id:literal, icon: $icon:expr, bundle: $bundle:expr, editor_entries: $editor_entries:expr) => {
        impl super::GameEntity for $ty {
            fn id() -> Identifier {
                Identifier::const_vanilla($id)
            }

            fn icon(world: &mut World, parent: Entity, attrs: &IdMap) {
                let id: bevy::ecs::system::SystemId<InRef<'_, IdMap>, _> =
                    world.register_system($icon);
                let bundle = world.run_system_with(id, attrs).unwrap();

                world.spawn((
                    Node {
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                    ChildOf(parent),
                    bundle,
                ));
            }

            fn spawn(world: &mut World, args: SpawnArgs) {
                let pos = args.pos;
                let room_parent = args.parent;
                let game_entity_id = args.entity_id;
                let id: bevy::ecs::system::SystemId<In<SpawnArgs>, _> =
                    world.register_system($bundle);
                let bundle = world.run_system_with(id, args).unwrap();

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

            fn editor_entries(world: &mut World) -> Vec<EditorEntity> {
                world.run_system_cached($editor_entries).unwrap()
            }
        }
    };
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
        Self::register::<grapple_spot::GrappleSpot>();
        Self::register::<debug_sound_emitter::DebugSoundEmitter>();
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
                icon: T::icon,
                spawn: T::spawn,
                encode: T::encode,
                editor_entries: T::editor_entries,
            },
        );
    }

    pub fn read<'a>() -> RwLockReadGuard<'a, Self> {
        GAME_ENTITY_REGISTRY.read()
    }

    pub fn get_via_type_id(&self, type_id: TypeId) -> Option<&GameEntityFn> {
        self.0.get(&type_id)
    }

    /// Get a list of IDs and the entry key they correspond to.
    ///
    /// If two IDs collide, the one chosen is random.
    pub fn unique_ids(&self) -> HashMap<&Identifier, TypeId> {
        self.0
            .iter()
            .map(|(type_id, info)| (&info.id, *type_id))
            .collect()
    }

    /// Iterate over all types, excluding ones with the same ID as one
    /// previously returned.
    ///
    /// If two IDs collide, the one chosen is random.
    pub fn iter_unique_id(&self) -> impl Iterator<Item = (TypeId, &GameEntityFn)> {
        self.unique_ids()
            .into_iter()
            .map(|(_, tid)| (tid, self.0.get(&tid).unwrap()))
    }
}

#[derive(Component)]
#[require(Depth::Entity)]
pub struct GameEntityComponent {
    id: u64,
    ty: TypeId,
}

pub fn spawn_entities(world: &mut World, room_parent: Entity, entities: HashMap<u64, RoomEntity>) {
    // Spawn all entities
    for (entity_id, entity_data) in entities {
        let lock = GAME_ENTITY_REGISTRY.read();
        let Some((_, fns)) = find_from_id!(lock.0 => &entity_data.id) else {
            warn!("Unknown entity type `{}`", &entity_data.id);
            continue;
        };

        (fns.spawn)(
            world,
            SpawnArgs {
                parent: room_parent,
                entity_id,
                pos: entity_data.pos,
                attrs: entity_data.attrs,
                ghost: false,
            },
        )
    }
}

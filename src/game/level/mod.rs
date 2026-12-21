pub mod parse;
pub mod room;

use bevy::asset::{AssetLoader, AssetPath, AsyncWriteExt, saver::AssetSaver};

use crate::prelude::*;

pub struct LevelPlugin;
impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<Level>()
            .register_asset_loader(LevelLoader)
            .add_plugins(RegistryPlugin::<Level>::default())
            .add_systems(
                Update,
                progress_from_loading.run_if(in_state(LevelState::Loading)),
            )
            .add_systems(OnLevelLoaded, spawn_level);
    }
}

pub fn progress_from_loading(
    game_state: Res<State<GameState>>,
    mut level_state: ResMut<NextState<LevelState>>,
    levels: Res<Assets<Level>>,
    mut previous_loaded: Local<Option<Handle<Level>>>,
) {
    let GameState::Level { handle, .. } = &**game_state else {
        *previous_loaded = None;
        return;
    };
    if previous_loaded.as_ref().is_some_and(|x| x == handle) {
        // same level as last frame
        return;
    }
    if levels.get(handle).is_none() {
        return;
    };
    *previous_loaded = Some(handle.clone());

    level_state.set(LevelState::Playing);
}

#[derive(PartialEq, Debug, Reflect, Asset, Clone)]
pub struct Level {
    pub metadata: LevelMetadata,

    pub rooms: HashMap<u32, room::Room>,
}
impl Level {
    pub fn room_at(&self, pos: Position) -> Option<(u32, &room::Room)> {
        self.rooms
            .iter()
            .find(|(_id, room)| room.contains_position(pos))
            .map(|(id, room)| (*id, room))
    }

    pub fn room_at_mut(&mut self, pos: Position) -> Option<(u32, &mut room::Room)> {
        self.rooms
            .iter_mut()
            .find(|(_id, room)| room.contains_position(pos))
            .map(|(id, room)| (*id, room))
    }
}

#[derive(Reflect, PartialEq, Eq, Debug, Hash, Clone, Copy, Default)]
pub struct LevelLoader;
impl AssetLoader for LevelLoader {
    type Asset = Level;
    type Settings = ();
    type Error = parse::ParseLevelError;

    fn load(
        &self,
        reader: &mut dyn bevy::asset::io::Reader,
        _settings: &Self::Settings,
        _load_context: &mut bevy::asset::LoadContext,
    ) -> impl bevy::tasks::ConditionalSendFuture<Output = Result<Self::Asset, Self::Error>> {
        Box::pin(async move { Level::from_reader(reader).await })
    }
}
#[derive(Reflect, PartialEq, Eq, Debug, Hash, Clone, Copy, Default)]
pub struct LevelSaver;
impl AssetSaver for LevelSaver {
    type Asset = Level;
    type Settings = ();
    type OutputLoader = LevelLoader;
    type Error = std::io::Error;

    fn save(
        &self,
        writer: &mut bevy::asset::io::Writer,
        asset: bevy::asset::saver::SavedAsset<'_, '_, Self::Asset>,
        _settings: &Self::Settings,
        _asset_path: AssetPath<'_>,
    ) -> impl bevy::tasks::ConditionalSendFuture<
        Output = Result<<Self::OutputLoader as AssetLoader>::Settings, Self::Error>,
    > {
        Box::pin(async move {
            writer.write_all(&asset.to_bytes()).await?;
            Ok(())
        })
    }
}

impl RegistryItem for Level {
    type Meta = LevelMetadata;

    fn is_path_type(path: std::path::PathBuf) -> bool {
        path.extension().is_some_and(|ext| ext == "level")
    }
}

#[derive(PartialEq, Debug, Reflect, Clone, InspectorOptions)]
pub struct LevelMetadata {
    pub format: u32,
    pub id: Identifier,
    pub name: Arc<str>,
    pub author: Arc<str>,
    #[reflect(ignore)]
    pub version: Version,
    pub extra: IdMap,
}
impl RegistryMeta for LevelMetadata {
    type Error = parse::ParseLevelError;

    async fn parse(reader: &mut dyn bevy::asset::io::Reader) -> Result<Self, Self::Error> {
        LevelMetadata::from_reader(reader).await
    }

    fn get_id(&self) -> Identifier {
        self.id.clone()
    }
}

component!(
    /// The root of the entire level
    pub struct LevelParent(pub Handle<Level>);
);
component!(
    /// The root of a whole room.
    pub struct RoomParent(pub u32);
);

pub fn spawn_level(world: &mut World) {
    let state = world.resource::<State<GameState>>().get();
    let levels = world.resource::<Assets<Level>>();
    let GameState::Level { handle, .. } = state else {
        return;
    };
    let Some(level): Option<&Level> = levels.get(handle) else {
        return;
    };

    let handle = handle.clone();
    let state = state.clone();
    let level = level.clone();

    let level_parent = world
        .spawn((
            Name::new(level.metadata.id.to_string()),
            Transform::default(),
            InheritedVisibility::default(),
            LevelParent(handle),
            DespawnOnExit(state.clone()),
        ))
        .id();

    for (room_id, room) in &level.rooms {
        room.spawn(*room_id, level_parent, world);
    }
}

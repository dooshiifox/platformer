pub mod entity;
pub mod format;
pub mod room;

use std::path::Path;

use bevy::asset::{AssetLoader, AssetPath, io::embedded::GetAssetServer};

use crate::{
    level::{format::IdMap, room::Room},
    prelude::*,
};

pub const TILE_SIZE: u32 = 8;

pub struct LevelPlugin;
impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<LevelMetadata>()
            .register_asset_loader(LevelMetadataLoader)
            .init_asset::<Level>()
            .register_asset_loader(LevelLoader)
            .add_systems(Update, room::spawn.run_in_level());
        let available_levels = AvailableLevels::init(app.get_asset_server());
        app.insert_resource(available_levels);

        // include_bytes!() does not work when recompiling i think
        // let mut file = File::open("./assets/level.room").unwrap();
        // let mut buf = vec![];
        // file.read_to_end(&mut buf).unwrap();
        //
        // let level = match Level::from_bytes(&buf) {
        //     Ok(l) => l,
        //     Err(e) => {
        //         panic!("Failed to load level: {e}");
        //     }
        // };
        // app //.add_systems(OnEnter(InLevel), room::spawn.after(crate::ui::setup_camera))
    }
}

#[derive(PartialEq, Debug, Reflect, Asset, Clone, InspectorOptions)]
pub struct LevelMetadata {
    pub format: u32,
    pub id: Identifier,
    pub name: Arc<str>,
    pub author: Arc<str>,
    #[reflect(ignore)]
    pub version: Version,
    pub extra: IdMap,
}

#[derive(Reflect, PartialEq, Eq, Debug, Hash, Clone, Copy, Default)]
pub struct LevelMetadataLoader;
impl AssetLoader for LevelMetadataLoader {
    type Asset = LevelMetadata;
    type Settings = ();
    type Error = format::ParseLevelError;

    fn load(
        &self,
        reader: &mut dyn bevy::asset::io::Reader,
        _settings: &Self::Settings,
        _load_context: &mut bevy::asset::LoadContext,
    ) -> impl bevy::tasks::ConditionalSendFuture<Output = Result<Self::Asset, Self::Error>> {
        Box::pin(async move { LevelMetadata::from_reader(reader).await })
    }
}

#[derive(PartialEq, Debug, Reflect, Asset)]
pub struct Level {
    pub metadata: LevelMetadata,

    pub rooms: Vec<Room>,
}
#[derive(Reflect, PartialEq, Eq, Debug, Hash, Clone, Copy, Default)]
pub struct LevelLoader;
impl AssetLoader for LevelLoader {
    type Asset = Level;
    type Settings = ();
    type Error = format::ParseLevelError;

    fn load(
        &self,
        reader: &mut dyn bevy::asset::io::Reader,
        _settings: &Self::Settings,
        _load_context: &mut bevy::asset::LoadContext,
    ) -> impl bevy::tasks::ConditionalSendFuture<Output = Result<Self::Asset, Self::Error>> {
        Box::pin(async move { Level::from_reader(reader).await })
    }
}

#[derive(Resource, PartialEq, Clone, Debug, Default, Reflect, InspectorOptions)]
#[reflect(ReflectInspectorOptions)]
pub struct AvailableLevels {
    pub levels: HashMap<AssetPath<'static>, Handle<LevelMetadata>>,
}
impl AvailableLevels {
    fn init(asset_server: &AssetServer) -> Self {
        let mut this = Self::default();
        for file in Path::new("assets").read_dir().expect("no assets folder") {
            let Ok(file) = file else {
                continue;
            };

            if file.path().extension().is_some_and(|x| x == "level") {
                let pathbuf = AssetPath::from_path_buf(file.path().trim_prefix("assets").into());
                this.levels
                    .insert(pathbuf.clone(), asset_server.load(pathbuf));
            }
        }
        this
    }

    pub fn get<'m>(
        &self,
        metadata: &'m Assets<crate::level::LevelMetadata>,
        id: &Identifier,
    ) -> Option<(AssetPath<'static>, Handle<LevelMetadata>, &'m LevelMetadata)> {
        self.levels
            .iter()
            .flat_map(|(path, handle)| -> Option<(AssetPath<'static>, Handle<LevelMetadata>, &LevelMetadata)> {
                metadata.get(handle).map(|meta| (path.clone(), handle.clone(), meta))
            })
            .find(|(_, _, meta)| &meta.id == id)
    }
}

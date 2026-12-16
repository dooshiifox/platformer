use bevy::{asset::AssetPath, tasks::IoTaskPool};

use crate::{game::level::format::IdMap, prelude::*};
use std::path::{Path, PathBuf};

pub struct LevelMetadataPlugin;
impl Plugin for LevelMetadataPlugin {
    fn build(&self, app: &mut App) {
        let available_levels = AvailableLevels::init();
        app.insert_resource(available_levels);

        app.add_systems(FixedFirst, AvailableLevels::update_list)
            .add_message::<LevelMetadataMessage>();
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

#[derive(Clone, PartialEq, Eq, Message, Reflect, Debug)]
pub enum LevelMetadataMessage {
    New(Identifier),
    Changed(Identifier),
    Removed(Identifier),
}

#[derive(Clone, PartialEq, Message, Reflect, Debug)]
enum LocalMetadataMessage {
    Added {
        path: AssetPath<'static>,
        data: LevelMetadata,
    },
    Removed {
        path: AssetPath<'static>,
    },
}

#[derive(Resource, Debug)]
pub struct AvailableLevels {
    asset_loaded_sender: crossbeam::channel::Sender<LocalMetadataMessage>,
    asset_loaded_receiver: crossbeam::channel::Receiver<LocalMetadataMessage>,
    pub levels: HashMap<AssetPath<'static>, LevelMetadata>,
}
impl AvailableLevels {
    pub fn init() -> Self {
        // https://discordapp.com/channels/691052431525675048/1582834390382411916
        // ty to the goat andriy
        let (sender, receiver) = crossbeam::channel::unbounded();

        let this = Self {
            asset_loaded_sender: sender,
            asset_loaded_receiver: receiver,
            levels: default(),
        };
        this.load_all();
        this
    }

    fn load_all(&self) {
        for file in Path::new("assets").read_dir().expect("no assets folder") {
            let Ok(file) = file else {
                continue;
            };

            if file.path().extension().is_some_and(|x| x == "level") {
                let path = file.path();
                let filename = PathBuf::from(path.file_name().unwrap());
                let asset_path = AssetPath::<'static>::from_path_buf(filename);
                self.load(asset_path)
            }
        }
    }

    fn load(&self, path: AssetPath<'static>) {
        let reader = bevy::asset::io::AssetSource::get_default_reader("assets".into())();
        let path_task: AssetPath<'static> = path.clone_owned();
        let sender = self.asset_loaded_sender.clone();
        IoTaskPool::get()
            .spawn(async move {
                sender
                    .send(LocalMetadataMessage::Removed {
                        path: path_task.clone(),
                    })
                    .unwrap();

                let mut reader = reader.read(path_task.path()).await.unwrap();
                let result = LevelMetadata::from_reader(&mut reader).await;
                drop(reader);
                match result {
                    Ok(meta) => {
                        sender
                            .send(LocalMetadataMessage::Added {
                                path: path_task,
                                data: meta,
                            })
                            .unwrap();
                    }
                    Err(err) => {
                        warn!("Failed loading level metadata for {path_task}: {err}");
                    }
                };
            })
            .detach();
    }

    pub fn get_path(&self, id: &Identifier) -> Option<&AssetPath<'static>> {
        self.levels
            .iter()
            .find(move |(_, meta)| &meta.id == id)
            .map(|(path, _)| path)
    }

    pub fn get(&self, id: &Identifier) -> Option<(AssetPath<'static>, &LevelMetadata)> {
        self.levels
            .iter()
            .find(move |(_, meta)| &meta.id == id)
            .map(|(path, meta)| (path.clone_owned(), meta))
    }

    pub fn exists(&self, id: &Identifier) -> bool {
        self.get_path(id).is_some()
    }

    pub fn update_list(
        mut this: ResMut<AvailableLevels>,
        mut sender: MessageWriter<LevelMetadataMessage>,
    ) {
        while let Ok(event) = this.asset_loaded_receiver.try_recv() {
            match event {
                LocalMetadataMessage::Added { path, data } => {
                    match this.get(&data.id) {
                        // this ID is being added
                        None => {
                            sender.write(LevelMetadataMessage::New(data.id.clone()));
                        }
                        // nothing changed
                        Some((_, meta)) if meta == &data => {}
                        // something changed. probably. IDs can be weird but
                        // send an event anyways.
                        Some((_, _)) => {
                            sender.write(LevelMetadataMessage::Changed(data.id.clone()));
                        }
                    }

                    if this.levels.get(&path).is_none_or(|prev| prev != &data) {
                        this.levels.insert(path, data);
                    }
                }
                LocalMetadataMessage::Removed { path } => {
                    let Some(removed) = this.levels.remove(&path) else {
                        continue;
                    };
                    // does this ID still exist somewhere?
                    if this.exists(&removed.id) {
                        continue;
                    }

                    sender.write(LevelMetadataMessage::Removed(removed.id));
                }
            }
        }
    }
}

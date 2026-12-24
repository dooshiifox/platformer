use std::{marker::PhantomData, path::PathBuf};

use bevy::{
    asset::AssetPath,
    tasks::{IoTaskPool, Task},
};

use crate::prelude::*;

pub mod id;
pub mod parser;
pub mod version;

pub struct RegistryPlugin<T: RegistryItem> {
    phantom: PhantomData<T>,
}
impl<T: RegistryItem> Default for RegistryPlugin<T> {
    fn default() -> Self {
        Self { phantom: default() }
    }
}
impl<T: RegistryItem> Plugin for RegistryPlugin<T> {
    fn build(&self, app: &mut App) {
        app.insert_resource(Registry::<T>::new())
            .add_systems(First, Registry::<T>::update)
            .add_message::<RegistryMessage<T>>();
    }
}

pub trait RegistryItem: Asset {
    type Meta: RegistryMeta;

    fn is_path_type(path: PathBuf) -> bool;
}

pub trait RegistryMeta: Sized + PartialEq + Send + Sync + 'static {
    type Error: std::error::Error + Send + Sync;

    fn parse(
        reader: &mut dyn bevy::asset::io::Reader,
    ) -> impl std::future::Future<Output = Result<Self, Self::Error>> + std::marker::Send;
    fn get_id(&self) -> Identifier;
}

#[derive(Resource, Debug)]
pub struct Registry<T: RegistryItem> {
    asset_loaded_sender: crossbeam::channel::Sender<LocalMetaMessage<T::Meta>>,
    asset_loaded_receiver: crossbeam::channel::Receiver<LocalMetaMessage<T::Meta>>,
    data: HashMap<AssetPath<'static>, RegistryEntry<T>>,
}
impl<T: RegistryItem> Registry<T> {
    fn new() -> Self {
        let (sender, receiver) = crossbeam::channel::unbounded();

        let mut this = Self {
            asset_loaded_sender: sender,
            asset_loaded_receiver: receiver,
            data: default(),
        };
        this.load_all();
        this
    }

    pub fn load_all(&mut self) {
        let mut dirs_to_read = vec![PathBuf::from("assets")];
        while let Some(dir_to_read) = dirs_to_read.pop() {
            for file in dir_to_read.read_dir().expect("could not read folder") {
                let Ok(file) = file else {
                    continue;
                };

                let Ok(filetype) = file.file_type() else {
                    continue;
                };
                // currently symlinks are ignored.
                if filetype.is_dir() {
                    dirs_to_read.push(file.path());
                } else if T::is_path_type(file.path()) {
                    let path = file.path();
                    // skip the "assets" part
                    let filename = path.iter().skip(1).collect();
                    let asset_path = AssetPath::<'static>::from_path_buf(filename);
                    self.load(asset_path)
                }
            }
        }
    }

    pub fn load(&mut self, path: AssetPath<'static>) {
        let reader = bevy::asset::io::AssetSource::get_default_reader("assets".into())();
        let path_task: AssetPath<'static> = path.clone_owned();
        let sender = self.asset_loaded_sender.clone();

        let task = IoTaskPool::get().spawn(async move {
            sender
                .send(LocalMetaMessage::Loading {
                    path: path_task.clone(),
                })
                .unwrap();

            let mut reader = reader.read(path_task.path()).await.unwrap();
            let result = T::Meta::parse(&mut reader).await;
            drop(reader);

            match result {
                Ok(meta) => {
                    sender
                        .send(LocalMetaMessage::Added {
                            path: path_task,
                            data: meta,
                        })
                        .unwrap();
                }
                Err(error) => {
                    warn!(
                        "Failed loading {} for {path_task}: {error}",
                        std::any::type_name::<T::Meta>()
                    );
                    sender
                        .send(LocalMetaMessage::Failed {
                            path: path_task,
                            error,
                        })
                        .unwrap();
                }
            };
        });

        if let Some(this_entry) = self.data.get_mut(&path) {
            this_entry.state.set_loading(task);
        } else {
            self.data.insert(
                path.clone(),
                RegistryEntry {
                    path,
                    state: RegistryState::Loading {
                        task,
                        last_successful_value: None,
                    },
                },
            );
        }
    }

    pub fn update(mut this: ResMut<Registry<T>>, mut sender: MessageWriter<RegistryMessage<T>>) {
        while let Ok(event) = this.asset_loaded_receiver.try_recv() {
            match event {
                LocalMetaMessage::Loading { path } => {
                    // loading info must be set by self.load
                    sender.write(RegistryMessage::Loading {
                        old_id: this.data.get(&path).and_then(|entry| entry.identifier()),
                        path,
                    });
                }
                LocalMetaMessage::Added { path, data } => {
                    let id = data.get_id();
                    match this.get(&id) {
                        // this ID is being added
                        None => {
                            sender.write(RegistryMessage::New {
                                path: path.clone(),
                                id,
                            });
                        }
                        // The data in the ID didnt change. The data at the path
                        // still couldve though, so we still need to update the
                        // registry data
                        //
                        // Eg, if "foo.txt" has a higher priority than "bar.txt"
                        // and foo contains "hello", then "bar" gets *updated*
                        // to "hello", this would match but we still need to
                        // update "bar"
                        Some((_, meta))
                            if meta
                                .current_value()
                                .is_some_and(|existing| existing == &data) => {}
                        // something changed
                        Some((_, _)) => {
                            sender.write(RegistryMessage::Changed {
                                path: path.clone(),
                                id,
                            });
                        }
                    }

                    this.data.insert(
                        path.clone(),
                        RegistryEntry {
                            path,
                            state: RegistryState::Success { data },
                        },
                    );
                }
                LocalMetaMessage::Failed { path, error } => {
                    let last_id = match this.data.get_mut(&path) {
                        Some(prev) => {
                            prev.state.set_failed(error);
                            prev.identifier()
                        }
                        None => {
                            this.data.insert(
                                path.clone(),
                                RegistryEntry {
                                    path: path.clone(),
                                    state: RegistryState::Failed {
                                        error,
                                        last_successful_value: None,
                                    },
                                },
                            );
                            None
                        }
                    };

                    sender.write(RegistryMessage::Failed {
                        path: path.clone(),
                        old_id: last_id,
                    });
                }
            }
        }
    }

    pub fn get(&self, id: &Identifier) -> Option<(&AssetPath<'static>, &RegistryEntry<T>)> {
        self.data
            .iter()
            .find(|entry| entry.1.identifier().is_some_and(|e_id| &e_id == id))
    }

    pub fn handle(&self, id: &Identifier, asset_server: &AssetServer) -> Option<Handle<T>> {
        let (path, _) = self.get(id)?;

        Some(asset_server.load(path))
    }

    pub fn iter_id(&self) -> impl Iterator<Item = Identifier> {
        self.data
            .iter()
            .filter_map(|entry| entry.1.identifier())
            .collect::<HashSet<_>>()
            .into_iter()
    }
}

#[derive(Debug)]
pub struct RegistryEntry<T: RegistryItem> {
    path: AssetPath<'static>,
    state: RegistryState<T::Meta>,
}
impl<T: RegistryItem> RegistryEntry<T> {
    /// Gets the last known successful state of the registry entry.
    pub fn value(&self) -> Option<&T::Meta> {
        match &self.state {
            RegistryState::Loading {
                last_successful_value,
                ..
            } => last_successful_value.as_ref(),
            RegistryState::Success { data } => Some(data),
            RegistryState::Failed {
                last_successful_value,
                ..
            } => last_successful_value.as_ref(),
        }
    }

    pub fn current_value(&self) -> Option<&T::Meta> {
        match &self.state {
            RegistryState::Success { data } => Some(data),
            _ => None,
        }
    }

    pub fn state(&self) -> &RegistryState<T::Meta> {
        &self.state
    }

    pub fn identifier(&self) -> Option<Identifier> {
        self.value().map(|x| x.get_id())
    }
}

#[derive(Debug)]
pub enum RegistryState<T: RegistryMeta> {
    Loading {
        task: Task<()>,
        last_successful_value: Option<T>,
    },
    Success {
        data: T,
    },
    Failed {
        error: T::Error,
        last_successful_value: Option<T>,
    },
}
impl<T: RegistryMeta> RegistryState<T> {
    fn set_loading(&mut self, task: Task<()>) {
        let last_value = std::mem::replace(
            self,
            RegistryState::Loading {
                task,
                last_successful_value: None,
            },
        );

        let last_known_successful_value = match last_value {
            RegistryState::Loading {
                last_successful_value,
                ..
            } => last_successful_value,
            RegistryState::Success { data } => Some(data),
            RegistryState::Failed {
                last_successful_value,
                ..
            } => last_successful_value,
        };

        let RegistryState::Loading {
            last_successful_value,
            ..
        } = self
        else {
            unreachable!();
        };
        *last_successful_value = last_known_successful_value;
    }

    fn set_failed(&mut self, error: T::Error) {
        let last_value = std::mem::replace(
            self,
            RegistryState::Failed {
                error,
                last_successful_value: None,
            },
        );

        let last_known_successful_value = match last_value {
            RegistryState::Loading {
                last_successful_value,
                ..
            } => last_successful_value,
            RegistryState::Success { data } => Some(data),
            RegistryState::Failed {
                last_successful_value,
                ..
            } => last_successful_value,
        };

        let RegistryState::Failed {
            last_successful_value,
            ..
        } = self
        else {
            unreachable!();
        };
        *last_successful_value = last_known_successful_value;
    }
}

#[derive(Clone, PartialEq, Message, Reflect, Debug)]
enum LocalMetaMessage<T: RegistryMeta> {
    Loading {
        path: AssetPath<'static>,
    },
    Added {
        path: AssetPath<'static>,
        data: T,
    },
    Failed {
        path: AssetPath<'static>,
        error: T::Error,
    },
}

#[derive(Message, Debug)]
pub enum RegistryMessage<T: RegistryItem> {
    Loading {
        path: AssetPath<'static>,
        old_id: Option<Identifier>,
    },
    New {
        path: AssetPath<'static>,
        id: Identifier,
    },
    Changed {
        path: AssetPath<'static>,
        id: Identifier,
    },
    Failed {
        path: AssetPath<'static>,
        old_id: Option<Identifier>,
    },
    _Ty(PhantomData<T>),
}

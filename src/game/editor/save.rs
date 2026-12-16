use bevy::{
    asset::{
        AssetPath,
        saver::{SavedAsset, save_using_saver},
    },
    tasks::IoTaskPool,
};

use crate::{game::level::LevelSaver, prelude::*};

pub struct SavePlugin;
impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            save_level.run_in_editor().run_if(save_keybinds_pressed),
        );
    }
}

fn save_keybinds_pressed(keyboard: Res<ButtonInput<KeyCode>>) -> bool {
    // TODO: allow ctrl+s. tab+s is for my keyboard
    keyboard.all_pressed([KeyCode::Tab, KeyCode::KeyS])
        && keyboard.any_just_pressed([KeyCode::Tab, KeyCode::KeyS])
}

fn save_level(
    levels: Res<Assets<Level>>,
    state: Res<State<GameState>>,
    asset_server: Res<AssetServer>,
) {
    info!("Saving level...");

    let GameState::Level { handle, .. } = &**state else {
        warn!("couldn't save as we arent in the level state");
        return;
    };
    let Some(level): Option<&Level> = levels.get(handle) else {
        warn!("couldn't save as no info for the level was found");
        return;
    };

    let Some(path) = asset_server.get_path(handle) else {
        warn!("couldn't save as no path was found for this level");
        return;
    };
    let level = level.clone();
    let path: AssetPath<'static> = path.into_owned();
    let asset_server = asset_server.clone();
    IoTaskPool::get()
        .spawn(async move {
            match save_using_saver(
                asset_server.clone(),
                &LevelSaver,
                &path,
                SavedAsset::from_asset(&level),
                &(),
            )
            .await
            {
                Ok(()) => info!("Saved successfully"),
                Err(err) => error!("Failed to save asset: {err}"),
            }
        })
        .detach();
}

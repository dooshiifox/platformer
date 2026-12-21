use crate::prelude::*;

pub mod editor;
pub mod entity;
pub mod level;
pub mod player;
pub mod tilemap;

pub struct GamePlugin;
impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        entity::GameEntityRegistry::register_all();

        app.add_plugins((
            player::PlayerPlugin,
            editor::EditorPlugin,
            level::LevelPlugin,
            tilemap::TilemapPlugin,
        ));
    }
}

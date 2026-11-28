mod block;
mod parser;
pub mod player;
mod room;

use std::{fs::File, io::Read};

use crate::{level::room::Room, prelude::*};

pub const TILE_SIZE: u32 = 8;

pub struct LevelPlugin;
impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        // include_bytes!() does not work when recompiling
        let mut file = File::open("./assets/level.room").unwrap();
        let mut buf = vec![];
        file.read_to_end(&mut buf).unwrap();

        let level = match Level::from_bytes(&buf) {
            Ok(l) => l,
            Err(e) => {
                panic!("Failed to load level: {e}");
            }
        };
        app //.add_systems(Startup, room::spawn.after(crate::ui::setup_camera))
            .add_plugins(player::PlayerPlugin)
            .insert_resource(level);
    }
}

#[derive(PartialEq, Debug, Resource, Reflect)]
pub struct Level {
    pub format: u32,
    pub id: Identifier,
    pub name: String,
    pub author: String,
    #[reflect(ignore)]
    pub version: Version,

    pub rooms: HashMap<String, Room>,
}

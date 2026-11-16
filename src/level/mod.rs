mod player;

use crate::prelude::*;

pub struct LevelPlugin;
impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn.spawn().after(crate::ui::setup_camera))
            .add_plugins(player::PlayerPlugin);
    }
}

component!(
    /// An interactible block in the world
    #[require(RigidBody::Static, Collider::rectangle(100., 1.))]
    pub struct Block;
);

fn spawn() -> impl SceneList {
    bsn_list! {
        #BlockA
        Block
        Transform::from_xyz(0., 0., 1.)
        --
        #BlockB
        Block
        Transform::from_xyz(1., 0., 1.)
    }
}

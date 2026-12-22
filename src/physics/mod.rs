pub mod circle;
pub mod collide_system;
pub mod collider;
pub mod grid;
pub mod line;
pub mod position;
pub mod rectangle;

use crate::prelude::*;

pub use circle::Circle;
pub use collide_system::WillCollide;
pub use collider::{AnyCollider, Collider};
pub use grid::{Grid, Tiles};
pub use line::Line;
pub use position::{
    Depth, GlobalPosition, LinearVelocity, Pos, Position, SpriteOffset, TileCoords,
};
pub use rectangle::Rectangle;

pub struct PhysicsPlugin;
impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(position::PositionPlugin);
    }
}

component!(
    /// Collision that doesn't move.
    pub struct SolidCollision;
);
component!(
    /// Collision that detects when a player has entered it.
    pub struct DetectionCollision;
);
component!(
    /// Collision that instantly kills the player.
    pub struct KillCollision;
);

#[derive(Copy, Clone, PartialEq, Eq, Hash, Reflect, Debug)]
pub enum CollisionDirection {
    Above,
    Below,
    Left,
    Right,
}
impl CollisionDirection {
    pub fn inverse(self) -> Self {
        match self {
            CollisionDirection::Above => CollisionDirection::Below,
            CollisionDirection::Below => CollisionDirection::Above,
            CollisionDirection::Left => CollisionDirection::Right,
            CollisionDirection::Right => CollisionDirection::Left,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Reflect, Debug, Component)]
pub struct PlayerCollisionEvent {
    pub entity: Entity,
    pub direction: CollisionDirection,
}

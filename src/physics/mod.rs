use crate::prelude::*;

use bevy::math::{I16Vec2, U16Vec2};
use smallvec::{SmallVec, smallvec};

pub struct PhysicsPlugin;
impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, LinearVelocity::update);
    }
}

#[derive(Clone, Component, Debug, PartialEq, Eq, Hash)]
pub struct Collider {
    shapes: SmallVec<[ColliderShape; 2]>,
}
impl Collider {
    pub fn rectangle(width: u16, height: u16) -> Self {
        Self {
            shapes: smallvec![ColliderShape {
                shape: Shape::Rectangle(U16Vec2::new(width, height)),
                offset: default(),
            }],
        }
    }
}
#[derive(Clone, Component, Debug, PartialEq, Eq, Hash)]
pub struct ColliderShape {
    shape: Shape,
    offset: I16Vec2,
}
#[derive(Clone, Component, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Rectangle(U16Vec2),
    // Circle(u16),
}

component!(
    /// Collision that doesn't move.
    pub struct StaticCollision;
);
component!(
    /// Collision that entities can phase through. Typically emits an interaction.
    pub struct DetectionCollision;
);
component!(
    /// Collision that instantly kills the player.
    pub struct KillCollision;
);

component!(
    /// Each sprite in the game is aligned to a fixed tile grid, however
    /// that isn't good for movement. Subpixels are the game's way of saying
    /// how far away from moving pixels we are. Each direction is between [0, 1]
    #[derive(Default, PartialEq, Clone, Copy)]
    pub struct Subpixels(pub Vec2);
);
component!(
    /// The velocity of some collision.
    #[derive(Default, PartialEq, Clone, Copy)]
    #[require(Subpixels)]
    pub struct LinearVelocity(pub Vec2);
);
impl LinearVelocity {
    pub fn update(mut entities: Query<(&LinearVelocity, &mut Subpixels, &mut Transform)>) {
        for (velocity, mut subpixels, mut transform) in &mut entities {
            let new_position = **velocity + transform.translation.xy() + **subpixels;
            transform.translation.x = new_position.x.floor();
            transform.translation.y = new_position.y.floor();
            subpixels.x = new_position.x - transform.translation.x;
            subpixels.y = new_position.y - transform.translation.y;
        }
    }
}

pub mod circle;
pub mod collide_system;
pub mod collider;
pub mod grid;
pub mod line;
pub mod rectangle;

use std::ops::{Add, Div, Sub};

use crate::prelude::*;

pub use circle::Circle;
pub use collide_system::WillCollide;
pub use collider::{AnyCollider, Collider};
pub use grid::{Grid, Tiles};
pub use line::Line;
pub use rectangle::Rectangle;

pub struct PhysicsPlugin;
impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedPostUpdate, LinearVelocity::update)
            .add_systems(
                PostUpdate,
                Position::update
                    .before(crate::ui::update_camera_and_ui)
                    .before(bevy_inspector_egui::bevy_egui::run_egui_context_pass_loop_system),
            );
    }
}

component!(
    /// Collision that doesn't move.
    pub struct SolidCollision;
);
component!(
    /// Collision that doesn't move.
    pub struct DetectionCollision;
);
component!(
    /// Collision that instantly kills the player.
    pub struct KillCollision;
);

component!(
    /// The sprites offset to the [`Position`]
    #[require(Position)]
    pub struct SpriteOffset(pub Vec2);
);

/// The physics object's actual position in the world.
#[derive(Default, PartialEq, Clone, Copy, Component, Reflect, Debug)]
pub struct Position(Vec2);
impl Position {
    pub fn new(pos: Vec2) -> Self {
        Self(pos)
    }

    pub fn update(
        mut entities: Query<(&Position, Option<&SpriteOffset>, &mut Transform), Changed<Position>>,
    ) {
        entities
            .par_iter_mut()
            .for_each(|(position, offset, mut transform)| {
                transform.translation = (position.to_point()
                    + offset.map(|x| x.0).unwrap_or_default())
                .extend(transform.translation.z);
                // transform.translation = position.as_raw().extend(0.)
            });
    }

    pub fn as_raw(self) -> Vec2 {
        self.0
    }
    pub fn to_point(self) -> Vec2 {
        self.0.round()
    }
    pub fn to_point_i32(self) -> IVec2 {
        self.0.round().as_ivec2()
    }
}
impl Add<Vec2> for Position {
    type Output = Position;

    fn add(self, rhs: Vec2) -> Self::Output {
        Position(self.0 + rhs)
    }
}
impl Sub<Vec2> for Position {
    type Output = Position;

    fn sub(self, rhs: Vec2) -> Self::Output {
        Position(self.0 - rhs)
    }
}
impl Sub<Position> for Position {
    type Output = Position;

    fn sub(self, rhs: Position) -> Self::Output {
        Position(self.0 - rhs.0)
    }
}
impl Div<f32> for Position {
    type Output = Position;

    fn div(self, rhs: f32) -> Self::Output {
        Position(self.0 / rhs)
    }
}

component!(
    /// The velocity of some collision.
    #[derive(Default, PartialEq, Clone, Copy)]
    #[require(Position)]
    pub struct LinearVelocity(pub Vec2);
);
impl LinearVelocity {
    pub fn update(
        mut entities: Query<(&LinearVelocity, &mut Position), Without<Player>>,
        time: Res<Time<Fixed>>,
    ) {
        let delta = time.delta_secs();
        entities
            .par_iter_mut()
            .for_each(|(velocity, mut position)| {
                position.0 += **velocity * delta;
            });
    }
}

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

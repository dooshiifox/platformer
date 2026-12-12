use crate::prelude::*;
use std::ops::{Add, Div, Sub};

pub struct PositionPlugin;
impl Plugin for PositionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedPostUpdate,
            (LinearVelocity::update, GlobalPosition::propogate).chain(),
        )
        .add_systems(
            PostUpdate,
            GlobalPosition::update_transforms
                .before(crate::ui::update_camera_and_ui)
                .before(bevy_inspector_egui::bevy_egui::run_egui_context_pass_loop_system),
        );
    }
}

component!(
    /// The sprites offset to the [`Position`]
    #[derive(Clone, Copy, PartialEq)]
    #[require(Position)]
    pub struct SpriteOffset(pub Vec2);
);

pub trait Pos: Sized {
    fn as_raw(&self) -> Vec2;
    fn as_raw_mut(&mut self) -> &mut Vec2;
    fn to_point(&self) -> Vec2 {
        self.as_raw().round()
    }
    fn to_point_i32(&self) -> IVec2 {
        self.to_point().as_ivec2()
    }
}

/// The physics object's actual position in the world.
///
/// Note that this is relative to its parents.
#[derive(Default, PartialEq, Clone, Copy, Component, Reflect, Debug)]
#[require(Transform, InheritedVisibility)]
pub struct GlobalPosition(Vec2);
impl GlobalPosition {
    pub fn propogate(
        mut nodes: Query<(Entity, &Position, &mut GlobalPosition, Option<&Children>)>,
        changed: Query<(Entity, Option<&ChildOf>), Changed<Position>>,
    ) {
        let mut to_process: Vec<(Entity, Option<Entity>)> = changed
            .iter()
            .map(|(id, parent)| (id, parent.map(|p| p.0)))
            .collect();

        while let Some((entity, parent)) = to_process.pop() {
            let parent_gpos = parent
                .and_then(|parent| nodes.get(parent).ok())
                .map(|x| x.2.as_raw())
                .unwrap_or_default();

            let Some((_, pos, mut gpos, kids)) = nodes.get_mut(entity).ok() else {
                // just a child without position
                //
                // this does mean that a situation like below will cause
                // propogation to not apply correctly.
                // TODO: have a debug message in a different system?
                //
                // A - position, gpos
                //  \
                //   B - no position
                //    \
                //     C - position, gpos
                continue;
            };
            gpos.0 = parent_gpos + pos.0;
            if let Some(kids) = kids {
                to_process.extend(kids.iter().map(|k| (k, Some(entity))));
            }
        }
    }

    pub fn update_transforms(
        mut entities: Query<
            (&Position, Option<&SpriteOffset>, &mut Transform),
            Or<(Changed<Position>, Changed<SpriteOffset>)>,
        >,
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
}

/// The physics object's actual position in the world.
///
/// Note that this is relative to its parents.
#[derive(Default, PartialEq, Clone, Copy, Component, Reflect, Debug)]
#[require(GlobalPosition)]
pub struct Position(Vec2);
impl Position {
    pub fn new(pos: Vec2) -> Self {
        Self(pos)
    }
}

macro_rules! pos {
    ($ty:ty, $new:expr) => {
        impl Pos for $ty {
            fn as_raw(&self) -> Vec2 {
                self.0
            }
            fn as_raw_mut(&mut self) -> &mut Vec2 {
                &mut self.0
            }
        }

        impl Add<Vec2> for $ty {
            type Output = $ty;

            fn add(self, rhs: Vec2) -> Self::Output {
                $new(self.0 + rhs)
            }
        }
        impl Sub<Vec2> for $ty {
            type Output = $ty;

            fn sub(self, rhs: Vec2) -> Self::Output {
                $new(self.0 - rhs)
            }
        }
        impl Sub<$ty> for $ty {
            type Output = $ty;

            fn sub(self, rhs: $ty) -> Self::Output {
                $new(self.0 - rhs.0)
            }
        }
        impl Div<f32> for $ty {
            type Output = $ty;

            fn div(self, rhs: f32) -> Self::Output {
                $new(self.0 / rhs)
            }
        }
    };
}
pos!(Position, Position);
pos!(GlobalPosition, GlobalPosition);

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

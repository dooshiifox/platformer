use crate::prelude::*;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

pub struct PositionPlugin;
impl Plugin for PositionPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PixelAlign(true))
            .add_systems(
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
    #[derive(Clone, Copy, PartialEq, Default)]
    #[require(Position)]
    pub struct SpriteOffset(pub Position);
);

pub trait Pos: Sized {
    fn new(vec2: Vec2) -> Self;
    fn as_raw(&self) -> Vec2;
    fn as_raw_mut(&mut self) -> &mut Vec2;
    fn to_pixel(&self) -> Vec2 {
        self.as_raw().round()
    }
    fn to_pixel_i32(&self) -> IVec2 {
        self.to_pixel().as_ivec2()
    }

    fn tile_aligned_center(self) -> Self {
        Self::from_tile_center(self.to_tile_coords())
    }
    fn from_tile_center(tile: TileCoords) -> Self {
        Self::new((tile.0 * TILE_SIZE_I).as_vec2())
    }
    fn from_tile_bottom_left(tile: TileCoords) -> Self {
        let pos = Self::from_tile_center(tile).as_raw();
        let offset = Vec2::splat(TILE_SIZE_F / 2.);
        Self::new(pos - offset)
    }
    fn from_tile_top_right(tile: TileCoords) -> Self {
        let pos = Self::from_tile_center(tile).as_raw();
        let offset = Vec2::splat(TILE_SIZE_F / 2. - 1.);
        Self::new(pos + offset)
    }
    fn to_tile_coords(self) -> TileCoords {
        TileCoords((self.as_raw() / TILE_SIZE_F).round().as_ivec2())
    }
    fn length(self) -> f32 {
        self.as_raw().length()
    }
    fn distance(self, other: impl Pos) -> f32 {
        self.as_raw().distance(other.as_raw())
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
            (
                &Position,
                Option<&SpriteOffset>,
                Option<&Depth>,
                &mut Transform,
            ),
            Or<(Changed<Position>, Changed<SpriteOffset>)>,
        >,
        pixel_align: Res<PixelAlign>,
    ) {
        entities
            .par_iter_mut()
            .for_each(|(position, offset, depth, mut transform)| {
                let position = if pixel_align.0 {
                    position.to_pixel()
                } else {
                    position.as_raw()
                };

                let depth = depth
                    .map(|x| *x as isize as f32)
                    .unwrap_or(transform.translation.z);
                transform.translation =
                    (position + offset.cloned().unwrap_or_default().0.0).extend(depth);
            });
    }

    pub fn into_position(self) -> Position {
        Position(self.0)
    }
}

resource!(
    /// Whether entity positions should be pixel-aligned or not.
    #[derive(InspectorOptions)]
    #[reflect(InspectorOptions)]
    pub struct PixelAlign(pub bool);
);

/// An object's position in the world, in pixels.
///
/// Note that this is relative to its parents. See [`GlobalPosition`] for a
/// version relative to the root.
#[derive(Default, PartialEq, Clone, Copy, Component, Reflect, Debug)]
#[require(GlobalPosition)]
pub struct Position(Vec2);
impl Position {
    pub fn as_global_position(self) -> GlobalPosition {
        GlobalPosition(self.0)
    }
}

/// A position or size of something in tiles. Tiles are 8 times larger than
/// a pixel, thus this should be scaled by 8 to get a [`Position`].
#[derive(Default, PartialEq, Eq, Clone, Copy, Reflect, Debug, Hash, Deref, DerefMut)]
pub struct TileCoords(pub IVec2);
impl TileCoords {
    pub fn as_pixels(&self) -> IVec2 {
        self.0 * TILE_SIZE_I
    }

    pub fn center_position(self) -> Position {
        Position::from_tile_center(self)
    }

    pub fn bottom_left_position(self) -> Position {
        Position::from_tile_bottom_left(self)
    }

    pub fn top_right_position(self) -> Position {
        Position::from_tile_top_right(self)
    }
}
impl Sub for TileCoords {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

macro_rules! pos {
    ($ty:ty) => {
        impl Pos for $ty {
            fn new(vec2: Vec2) -> Self {
                Self(vec2)
            }
            fn as_raw(&self) -> Vec2 {
                self.0
            }
            fn as_raw_mut(&mut self) -> &mut Vec2 {
                &mut self.0
            }
        }

        impl Add<Vec2> for $ty {
            type Output = Self;

            fn add(self, rhs: Vec2) -> Self::Output {
                Self(self.0 + rhs)
            }
        }
        impl Add for $ty {
            type Output = Self;

            fn add(self, rhs: Self) -> Self::Output {
                Self(self.0 + rhs.0)
            }
        }
        impl AddAssign for $ty {
            fn add_assign(&mut self, rhs: Self) {
                self.0 += rhs.0;
            }
        }
        impl Sub<Vec2> for $ty {
            type Output = Self;

            fn sub(self, rhs: Vec2) -> Self::Output {
                Self(self.0 - rhs)
            }
        }
        impl Sub for $ty {
            type Output = Self;

            fn sub(self, rhs: Self) -> Self::Output {
                Self(self.0 - rhs.0)
            }
        }
        impl Div<f32> for $ty {
            type Output = Self;

            fn div(self, rhs: f32) -> Self::Output {
                Self(self.0 / rhs)
            }
        }
        impl Mul<f32> for $ty {
            type Output = Self;

            fn mul(self, rhs: f32) -> Self::Output {
                Self(self.0 * rhs)
            }
        }

        impl Neg for $ty {
            type Output = Self;

            fn neg(self) -> Self::Output {
                Self(-self.0)
            }
        }

        impl From<Vec2> for $ty {
            fn from(vec2: Vec2) -> Self {
                Self(vec2)
            }
        }
    };
}
pos!(Position);
pos!(GlobalPosition);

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

#[derive(Clone, Copy, Component, Reflect, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Depth {
    Background = -200,
    DarkenedBackgroundOutsideRoom = -190,
    BgTile = -10,
    FgTile = 10,
    FgTileGhostBlock = 11,
    EditorGrid = 12,
    Player = 20,
    Entity = 30,
}

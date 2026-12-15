use bevy::ecs::query::QueryFilter;

use crate::{physics::DetectionCollision, prelude::*};

#[derive(SystemParam, Debug)]
pub struct WillCollide<'w, 's, Filter: 'static + QueryFilter> {
    pub collidables: Query<
        'w,
        's,
        (
            Entity,
            &'static GlobalPosition,
            &'static Collider,
            Option<&'static SolidCollision>,
            Option<&'static DetectionCollision>,
        ),
        Filter,
    >,
}
impl<'w, 's, Filter: 'static + QueryFilter> WillCollide<'w, 's, Filter> {
    pub fn move_distance<T>(
        &self,
        distance: Vec2,
        pos: &mut T,
        collider: &Collider,
        mut on_hit: impl FnMut(CollisionInfo),
    ) where
        T: Pos + Clone + std::ops::Add<Vec2, Output = T>,
    {
        let mut checker = self.get_collision_checker(distance, pos.clone(), collider);

        for potential_collision in checker.iter_collision_x(distance.x, pos) {
            on_hit(CollisionInfo {
                entity: potential_collision.entity,
                is_solid: potential_collision.is_solid,
                is_detector: potential_collision.is_detector,
                direction: if distance.x > 0. {
                    CollisionDirection::Right
                } else {
                    CollisionDirection::Left
                },
            });
        }

        for potential_collision in checker.iter_collision_y(distance.y, pos) {
            on_hit(CollisionInfo {
                entity: potential_collision.entity,
                is_solid: potential_collision.is_solid,
                is_detector: potential_collision.is_detector,
                direction: if distance.y > 0. {
                    CollisionDirection::Above
                } else {
                    CollisionDirection::Below
                },
            });
        }
    }

    pub fn get_collision_checker<'a, T>(
        &self,
        max_distance: Vec2,
        pos: T,
        collider: &'a Collider,
    ) -> CollisionChecker<'a>
    where
        T: Pos + Clone + std::ops::Add<Vec2, Output = T>,
    {
        let start_collider = collider.offset_position(pos.clone());
        let end_pos = pos + max_distance;
        let end_collider = collider.offset_position(end_pos);
        let potential_collisions_aabb = start_collider.aabb().union(end_collider.aabb());
        let potential_collisions = self
            .collidables
            .iter()
            .map(
                |(entity, pos, collider, is_solid, is_detector)| PotentialCollision {
                    entity,
                    collider: collider.offset_position(*pos),
                    is_solid: is_solid.is_some(),
                    is_detector: is_detector.is_some(),
                },
            )
            .filter(|pc| {
                pc.collider
                    .aabb()
                    .intersects_rect(potential_collisions_aabb)
            })
            .collect::<Vec<_>>();

        CollisionChecker {
            collider,
            potential_collisions,
        }
    }

    pub fn will_collide<T>(&self, distance: Vec2, pos: T, collider: &Collider) -> bool
    where
        T: Pos + Clone + std::ops::Add<Vec2, Output = T>,
    {
        let mut pos = pos;
        let mut collided = false;
        self.move_distance(distance, &mut pos, collider, |info| {
            collided |= info.is_solid;
        });
        collided
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Reflect)]
pub struct CollisionInfo {
    pub entity: Entity,
    pub direction: CollisionDirection,
    pub is_solid: bool,
    pub is_detector: bool,
}

#[derive(Debug, Clone, PartialEq, Reflect)]
pub struct PotentialCollision {
    pub entity: Entity,
    pub collider: Collider,
    pub is_solid: bool,
    pub is_detector: bool,
}

pub struct CollisionChecker<'a> {
    collider: &'a Collider,
    potential_collisions: Vec<PotentialCollision>,
}
impl<'a> CollisionChecker<'a> {
    pub fn get_collisions_at_position<T>(&self, at: T) -> impl Iterator<Item = &PotentialCollision>
    where
        T: Pos,
    {
        gen move {
            let collider = self.collider.offset_position(at);
            let mut i = 0;
            while i < self.potential_collisions.len() {
                let potential_collision = &self.potential_collisions[i];
                if potential_collision.collider.intersects_any(&collider) {
                    yield &self.potential_collisions[i];
                }
                i += 1;
            }
        }
    }

    pub fn iter_collision_x<T>(
        &mut self,
        distance: f32,
        pos: &mut T,
    ) -> impl Iterator<Item = &PotentialCollision>
    where
        T: Pos + Clone + std::ops::Add<Vec2, Output = T>,
    {
        gen move {
            let target = pos.clone() + vec2(distance, 0.);

            loop {
                let check_pos = pos.clone()
                    + vec2(
                        if distance == 0. {
                            0.
                        } else {
                            distance.signum()
                        },
                        0.,
                    );
                for collision in self.get_collisions_at_position(check_pos.clone()) {
                    let is_solid = collision.is_solid;

                    yield collision;

                    if is_solid {
                        pos.as_raw_mut().x = pos.clone().to_pixel().x;
                        return;
                    }
                }

                // because Floats(tm), sometimes this messes up and skips a number
                // (somehow) and would otherwise cause an infinite loop. So check for
                // difference instead of equality.
                let difference = pos.clone().to_pixel_i32().x - target.clone().to_pixel_i32().x;
                if difference * distance.signum() as i32 >= 0 {
                    *pos = target;
                    return;
                }
                *pos = check_pos;
            }
        }
    }

    pub fn iter_collision_y<T>(
        &mut self,
        distance: f32,
        pos: &mut T,
    ) -> impl Iterator<Item = &PotentialCollision>
    where
        T: Pos + Clone + std::ops::Add<Vec2, Output = T>,
    {
        gen move {
            let target = pos.clone() + vec2(0., distance);

            loop {
                let check_pos = pos.clone()
                    + vec2(
                        0.,
                        if distance == 0. {
                            0.
                        } else {
                            distance.signum()
                        },
                    );
                for collision in self.get_collisions_at_position(check_pos.clone()) {
                    let is_solid = collision.is_solid;

                    yield collision;

                    if is_solid {
                        pos.as_raw_mut().y = pos.clone().to_pixel().y;
                        return;
                    }
                }

                // because Floats(tm), sometimes this messes up and skips a number
                // (somehow) and would otherwise cause an infinite loop. So check for
                // difference instead of equality.
                let difference = pos.clone().to_pixel_i32().y - target.clone().to_pixel_i32().y;
                if difference * distance.signum() as i32 >= 0 {
                    *pos = target;
                    return;
                }
                *pos = check_pos;
            }
        }
    }
}

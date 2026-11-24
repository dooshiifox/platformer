use bevy::ecs::query::QueryFilter;

use crate::{physics::DetectionCollision, prelude::*};

#[derive(SystemParam)]
pub struct WillCollide<'w, 's, Filter: 'static + QueryFilter> {
    pub collidables: Query<
        'w,
        's,
        (
            Entity,
            &'static Position,
            &'static Collider,
            Option<&'static SolidCollision>,
            Option<&'static DetectionCollision>,
        ),
        Filter,
    >,
}
impl<'w, 's, Filter: 'static + QueryFilter> WillCollide<'w, 's, Filter> {
    pub fn move_distance(
        &self,
        distance: Vec2,
        pos: &mut Position,
        collider: &Collider,
        mut on_hit: impl FnMut(CollisionInfo),
    ) {
        let mut checker = self.get_collision_checker(distance, *pos, collider);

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

    pub fn get_collision_checker<'a>(
        &self,
        max_distance: Vec2,
        pos: Position,
        collider: &'a Collider,
    ) -> CollisionChecker<'a> {
        let start_collider = collider.offset_position(pos);
        let end_pos = pos + max_distance;
        let end_collider = collider.offset_position(end_pos);
        let potential_collisions_aabb = start_collider.aabb().intersection(end_collider.aabb());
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
            .filter(|pc| pc.collider.intersects_rect(potential_collisions_aabb))
            .collect::<Vec<_>>();

        CollisionChecker {
            collider,
            potential_collisions,
        }
    }

    pub fn will_collide(&self, distance: Vec2, pos: Position, collider: &Collider) -> bool {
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
    /// Detects all collisions at a given position, then returns and removes
    /// them from the potential collisions list.
    pub fn filter_and_get_collisions_at_position(
        &mut self,
        at: Position,
    ) -> impl Iterator<Item = PotentialCollision> {
        gen move {
            let collider = self.collider.offset_position(at);
            let mut i = 0;
            while i < self.potential_collisions.len() {
                let potential_collision = &self.potential_collisions[i];
                if potential_collision.collider.intersects_any(&collider) {
                    yield self.potential_collisions.swap_remove(i);
                } else {
                    i += 1;
                }
            }
        }
    }

    pub fn iter_collision_x(
        &mut self,
        distance: f32,
        pos: &mut Position,
    ) -> impl Iterator<Item = PotentialCollision> {
        gen move {
            let target = *pos + vec2(distance, 0.);

            loop {
                let check_pos = *pos
                    + vec2(
                        if distance == 0. {
                            0.
                        } else {
                            distance.signum()
                        },
                        0.,
                    );
                for collision in self.filter_and_get_collisions_at_position(check_pos) {
                    let is_solid = collision.is_solid;

                    yield collision;

                    if is_solid {
                        *pos = Position::new(vec2(pos.to_point().x, pos.as_raw().y));
                        return;
                    }
                }

                if target.to_point_i32().x == pos.to_point_i32().x {
                    *pos = target;
                    return;
                }
                *pos = check_pos;
            }
        }
    }

    pub fn iter_collision_y(
        &mut self,
        distance: f32,
        pos: &mut Position,
    ) -> impl Iterator<Item = PotentialCollision> {
        gen move {
            let target = *pos + vec2(0., distance);

            loop {
                let check_pos = *pos
                    + vec2(
                        0.,
                        if distance == 0. {
                            0.
                        } else {
                            distance.signum()
                        },
                    );
                for collision in self.filter_and_get_collisions_at_position(check_pos) {
                    let is_solid = collision.is_solid;

                    yield collision;

                    if is_solid {
                        *pos = Position::new(vec2(pos.as_raw().x, pos.to_point().y));
                        return;
                    }
                }

                if target.to_point_i32().y == pos.to_point_i32().y {
                    *pos = target;
                    return;
                }
                *pos = check_pos;
            }
        }
    }
}

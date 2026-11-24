use bevy::ecs::query::QueryFilter;

use crate::prelude::*;

#[derive(SystemParam)]
pub struct WillCollide<'w, 's, Filter: 'static + QueryFilter> {
    pub collidables: Query<'w, 's, (Entity, &'static Position, &'static Collider), Filter>,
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

        match checker.first_collision_x(distance.x) {
            CollisionResult::Collided {
                entity,
                safe_position,
            } => {
                *pos = safe_position;
                on_hit(CollisionInfo {
                    entity,
                    collider_position: safe_position,
                    direction: if distance.x > 0. {
                        CollisionDirection::FromLeft
                    } else {
                        CollisionDirection::FromRight
                    },
                });
            }
            CollisionResult::NoCollision { position } => *pos = position,
        };
        checker.current_pos = *pos;

        match checker.first_collision_y(distance.y) {
            CollisionResult::Collided {
                entity,
                safe_position,
            } => {
                *pos = safe_position;
                on_hit(CollisionInfo {
                    entity,
                    collider_position: safe_position,
                    direction: if distance.y > 0. {
                        CollisionDirection::FromBelow
                    } else {
                        CollisionDirection::FromAbove
                    },
                });
            }
            CollisionResult::NoCollision { position } => *pos = position,
        };
        checker.current_pos = *pos;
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
            .map(|(entity, pos, collider)| (entity, collider.offset_position(*pos)))
            .filter(|(_, collider)| collider.intersects_rect(potential_collisions_aabb))
            .collect::<Vec<_>>();

        CollisionChecker {
            collider,
            potential_collisions,
            current_pos: pos,
        }
    }

    pub fn will_collide(&self, distance: Vec2, pos: Position, collider: &Collider) -> bool {
        let mut pos = pos;
        let mut collided = false;
        self.move_distance(distance, &mut pos, collider, |_| collided = true);
        collided
    }
}

pub struct CollisionInfo {
    pub entity: Entity,
    pub direction: CollisionDirection,
    pub collider_position: Position,
}
pub enum CollisionDirection {
    FromAbove,
    FromBelow,
    FromLeft,
    FromRight,
}

pub enum CollisionResult {
    Collided {
        entity: Entity,
        safe_position: Position,
    },
    NoCollision {
        position: Position,
    },
}
pub struct CollisionChecker<'a> {
    collider: &'a Collider,
    potential_collisions: Vec<(Entity, Collider)>,
    current_pos: Position,
}
impl<'a> CollisionChecker<'a> {
    pub fn first_collision_at_position(&self, at: Position) -> Option<Entity> {
        let collider = self.collider.offset_position(at);
        for (entity, positioned_collider) in self.potential_collisions.iter() {
            if positioned_collider.intersects_any(&collider) {
                return Some(*entity);
            }
        }
        None
    }

    pub fn first_collision_x(&self, distance: f32) -> CollisionResult {
        let mut pos = self.current_pos;
        let target = pos + vec2(distance, 0.);

        loop {
            let check_pos = pos + vec2(distance.signum(), 0.);
            if let Some(entity) = self.first_collision_at_position(check_pos) {
                return CollisionResult::Collided {
                    entity,
                    safe_position: Position::new(vec2(pos.to_point().x, pos.as_raw().y)),
                };
            }

            if target.to_point_i32().x == pos.to_point_i32().x {
                return CollisionResult::NoCollision { position: target };
            }
            pos = check_pos;
        }
    }

    pub fn first_collision_y(&self, distance: f32) -> CollisionResult {
        let mut pos = self.current_pos;
        let target = pos + vec2(0., distance);

        loop {
            let check_pos = pos + vec2(0., distance.signum());
            if let Some(entity) = self.first_collision_at_position(check_pos) {
                return CollisionResult::Collided {
                    entity,
                    safe_position: Position::new(vec2(pos.as_raw().x, pos.to_point().y)),
                };
            }

            if target.to_point_i32().y == pos.to_point_i32().y {
                return CollisionResult::NoCollision { position: target };
            }
            pos = check_pos;
        }
    }
}

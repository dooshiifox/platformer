use crate::{physics::AnyCollider, prelude::*};

#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
pub struct Circle {
    pub center: Vec2,
    pub radius: f32,
}
impl AnyCollider for Circle {
    fn top(&self) -> f32 {
        self.center.y + self.radius
    }
    fn bottom(&self) -> f32 {
        self.center.y - self.radius
    }
    fn left(&self) -> f32 {
        self.center.x - self.radius
    }
    fn right(&self) -> f32 {
        self.center.x + self.radius
    }

    fn offset(&self, offset: Vec2) -> Self {
        Self {
            radius: self.radius,
            center: offset + self.center,
        }
    }

    fn intersects_rect(&self, rect: Rectangle) -> bool {
        rect.intersects_circle(*self)
    }

    fn intersects_circle(&self, circle: Circle) -> bool {
        self.center.distance_squared(circle.center) < (self.radius + circle.radius).squared()
    }

    fn intersects_point(&self, point: Vec2) -> bool {
        self.center.distance_squared(point) < self.radius.squared()
    }

    fn intersects_line(&self, line: Line) -> bool {
        self.center
            .distance_squared(line.closest_point(self.center))
            < self.radius.squared()
    }
}

impl AnyCollider for Vec2 {
    fn top(&self) -> f32 {
        self.y
    }
    fn bottom(&self) -> f32 {
        self.y
    }
    fn left(&self) -> f32 {
        self.x
    }
    fn right(&self) -> f32 {
        self.x
    }

    fn offset(&self, offset: Vec2) -> Self {
        self + offset
    }

    fn intersects_rect(&self, rect: Rectangle) -> bool {
        rect.intersects_point(*self)
    }

    fn intersects_circle(&self, circle: Circle) -> bool {
        circle.intersects_point(*self)
    }

    fn intersects_point(&self, point: Vec2) -> bool {
        *self == point
    }

    fn intersects_line(&self, line: Line) -> bool {
        // this should be optimised
        Line::new(*self, *self).intersects_line(line)
    }
}

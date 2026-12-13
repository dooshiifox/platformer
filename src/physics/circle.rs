use crate::{physics::AnyCollider, prelude::*};

#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
pub struct Circle {
    pub center: Position,
    pub radius: f32,
}
impl AnyCollider for Circle {
    fn render(&self, gizmos: &mut Gizmos, color: Color) {
        gizmos.circle_2d(self.center.as_raw(), self.radius, color);
    }

    fn top(&self) -> f32 {
        self.center.as_raw().y + self.radius
    }
    fn bottom(&self) -> f32 {
        self.center.as_raw().y - self.radius
    }
    fn left(&self) -> f32 {
        self.center.as_raw().x - self.radius
    }
    fn right(&self) -> f32 {
        self.center.as_raw().x + self.radius
    }

    fn offset(&self, offset: Vec2) -> Self {
        Self {
            radius: self.radius,
            center: self.center + offset,
        }
    }

    fn intersects_rect(&self, rect: Rectangle) -> bool {
        rect.intersects_circle(*self)
    }

    fn intersects_circle(&self, circle: Circle) -> bool {
        self.center
            .as_raw()
            .distance_squared(circle.center.as_raw())
            < (self.radius + circle.radius).squared()
    }

    fn intersects_grid(&self, grid: &Grid) -> bool {
        grid.intersects_circle(*self)
    }

    fn intersects_point(&self, point: Vec2) -> bool {
        self.center.as_raw().distance_squared(point) < self.radius.squared()
    }

    fn intersects_line(&self, line: Line) -> bool {
        self.center
            .as_raw()
            .distance_squared(line.closest_point(self.center).as_raw())
            < self.radius.squared()
    }
}

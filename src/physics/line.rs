use crate::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
pub struct Line {
    pub start: Position,
    pub end: Position,
}
impl Line {
    pub fn new(start: Position, end: Position) -> Self {
        Self { start, end }
    }

    pub fn closest_point(self, point: Position) -> Position {
        let v = self.end - self.start;
        let t = (point - self.start).as_raw().dot(v.as_raw()) / v.as_raw().dot(v.as_raw());
        let t = t.clamp(0., 1.);
        self.start + v.as_raw() * t
    }
}
impl AnyCollider for Line {
    fn render(&self, gizmos: &mut Gizmos, color: Color) {
        gizmos.line_2d(self.start.as_raw(), self.end.as_raw(), color);
    }

    fn top(&self) -> f32 {
        self.start.as_raw().y.max(self.end.as_raw().y)
    }
    fn bottom(&self) -> f32 {
        self.start.as_raw().y.min(self.end.as_raw().y)
    }
    fn left(&self) -> f32 {
        self.start.as_raw().x.min(self.end.as_raw().x)
    }
    fn right(&self) -> f32 {
        self.start.as_raw().x.max(self.end.as_raw().x)
    }

    fn offset(&self, offset: Vec2) -> Self {
        Self::new(self.start + offset, self.end + offset)
    }

    fn intersects_rect(&self, rect: Rectangle) -> bool {
        rect.intersects_line(*self)
    }

    fn intersects_circle(&self, circle: Circle) -> bool {
        circle.intersects_line(*self)
    }

    fn intersects_grid(&self, grid: &Grid) -> bool {
        grid.intersects_line(*self)
    }

    fn intersects_point(&self, point: Vec2) -> bool {
        point.intersects_line(*self)
    }

    #[allow(clippy::needless_bool, reason = "cleaner this way")]
    fn intersects_line(&self, line: Line) -> bool {
        let b3 = (self.end - self.start).as_raw();
        let d = (line.end - line.start).as_raw();
        let b_dot_d_perp = b3.x * d.y - b3.y * d.x;
        if b_dot_d_perp == 0. {
            return false;
        }

        let c = (line.start - self.start).as_raw();
        let t = (c.x * d.y - c.y * d.x) / b_dot_d_perp;
        if t < 0. || t > 1. {
            return false;
        }

        let u = (c.x * b3.y - c.y * b3.x) / b_dot_d_perp;
        if u < 0. || u > 1. {
            return false;
        }

        true
    }
}

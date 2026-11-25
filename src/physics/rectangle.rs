use crate::{physics::AnyCollider, prelude::*};

/// A rectangle collider.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
pub struct Rectangle {
    pub center: Vec2,
    pub size: Vec2,
}
impl Rectangle {
    pub fn from_corners(corner_1: Vec2, corner_2: Vec2) -> Self {
        let size = (corner_1 - corner_2).abs();
        let bottom_left = corner_1.min(corner_2);
        let center = bottom_left + size / 2.;
        Rectangle { center, size }
    }

    pub fn left_line(self) -> Line {
        Line::new(
            vec2(self.left(), self.top()),
            vec2(self.left(), self.bottom()),
        )
    }
    pub fn right_line(self) -> Line {
        Line::new(
            vec2(self.right(), self.top()),
            vec2(self.right(), self.bottom()),
        )
    }
    pub fn top_line(self) -> Line {
        Line::new(
            vec2(self.left(), self.top()),
            vec2(self.right(), self.top()),
        )
    }
    pub fn bottom_line(self) -> Line {
        Line::new(
            vec2(self.left(), self.bottom()),
            vec2(self.right(), self.bottom()),
        )
    }

    pub fn get_sector(self, point: Vec2) -> PointSectors {
        let mut sector = PointSectors::Center;

        if point.x < self.left() {
            sector |= PointSectors::Left;
        } else if point.x >= self.right() {
            sector |= PointSectors::Right;
        }

        if point.y >= self.top() {
            sector |= PointSectors::Top;
        } else if point.y < self.bottom() {
            sector |= PointSectors::Bottom;
        }

        sector
    }

    pub fn union(self, other: Self) -> Self {
        let top = self.top().max(other.top());
        let bottom = self.bottom().min(other.bottom());
        let left = self.left().min(other.left());
        let right = self.right().max(other.right());
        Self::from_corners(vec2(left, top), vec2(right, bottom))
    }
}

impl AnyCollider for Rectangle {
    fn render(&self, gizmos: &mut Gizmos, color: Color) {
        gizmos.rect_2d(self.center, self.size, color);
    }

    fn top(&self) -> f32 {
        self.center.y + self.size.y / 2.
    }
    fn bottom(&self) -> f32 {
        self.center.y - self.size.y / 2.
    }
    fn left(&self) -> f32 {
        self.center.x - self.size.x / 2.
    }
    fn right(&self) -> f32 {
        self.center.x + self.size.x / 2.
    }

    fn offset(&self, offset: Vec2) -> Self {
        Self {
            size: self.size,
            center: offset + self.center,
        }
    }

    fn intersects_rect(&self, rect: Rectangle) -> bool {
        self.right() > rect.left()
            && self.bottom() < rect.top()
            && self.left() < rect.right()
            && self.top() > rect.bottom()
    }

    fn intersects_circle(&self, circle: Circle) -> bool {
        if self.intersects_point(circle.center) {
            return true;
        }

        let sector = self.get_sector(circle.center);
        if sector.contains(PointSectors::Top) && circle.intersects_line(self.top_line()) {
            return true;
        }
        if sector.contains(PointSectors::Bottom) && circle.intersects_line(self.bottom_line()) {
            return true;
        }
        if sector.contains(PointSectors::Left) && circle.intersects_line(self.left_line()) {
            return true;
        }
        if sector.contains(PointSectors::Right) && circle.intersects_line(self.right_line()) {
            return true;
        }

        false
    }

    fn intersects_grid(&self, grid: &Grid) -> bool {
        grid.intersects_rect(*self)
    }

    fn intersects_point(&self, point: Vec2) -> bool {
        point.x >= self.left()
            && point.y >= self.bottom()
            && point.x <= self.right()
            && point.y <= self.top()
    }

    fn intersects_line(&self, line: Line) -> bool {
        let from_sector = self.get_sector(line.start);
        let to_sector = self.get_sector(line.end);

        if from_sector == PointSectors::empty() && to_sector == PointSectors::empty() {
            return true;
        }
        if from_sector.intersects(to_sector) {
            return false;
        }

        let both = from_sector | to_sector;
        if both.contains(PointSectors::Top) && line.intersects_line(self.top_line()) {
            return true;
        }
        if both.contains(PointSectors::Bottom) && line.intersects_line(self.bottom_line()) {
            return true;
        }
        if both.contains(PointSectors::Left) && line.intersects_line(self.left_line()) {
            return true;
        }
        if both.contains(PointSectors::Right) && line.intersects_line(self.right_line()) {
            return true;
        }

        false
    }
}

bitflags! {
    /// The position of a point on a shape
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct PointSectors: u8 {
        const Center = 0b0000;
        const Top = 0b0001;
        const Bottom = 0b0010;
        const Left = 0b0100;
        const Right = 0b1000;
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_corners() {
        let rect = Rectangle::from_corners(vec2(0.0, -20.0), vec2(15., 10.));
        assert_eq!(rect.top(), 10.);
        assert_eq!(rect.bottom(), -20.);
        assert_eq!(rect.left(), 0.);
        assert_eq!(rect.right(), 15.);
    }

    #[test]
    fn test_intersection() {
        assert!(
            !Rectangle::from_corners(vec2(0.0, 0.0), vec2(10., 10.))
                .intersects_rect(Rectangle::from_corners(vec2(20.0, 20.0), vec2(30., 30.)))
        );
        assert!(
            Rectangle::from_corners(vec2(0.0, 0.0), vec2(10., 10.))
                .intersects_rect(Rectangle::from_corners(vec2(5.0, 5.0), vec2(15., 15.)))
        );
        assert!(
            !Rectangle::from_corners(vec2(0.0, 0.0), vec2(10., 10.))
                .intersects_rect(Rectangle::from_corners(vec2(0.0, 10.0), vec2(10., 15.)))
        );
    }
}

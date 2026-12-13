use crate::{physics::AnyCollider, prelude::*};

/// A rectangle collider.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
pub struct Rectangle {
    pub bottom_left: Position,
    pub size: Vec2,
}
impl Rectangle {
    pub fn from_corners(corner_1: Position, corner_2: Position) -> Self {
        let size = (corner_1 - corner_2).as_raw().abs();
        let bottom_left = corner_1.as_raw().min(corner_2.as_raw());
        Rectangle {
            bottom_left: bottom_left.into(),
            size,
        }
    }

    pub fn from_size_centered(size: Vec2) -> Self {
        Rectangle {
            bottom_left: (-size / 2.).into(),
            size,
        }
    }
    pub fn from_width_height_centered(width: f32, height: f32) -> Self {
        Self::from_size_centered(vec2(width, height))
    }

    pub fn left_line(self) -> Line {
        Line::new(
            vec2(self.left(), self.top()).into(),
            vec2(self.left(), self.bottom()).into(),
        )
    }
    pub fn right_line(self) -> Line {
        Line::new(
            vec2(self.right(), self.top()).into(),
            vec2(self.right(), self.bottom()).into(),
        )
    }
    pub fn top_line(self) -> Line {
        Line::new(
            vec2(self.left(), self.top()).into(),
            vec2(self.right(), self.top()).into(),
        )
    }
    pub fn bottom_line(self) -> Line {
        Line::new(
            vec2(self.left(), self.bottom()).into(),
            vec2(self.right(), self.bottom()).into(),
        )
    }

    pub fn get_sector(self, point: Position) -> PointSectors {
        let mut sector = PointSectors::Center;

        if point.as_raw().x < self.left() {
            sector |= PointSectors::Left;
        } else if point.as_raw().x >= self.right() {
            sector |= PointSectors::Right;
        }

        if point.as_raw().y >= self.top() {
            sector |= PointSectors::Top;
        } else if point.as_raw().y < self.bottom() {
            sector |= PointSectors::Bottom;
        }

        sector
    }

    pub fn union(self, other: Self) -> Self {
        let top = self.top().max(other.top());
        let bottom = self.bottom().min(other.bottom());
        let left = self.left().min(other.left());
        let right = self.right().max(other.right());
        Self::from_corners(vec2(left, top).into(), vec2(right, bottom).into())
    }

    pub fn top_right(self) -> Position {
        self.bottom_left + self.size
    }
    pub fn center(self) -> Position {
        self.bottom_left + self.size / 2.
    }
}

impl AnyCollider for Rectangle {
    fn render(&self, gizmos: &mut Gizmos, color: Color) {
        gizmos.rect_2d(self.center().as_raw(), self.size, color);
    }

    fn top(&self) -> f32 {
        self.top_right().as_raw().y
    }
    fn bottom(&self) -> f32 {
        self.bottom_left.as_raw().y
    }
    fn left(&self) -> f32 {
        self.bottom_left.as_raw().x
    }
    fn right(&self) -> f32 {
        self.top_right().as_raw().x
    }

    fn offset(&self, offset: Vec2) -> Self {
        Self {
            size: self.size,
            bottom_left: self.bottom_left + offset,
        }
    }

    fn intersects_rect(&self, rect: Rectangle) -> bool {
        self.right() > rect.left()
            && self.bottom() < rect.top()
            && self.left() < rect.right()
            && self.top() > rect.bottom()
    }

    fn intersects_circle(&self, circle: Circle) -> bool {
        if self.intersects_point(circle.center.as_raw()) {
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
        let rect = Rectangle::from_corners(vec2(0.0, -20.0).into(), vec2(15., 10.).into());
        assert_eq!(rect.top(), 10.);
        assert_eq!(rect.bottom(), -20.);
        assert_eq!(rect.left(), 0.);
        assert_eq!(rect.right(), 15.);
    }

    #[test]
    fn test_intersection() {
        assert!(
            !Rectangle::from_corners(vec2(0.0, 0.0).into(), vec2(10., 10.).into()).intersects_rect(
                Rectangle::from_corners(vec2(20.0, 20.0).into(), vec2(30., 30.).into())
            )
        );
        assert!(
            Rectangle::from_corners(vec2(0.0, 0.0).into(), vec2(10., 10.).into()).intersects_rect(
                Rectangle::from_corners(vec2(5.0, 5.0).into(), vec2(15., 15.).into())
            )
        );
        assert!(
            !Rectangle::from_corners(vec2(0.0, 0.0).into(), vec2(10., 10.).into()).intersects_rect(
                Rectangle::from_corners(vec2(0.0, 10.0).into(), vec2(10., 15.).into())
            )
        );
    }
}

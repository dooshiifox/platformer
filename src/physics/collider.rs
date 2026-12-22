//! Note that the majority of this is from a decompiled version of the
//! Monocle game engine

use enum_dispatch::enum_dispatch;

use super::rectangle::Rectangle;
use crate::prelude::*;

#[enum_dispatch]
pub trait AnyCollider
where
    Self: Sized,
{
    fn render(&self, gizmos: &mut Gizmos, color: Color);

    fn offset(&self, offset: Vec2) -> Self;
    fn offset_position(&self, position: impl Pos) -> Self {
        self.offset(position.to_pixel())
    }

    fn top(&self) -> f32;
    fn bottom(&self) -> f32;
    fn left(&self) -> f32;
    fn right(&self) -> f32;
    fn aabb(&self) -> Rectangle {
        Rectangle::from_corners(
            vec2(self.left(), self.top()).into(),
            vec2(self.right(), self.bottom()).into(),
        )
    }

    fn intersects_any(&self, other: &Collider) -> bool {
        other.shapes.iter().any(|shape| self.intersects(shape))
    }

    fn intersects(&self, other: &Shape) -> bool {
        match other {
            Shape::Rectangle(rectangle) => self.intersects_rect(*rectangle),
            Shape::Circle(circle) => self.intersects_circle(*circle),
            Shape::Grid(grid) => self.intersects_grid(grid),
            Shape::Point(point) => self.intersects_point(*point),
            Shape::Line(line) => self.intersects_line(*line),
        }
    }

    fn intersects_rect(&self, rect: Rectangle) -> bool;
    fn intersects_circle(&self, circle: Circle) -> bool;
    fn intersects_grid(&self, grid: &Grid) -> bool;
    fn intersects_point(&self, point: Vec2) -> bool;
    fn intersects_line(&self, line: Line) -> bool;
}

#[derive(Clone, Component, Debug, PartialEq, Reflect)]
#[require(Position)]
pub struct Collider {
    pub shapes: SmallVec<[Shape; 2]>,
}
impl Collider {
    pub fn rectangle(width: f32, height: f32) -> Self {
        Self {
            shapes: smallvec![Shape::rectangle(width, height)],
        }
    }

    pub fn grid(bottom_left: Position, tiles: Tiles) -> Self {
        Self {
            shapes: smallvec![Shape::grid(bottom_left, tiles)],
        }
    }

    pub fn point(point: Vec2) -> Self {
        Self {
            shapes: smallvec![Shape::point(point)],
        }
    }
}
macro_rules! collider_edge {
    ($self:ident $ord:ident $func:ident) => {
        $self
            .shapes
            .iter()
            .fold::<Option<f32>, _>(None, |acc, x| {
                let v = x.$func();
                Some(match acc {
                    None => v,
                    Some(acc) => acc.$ord(v),
                })
            })
            .expect("why werent there any shapes in this collider")
    };
}
impl AnyCollider for Collider {
    fn render(&self, gizmos: &mut Gizmos, color: Color) {
        for shape in &self.shapes {
            shape.render(gizmos, color);
        }
    }

    fn top(&self) -> f32 {
        collider_edge!(self max top)
    }
    fn bottom(&self) -> f32 {
        collider_edge!(self min bottom)
    }
    fn left(&self) -> f32 {
        collider_edge!(self min left)
    }
    fn right(&self) -> f32 {
        collider_edge!(self max right)
    }

    fn offset(&self, offset: Vec2) -> Self {
        Self {
            shapes: self.shapes.iter().map(|x| x.offset(offset)).collect(),
        }
    }

    fn intersects_rect(&self, rect: Rectangle) -> bool {
        self.shapes.iter().any(|shape| shape.intersects_rect(rect))
    }

    fn intersects_circle(&self, circle: Circle) -> bool {
        self.shapes
            .iter()
            .any(|shape| shape.intersects_circle(circle))
    }

    fn intersects_grid(&self, grid: &Grid) -> bool {
        self.shapes.iter().any(|shape| shape.intersects_grid(grid))
    }

    fn intersects_point(&self, point: Vec2) -> bool {
        self.shapes
            .iter()
            .any(|shape| shape.intersects_point(point))
    }

    fn intersects_line(&self, line: Line) -> bool {
        self.shapes.iter().any(|shape| shape.intersects_line(line))
    }
}

#[derive(Clone, Debug, PartialEq, Reflect)]
#[enum_dispatch(AnyCollider)]
pub enum Shape {
    Rectangle(Rectangle),
    Circle(Circle),
    Grid(Grid),
    Point(Vec2),
    Line(Line),
}
impl Shape {
    pub fn rectangle(width: f32, height: f32) -> Self {
        Self::Rectangle(Rectangle::from_width_height_centered(width, height))
    }

    pub fn grid(bottom_left: Position, tiles: Tiles) -> Self {
        Self::Grid(Grid::new(bottom_left, tiles))
    }

    pub fn point(point: Vec2) -> Self {
        Self::Point(point)
    }
}

impl AnyCollider for Vec2 {
    fn render(&self, gizmos: &mut Gizmos, color: Color) {
        gizmos.circle_2d(*self, 0.5, color);
    }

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

    fn intersects_grid(&self, grid: &Grid) -> bool {
        grid.intersects_point(*self)
    }

    fn intersects_point(&self, point: Vec2) -> bool {
        *self == point
    }

    fn intersects_line(&self, line: Line) -> bool {
        // this should be optimised
        Line::new(Position::new(*self), Position::new(*self)).intersects_line(line)
    }
}

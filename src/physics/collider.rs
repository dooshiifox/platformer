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
    fn offset(&self, offset: Vec2) -> Self;
    fn offset_position(&self, position: Position) -> Self {
        self.offset(position.to_point())
    }

    fn top(&self) -> f32;
    fn bottom(&self) -> f32;
    fn left(&self) -> f32;
    fn right(&self) -> f32;
    fn aabb(&self) -> Rectangle {
        Rectangle::from_corners(
            vec2(self.left(), self.top()),
            vec2(self.right(), self.bottom()),
        )
    }

    fn intersects_any(&self, other: &Collider) -> bool {
        other.shapes.iter().any(|shape| self.intersects(shape))
    }

    fn intersects(&self, other: &Shape) -> bool {
        match other {
            Shape::Rectangle(rectangle) => self.intersects_rect(*rectangle),
            Shape::Circle(circle) => self.intersects_circle(*circle),
            Shape::Point(point) => self.intersects_point(*point),
            Shape::Line(line) => self.intersects_line(*line),
        }
    }

    fn intersects_rect(&self, rect: Rectangle) -> bool;
    fn intersects_circle(&self, circle: Circle) -> bool;
    fn intersects_point(&self, point: Vec2) -> bool;
    fn intersects_line(&self, line: Line) -> bool;
}

#[derive(Clone, Component, Debug, PartialEq, Reflect)]
#[require(Position)]
pub struct Collider {
    shapes: SmallVec<[Shape; 2]>,
}
impl Collider {
    pub fn rectangle(width: f32, height: f32) -> Self {
        Self {
            shapes: smallvec![Shape::rectangle(width, height)],
        }
    }
}
impl AnyCollider for Collider {
    fn top(&self) -> f32 {
        self.shapes.iter().fold(0., |acc, x| acc.max(x.top()))
    }
    fn bottom(&self) -> f32 {
        self.shapes.iter().fold(0., |acc, x| acc.min(x.bottom()))
    }
    fn left(&self) -> f32 {
        self.shapes.iter().fold(0., |acc, x| acc.min(x.left()))
    }
    fn right(&self) -> f32 {
        self.shapes.iter().fold(0., |acc, x| acc.max(x.right()))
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

    fn intersects_point(&self, point: Vec2) -> bool {
        self.shapes
            .iter()
            .any(|shape| shape.intersects_point(point))
    }

    fn intersects_line(&self, line: Line) -> bool {
        self.shapes.iter().any(|shape| shape.intersects_line(line))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[enum_dispatch(AnyCollider)]
pub enum Shape {
    Rectangle(Rectangle),
    // Grid(Grid),
    Circle(Circle),
    Point(Vec2),
    Line(Line),
}
impl Shape {
    pub fn rectangle(width: f32, height: f32) -> Self {
        Self::Rectangle(Rectangle {
            size: vec2(width, height),
            center: default(),
        })
    }
}

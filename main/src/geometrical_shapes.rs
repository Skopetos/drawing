use raster::{Color, Image};

pub trait Drawable {
    fn draw(&self, image: &mut Image);
    fn color(&self) -> Color;
}

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

#[derive(Clone, Debug)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let _ = (width, height);
        todo!()
    }
}

impl Drawable for Point {
    fn draw(&self, image: &mut Image) {
        let _ = (self, image);
        todo!()
    }

    fn color(&self) -> Color {
        let _ = self;
        todo!()
    }
}

#[derive(Clone, Debug)]
pub struct Line {
    pub start: Point,
    pub end: Point,
}

impl Line {
    pub fn new(start: &Point, end: &Point) -> Self {
        Self {
            start: start.clone(),
            end: end.clone(),
        }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let _ = (width, height);
        todo!()
    }
}

impl Drawable for Line {
    fn draw(&self, image: &mut Image) {
        let _ = (self, image);
        todo!()
    }

    fn color(&self) -> Color {
        let _ = self;
        todo!()
    }
}

#[derive(Clone, Debug)]
pub struct Triangle {
    pub a: Point,
    pub b: Point,
    pub c: Point,
}

impl Triangle {
    pub fn new(a: &Point, b: &Point, c: &Point) -> Self {
        Self {
            a: a.clone(),
            b: b.clone(),
            c: c.clone(),
        }
    }
}

impl Drawable for Triangle {
    fn draw(&self, image: &mut Image) {
        let _ = (self, image);
        todo!()
    }

    fn color(&self) -> Color {
        let _ = self;
        todo!()
    }
}

#[derive(Clone, Debug)]
pub struct Rectangle {
    pub first: Point,
    pub second: Point,
}

impl Rectangle {
    pub fn new(first: &Point, second: &Point) -> Self {
        Self {
            first: first.clone(),
            second: second.clone(),
        }
    }
}

impl Drawable for Rectangle {
    fn draw(&self, image: &mut Image) {
        let _ = (self, image);
        todo!()
    }

    fn color(&self) -> Color {
        let _ = self;
        todo!()
    }
}

#[derive(Clone, Debug)]
pub struct Circle {
    pub center: Point,
    pub radius: i32,
}

impl Circle {
    pub fn new(center: &Point, radius: i32) -> Self {
        Self {
            center: center.clone(),
            radius,
        }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let _ = (width, height);
        todo!()
    }
}

impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        let _ = (self, image);
        todo!()
    }

    fn color(&self) -> Color {
        let _ = self;
        todo!()
    }
}

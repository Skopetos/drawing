use rand::Rng;
use raster::{Color, Image};

// Traits
pub trait Drawable {
    fn draw(&self, image: &mut Image);
    fn color(&self) -> Color;
}

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

// Shared drawing helpers

// Draw a line one pixel at a time between two endpoints.
fn draw_line_segment<T: Displayable>(canvas: &mut T, start: &Point, end: &Point, color: &Color) {
    let mut x0: i32 = start.x;
    let mut y0: i32 = start.y;
    let x1: i32 = end.x;
    let y1: i32 = end.y;
    
    let dx: i32 = (x1 - x0).abs();
    let sx: i32 = if x0 < x1 { 1 } else { -1 };
    let dy: i32 = -(y1 - y0).abs();
    let sy: i32 = if y0 < y1 { 1 } else { -1 };
    let mut error: i32 = dx + dy;

    loop {
        canvas.display(x0, y0, color.clone());

        if x0 == x1 && y0 == y1 {
            break;
        }

        let twice_error: i32 = 2 * error;

        if twice_error >= dy {
            error += dy;
            x0 += sx;
        }

        if twice_error <= dx {
            error += dx;
            y0 += sy;
        }
    }
}

// Plot the eight symmetric points generated at each circle step.
fn draw_circle_points<T: Displayable>(
    canvas: &mut T,
    center: &Point,
    x: i32,
    y: i32,
    color: &Color,
) {
    canvas.display(center.x + x, center.y + y, color.clone());
    canvas.display(center.x - x, center.y + y, color.clone());
    canvas.display(center.x + x, center.y - y, color.clone());
    canvas.display(center.x - x, center.y - y, color.clone());
    canvas.display(center.x + y, center.y + x, color.clone());
    canvas.display(center.x - y, center.y + x, color.clone());
    canvas.display(center.x + y, center.y - x, color.clone());
    canvas.display(center.x - y, center.y - x, color.clone());
}

// Point

#[derive(Clone, Debug)]
pub struct Point {
    // A point is stored directly as Cartesian image coordinates.
    pub x: i32,
    pub y: i32,
}

impl Point {
    // initialize a point with specific coordinates.
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn random(width: i32, height: i32) -> Self {
        if width <= 0 || height <= 0 {
            return Self::new(0, 0);
        }

        let mut rng: rand::prelude::ThreadRng = rand::thread_rng();
        let x: i32 = rng.gen_range(0..width);
        let y: i32 = rng.gen_range(0..height);

        Self::new(x, y)
    }
}

impl Drawable for Point {
    fn draw(&self, image: &mut Image) {
        let color: Color = self.color();
        image.display(self.x, self.y, color);
    }

    fn color(&self) -> Color {
        Color::red()
    }
}

// Line

#[derive(Clone, Debug)]
pub struct Line {
    // A line is represented by its two endpoints.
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
        Self::new(&Point::random(width, height), &Point::random(width, height))
    }
}

impl Drawable for Line {
    fn draw(&self, image: &mut Image) {
        let color = self.color();
        draw_line_segment(image, &self.start, &self.end, &color);
    }

    fn color(&self) -> Color {
        Color::blue()
    }
}

// Triangle

#[derive(Clone, Debug)]
pub struct Triangle {
    // A triangle is represented by its three vertices.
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
        let color = self.color();
        draw_line_segment(image, &self.a, &self.b, &color);
        draw_line_segment(image, &self.b, &self.c, &color);
        draw_line_segment(image, &self.c, &self.a, &color);
    }

    fn color(&self) -> Color {
        Color::green()
    }
}

// Rectangle

#[derive(Clone, Debug)]
pub struct Rectangle {
    // A rectangle is represented by two opposite corners.
    pub first: Point,
    pub second: Point,
}

impl Rectangle {
    pub fn new(first: &Point, second: &Point) -> Self {
        let left = first.x.min(second.x);
        let right = first.x.max(second.x);
        let top = first.y.min(second.y);
        let bottom = first.y.max(second.y);

        Self {
            first: Point::new(left, top),
            second: Point::new(right, bottom),
        }
    }
}

impl Drawable for Rectangle {
    fn draw(&self, image: &mut Image) {
        let top_left: Point = Point::new(self.first.x, self.first.y);
        let top_right: Point = Point::new(self.second.x, self.first.y);
        let bottom_left: Point = Point::new(self.first.x, self.second.y);
        let bottom_right: Point = Point::new(self.second.x, self.second.y);
        let color: Color = self.color();

        draw_line_segment(image, &top_left, &top_right, &color);
        draw_line_segment(image, &top_right, &bottom_right, &color);
        draw_line_segment(image, &bottom_right, &bottom_left, &color);
        draw_line_segment(image, &bottom_left, &top_left, &color);
    }

    fn color(&self) -> Color {
        Color::rgb(185, 125, 14)
    }
}

// Circle

#[derive(Clone, Debug)]
pub struct Circle {
    // A circle is represented by its center point and radius.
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
        if width <= 0 || height <= 0 {
            return Self::new(&Point::new(0, 0), 0);
        }

        let center: Point = Point::random(width, height);
        let max_radius: i32 = center
            .x
            .min(center.y)
            .min(width - 1 - center.x)
            .min(height - 1 - center.y)
            .max(0);

        let mut rng: rand::prelude::ThreadRng = rand::thread_rng();
        let radius: i32 = rng.gen_range(0..=max_radius);

        Self::new(&center, radius)
    }
}

impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        let color: Color = self.color();
        let mut x: i32 = self.radius.max(0);
        let mut y: i32 = 0;
        // Midpoint circle algorithm state.
        let mut error: i32 = 1 - x;

        while x >= y {
            draw_circle_points(image, &self.center, x, y, &color);
            y += 1;

            if error < 0 {
                error += 2 * y + 1;
            } else {
                x -= 1;
                error += 2 * (y - x) + 1;
            }
        }
    }

    fn color(&self) -> Color {
        Color::rgb(255, 0, 255)
    }
}

// Tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_random_stays_within_bounds() {
        let width = 100;
        let height = 80;

        for _ in 0..1_000 {
            let point = Point::random(width, height);
            assert!(point.x >= 0 && point.x < width);
            assert!(point.y >= 0 && point.y < height);
        }
    }

    #[test]
    fn line_random_uses_points_within_bounds() {
        let width = 120;
        let height = 90;

        for _ in 0..1_000 {
            let line = Line::random(width, height);
            assert!(line.start.x >= 0 && line.start.x < width);
            assert!(line.start.y >= 0 && line.start.y < height);
            assert!(line.end.x >= 0 && line.end.x < width);
            assert!(line.end.y >= 0 && line.end.y < height);
        }
    }

    #[test]
    fn circle_random_stays_within_bounds() {
        let width = 150;
        let height = 110;

        for _ in 0..1_000 {
            let circle = Circle::random(width, height);
            assert!(circle.center.x >= 0 && circle.center.x < width);
            assert!(circle.center.y >= 0 && circle.center.y < height);
            assert!(circle.radius >= 0);
            assert!(circle.center.x - circle.radius >= 0);
            assert!(circle.center.y - circle.radius >= 0);
            assert!(circle.center.x + circle.radius < width);
            assert!(circle.center.y + circle.radius < height);
        }
    }

    #[test]
    fn rectangle_new_normalizes_reversed_points() {
        let rectangle = Rectangle::new(&Point::new(150, 300), &Point::new(50, 60));

        assert_eq!(rectangle.first.x, 50);
        assert_eq!(rectangle.first.y, 60);
        assert_eq!(rectangle.second.x, 150);
        assert_eq!(rectangle.second.y, 300);
    }

    #[test]
    fn line_new_supports_zero_length_lines() {
        let point = Point::new(42, 42);
        let line = Line::new(&point, &point);

        assert_eq!(line.start.x, 42);
        assert_eq!(line.start.y, 42);
        assert_eq!(line.end.x, 42);
        assert_eq!(line.end.y, 42);
    }
}

mod geometrical_shapes;

use geometrical_shapes as gs;
use gs::{Displayable, Drawable};
use raster::{Color, Image};

fn main() {
    let mut image: Image = Image::blank(1000, 1000);

    // Draw the shapes that support random placement inside the image bounds.
    let point = gs::Point::random(image.width, image.height);
    point.draw(&mut image);

    let line = gs::Line::random(image.width, image.height);
    line.draw(&mut image);

    // Draw the fixed shapes from the assignment example.
    let rectangle = gs::Rectangle::new(&gs::Point::new(150, 300), &gs::Point::new(50, 60));
    rectangle.draw(&mut image);

    let triangle = gs::Triangle::new(
        &gs::Point::new(500, 500),
        &gs::Point::new(250, 700),
        &gs::Point::new(700, 800),
    );
    triangle.draw(&mut image);

    let circle = gs::Circle::random(image.width, image.height);
    circle.draw(&mut image);

    // Write the final canvas to disk.
    raster::save(&image, "image.png").unwrap();
}

impl Displayable for Image {
    fn display(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.set_pixel(x, y, color).unwrap();
        }
    }
}

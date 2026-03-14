use rand::Rng;
use raster::{Color, Image};

pub trait Drawable {
    fn draw(&self, image: &mut Image);
    fn color(&self) -> Color;
}

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

pub struct Point {
    pub x: i32,
    pub y: i32,
    color: Color,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { 
            x: x, 
            y: y,
            color:random_color() }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();

        Self {
            x: rng.gen_range(0..width),
            y: rng.gen_range(0..height),
            color: random_color(),
        }
    }
}

pub struct Line {
    p1: Point,
    p2: Point,
    color: Color,
}
pub struct Rectangle {
    p1: Point,
    p2: Point,
    color: Color,
}
pub struct Triangle{
    p1: Point,
    p2: Point,
    p3: Point,
    color: Color,
}

pub struct Circle{
    center: Point,
    radius: i32,
    color: Color,
}

impl Line {
    pub fn new(p1: &Point, p2: &Point) -> Self {
        Self {
            p1: Point::new(p1.x, p1.y),
            p2: Point::new(p2.x, p2.y),
            color: random_color(),
        }
    }
    pub fn random(width: i32, height: i32) -> Self {
        Self {
            p1: Point::random(width, height),
            p2: Point::random(width, height),
            color: random_color(),
        }
    }
    fn draw_with_color(&self, image: &mut Image, color:Color) {
        //line starting point (changes with every pixel)
        let mut x0 = self.p1.x;
        let mut y0 = self.p1.y;

        //line ending point 
        let x1 =self.p2.x;
        let y1=self.p2.y;

        //absolute horizontal distance between starting and end point
        let dx=(x1-x0).abs();
        //negative vertical distane between starting and end point
        let dy= -(y1-y0).abs();

        //horizontal step direction
        let sx = if x0 <x1 {1} else {-1};
        //vertical setp direction
        let sy=if y0 <y1 {1} else {-1};

        //difference between pixel line and mathematical line
        let mut err = dx+dy;

        loop{
            image.display(x0,y0,color.clone());

            if x0 == x1 && y0 == y1{
                break;
            }

            let e2 = 2*err;

            if e2>=dy{
                err+=dy;
                x0+=sx;
            }

            if e2<=dx{
                err+=dx;
                y0+=sy;
            }
        }
    }

}


impl Rectangle {
    pub fn new(p1: &Point, p2: &Point) -> Self {
        let x_min = p1.x.min(p2.x);
        let x_max = p1.x.max(p2.x);
        let y_min = p1.y.min(p2.y);
        let y_max = p1.y.max(p2.y);

        Self {
            p1: Point::new(x_min, y_min),
            p2: Point::new(x_max, y_max),
            color: random_color(),
        }
    }
}

impl Triangle {
    pub fn new(p1: &Point, p2: &Point, p3: &Point) -> Self {
        Self{
            p1: Point::new(p1.x, p1.y),
            p2: Point::new(p2.x, p2.y),
            p3: Point::new(p3.x, p3.y),
            color: random_color(),
        }
    }
}

impl Circle {

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();

        //minimum radius 2 as 1 would have no distance from center
        let r_min=2;

        //center should allow for minimum radius
        let cx = rng.gen_range(r_min..(width-r_min));
        let cy= rng.gen_range(r_min..(height-r_min));

        //maximum radius should not exceed image limits
        let r_max=(cx).min(cy).min(width-cx-1).min(height-cy-1);
                        
        //ensure r_max is at least r_min
        let r_max=r_max.max(r_min);


        Self{
            center: Point::new(cx, cy),
            radius: rng.gen_range(r_min..=r_max),
            color: random_color(),
        }
    }
}

impl Drawable for Point {
    fn draw(&self, image: &mut Image) {
        image.display(self.x, self.y, self.color())
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}

impl Drawable for Line {
    fn draw(&self, image: &mut Image) {
        self.draw_with_color(image, self.color());
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}

impl Drawable for Rectangle {
    fn draw(&self, image: &mut Image) {

        //horizontal lines
        for x in self.p1.x..self.p2.x{
            image.display(x,self.p1.y,self.color());
            image.display(x, self.p2.y,self.color());
        }

        //vertical lines
        for y in self.p1.y..self.p2.y{
            image.display(self.p1.x, y, self.color());
            image.display(self.p2.x,y, self.color());
        }
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}

impl Drawable for Triangle {
    fn draw(&self, image: &mut Image) {
      

        Line:: new (&self.p1, &self.p2).draw_with_color(image,self.color());
        Line:: new (&self.p2, &self.p3).draw_with_color(image,self.color());
        Line:: new(&self.p3, &self.p1).draw_with_color(image,self.color());
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}

impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        let cx = self.center.x;
        let cy=self.center.y;
        let r=self.radius;

        let r2=r*r; //radius squared for distance comparison

        //loop through a square region around the circle center
        for x in (cx-r)..=(cx+r){
            for y in (cy-r)..=(cy+r){
                let dx=x-cx; // horizontal distance from center
                let dy=y-cy; // vertical distance from center

                let dist = dx * dx +dy * dy; //squared distance from center

                //if squared distance is close enough to squared radius, draw the pixel
                if (dist - r2).abs() <=r{
                    image.display(x,y,self.color.clone());
                }
            }
        }
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}

fn random_color()->Color{
    let mut rng=rand::thread_rng();

    Color:: rgb(
        rng.gen_range(0..=255),
        rng.gen_range(0..=255),
        rng.gen_range(0..=255),
    )
}

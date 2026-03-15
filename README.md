# Drawing Shapes in Rust

## Overview

This project generates an image containing several geometric shapes
drawn with random colors. It demonstrates Rust concepts such as traits,
modules, structs, random generation, and image manipulation.

The program creates a 1000x1000 image, draws several shapes onto it, and
saves the result as **image.png**.

------------------------------------------------------------------------

# Features

The program supports drawing the following shapes:

-   Point
-   Line
-   Rectangle
-   Triangle
-   Circle

Each shape is drawn with a random color (except black).

------------------------------------------------------------------------

# Project Structure

drawing/ ├── src/ │ ├── main.rs │ └── geometrical_shapes.rs ├──
Cargo.toml └── README.md

## main.rs

Creates the image and draws shapes onto it using the shapes defined in
the `geometrical_shapes` module.

Operations performed: - Draw a random line - Draw a random point - Draw
a rectangle - Draw a triangle - Draw multiple random circles - Save the
result as `image.png`

## geometrical_shapes.rs

Contains the implementation of: - Traits - Shape structures - Drawing
algorithms - Random generation - Unit tests

Shapes implemented: Point, Line, Rectangle, Triangle, Circle

Each shape implements the `Drawable` trait and knows how to draw itself
on an image.

------------------------------------------------------------------------

# Traits

## Drawable

Represents objects that can be drawn.

trait Drawable { fn draw(&self, image: &mut Image); fn color(&self) -\>
Color; }

## Displayable

Represents objects that can display a pixel.

trait Displayable { fn display(&mut self, x: i32, y: i32, color: Color);
}

The `Image` type implements this trait so shapes can place pixels on it.

------------------------------------------------------------------------

# Random Generation

Random shapes can be created using:

-   `Point::random(width, height)`
-   `Line::random(width, height)`
-   `Circle::random(width, height)`

These functions ensure shapes stay inside image bounds.

------------------------------------------------------------------------

# Unit Tests

Unit tests verify that:

-   Random points stay within bounds
-   Rectangles handle reversed points correctly
-   Lines with identical start and end points do not crash
-   Random circles remain inside image boundaries

------------------------------------------------------------------------

# Dependencies

Add the following to Cargo.toml:

[dependencies](#dependencies) rand = "0.8" raster = "0.2"

------------------------------------------------------------------------

# Running the Program

cargo run

After running, the program will generate:

image.png

------------------------------------------------------------------------

# Concepts Practiced

-   Traits
-   Modules
-   Struct design
-   Random value generation
-   Basic raster graphics
-   Unit testing

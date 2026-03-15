# Drawing Shapes in Rust

A small Rust project that generates a PNG image by drawing colorful geometric shapes on a `1000 × 1000` canvas.

## Overview

This project was built as part of the **drawing** exercise.  
It focuses on implementing shapes and rendering them manually with Rust using traits, structs, modules, random generation, and basic raster graphics.

The program:

- creates a blank image,
- draws several geometric shapes,
- assigns a random non-black color to each shape,
- saves the final result as `image.png`.

## Features

Implemented shapes:

- `Point`
- `Line`
- `Rectangle`
- `Triangle`
- `Circle`

Implemented behavior:

- random point generation
- random line generation
- random circle generation
- drawing shapes through a shared trait
- safe pixel rendering within image bounds
- unit tests for core logic and edge cases

## Project Structure

```text
drawing/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs
    └── geometrical_shapes.rs
```

### `src/main.rs`

This is the entry point of the program.

It:

1. creates a blank `1000 × 1000` image,
2. draws a random line,
3. draws a random point,
4. draws a rectangle,
5. draws a triangle,
6. draws multiple random circles,
7. saves the final image as `image.png`.

### `src/geometrical_shapes.rs`

This file contains:

- the `Drawable` trait,
- the `Displayable` trait,
- the shape definitions,
- the drawing logic for each shape,
- random generators for supported shapes,
- unit tests.

## Traits

### `Drawable`

This trait is implemented by every shape that can draw itself onto an image.

```rust
pub trait Drawable {
    fn draw(&self, image: &mut Image);
    fn color(&self) -> Color;
}
```

### `Displayable`

This trait represents anything that can place a pixel at a given position.

```rust
pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}
```

In this project, `raster::Image` implements `Displayable`, so shapes can render themselves by calling `display()`.

## Shapes

### `Point`

A single pixel with coordinates `(x, y)` and a color.

### `Line`

Defined by two points.  
The line is drawn pixel by pixel between its endpoints.

### `Rectangle`

Defined by two corner points.  
The constructor normalizes the coordinates so reversed points still create a valid rectangle.

### `Triangle`

Defined by three points.  
It is drawn by rendering three lines between the vertices.

### `Circle`

Defined by a center point and a radius.  
The circle is drawn by checking which pixels lie close to the circle boundary.

## Random Generation

The following associated functions are implemented:

```rust
Point::random(width, height)
Line::random(width, height)
Circle::random(width, height)
```

These functions ensure generated shapes stay inside the image boundaries.

## Unit Tests

The project includes unit tests inside `geometrical_shapes.rs`.

They verify that:

- random points stay within bounds,
- rectangles work even when points are given in reverse order,
- a line with the same start and end point does not fail,
- random circles always stay inside the image.

Run the tests with:

```bash
cargo test
```

## Dependencies

Add these dependencies to `Cargo.toml`:

```toml
[dependencies]
rand = "0.8"
raster = "0.2"
```

## Running the Project

Build and run with:

```bash
cargo run
```

After running, the program generates:

```text
image.png
```

## Learning Goals

This project practices:

- Rust traits
- modules
- struct-based design
- image drawing with pixels
- random value generation
- unit testing
- boundary-safe rendering

## Notes

- Each shape is assigned a random color.
- Black is excluded from random generation.
- The image output is saved in PNG format.

## References

- [Rust Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [Raster crate documentation](https://docs.rs/raster)

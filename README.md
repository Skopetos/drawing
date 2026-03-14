# Geometrical Shapes Drawing

This project implements the assignment described in [`project_askings.md`](/home/giannispap29/Documents/drawing/project_askings.md).

It draws geometrical shapes into an image using the `raster` crate and organizes the shape logic inside a Rust module called `geometrical_shapes`.

## Project Structure

- `main/src/main.rs`
  - Contains the assignment usage code.
  - Creates a blank image.
  - Draws the required shapes.
  - Saves the result as `image.png`.
- `main/src/geometrical_shapes.rs`
  - Contains the `Drawable` and `Displayable` traits.
  - Contains the implementations for `Point`, `Line`, `Triangle`, and `Rectangle`.
  - Contains helper functions for line drawing.
  - Contains unit tests.
- `main/Cargo.toml`
  - Declares the required dependencies: `raster` and `rand`.

## Implemented Requirements

- Copied the provided usage code into `main.rs`.
- Created the `geometrical_shapes` module in a separate file.
- Added the required traits:
  - `Drawable`
  - `Displayable`
- Implemented the required shapes:
  - `Point`
  - `Line`
  - `Triangle`
  - `Rectangle`
- Added the required constructors:
  - `Point::new(x, y)`
  - `Line::new(&Point, &Point)`
  - `Triangle::new(&Point, &Point, &Point)`
  - `Rectangle::new(&Point, &Point)`
- Added the required random constructors:
  - `Point::random(width, height)`
  - `Line::random(width, height)`
- Implemented `draw()` and `color()` for each shape.
- Each constructed shape instance now receives its own random color.
- Normalized `Rectangle::new()` so reversed points are handled correctly.
- Ensured random shapes stay inside image bounds.
- Generated `image.png` successfully.

## Drawing Behavior

- `Point`
  - Draws a single pixel.
  - Color: random per point instance.
- `Line`
  - Draws a line between two endpoints.
  - Color: random per line instance.
- `Triangle`
  - Draws the three triangle edges.
  - Color: random per triangle instance.
- `Rectangle`
  - Draws the four rectangle sides.
  - Color: random per rectangle instance.

## Bounds Handling

- `Point::random(width, height)` generates coordinates inside the image.
- `Line::random(width, height)` creates a line from two in-bounds points.
- `Displayable for Image` prevents out-of-bounds pixels from being written.

## Tests

Unit tests are implemented inside `main/src/geometrical_shapes.rs`.

The tests verify:

- random points stay inside image bounds
- random line endpoints stay inside image bounds
- rectangles are initialized correctly even with reversed points
- zero-length lines are supported

## How To Run

From the `main/` directory:

```bash
cargo run
```

This generates:

- `main/image.png`

## How To Test

From the `main/` directory:

```bash
cargo test
```

## Notes

- Bonus shapes `Pentagon` and `Cube` were not implemented because they are optional.
- The `geometrical_shapes` logic stays in a single file, but it is organized by shape sections for readability.

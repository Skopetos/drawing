# TODO

- [x] Implement `Point::random(width, height)`.
- [x] Implement `Line::random(width, height)`.
- [x] Implement `Circle::random(width, height)`.

- [x] Implement `Drawable::draw` for `Point`.
- [x] Implement `Drawable::draw` for `Line`.
- [x] Implement `Drawable::draw` for `Triangle`.
- [x] Implement `Drawable::draw` for `Rectangle`.
- [x] Implement `Drawable::draw` for `Circle`.

- [x] Implement `Drawable::color` for `Point`.
- [x] Implement `Drawable::color` for `Line`.
- [x] Implement `Drawable::color` for `Triangle`.
- [x] Implement `Drawable::color` for `Rectangle`.
- [x] Implement `Drawable::color` for `Circle`.

- [x] Ensure each shape uses a different color.
- [x] Decide and document the internal representation for each shape where needed.

- [x] Confirm `Rectangle::new` handles points passed in reverse order correctly.
- [x] Confirm edge-case behavior for `Line::new` when both points are the same.
- [x] Validate that random shapes stay within image bounds.

- [x] Add unit tests inside `main/src/geometrical_shapes.rs`.
- [x] Test that random point generation never exceeds the given width and height.
- [x] Test that random line generation uses points within image bounds.
- [x] Test that random circle generation stays within image bounds.
- [x] Test rectangle initialization with reversed points.
- [x] Test a zero-length line.

- [ ] Run `cargo test`.
- [ ] Run the program and verify it writes `image.png`.

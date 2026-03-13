# TODO

- [ ] Implement `Point::random(width, height)`.
- [ ] Implement `Line::random(width, height)`.
- [ ] Implement `Circle::random(width, height)`.

- [ ] Implement `Drawable::draw` for `Point`.
- [ ] Implement `Drawable::draw` for `Line`.
- [ ] Implement `Drawable::draw` for `Triangle`.
- [ ] Implement `Drawable::draw` for `Rectangle`.
- [ ] Implement `Drawable::draw` for `Circle`.

- [ ] Implement `Drawable::color` for `Point`.
- [ ] Implement `Drawable::color` for `Line`.
- [ ] Implement `Drawable::color` for `Triangle`.
- [ ] Implement `Drawable::color` for `Rectangle`.
- [ ] Implement `Drawable::color` for `Circle`.

- [ ] Ensure each shape uses a different color.
- [ ] Decide and document the internal representation for each shape where needed.

- [ ] Confirm `Rectangle::new` handles points passed in reverse order correctly.
- [ ] Confirm edge-case behavior for `Line::new` when both points are the same.
- [ ] Validate that random shapes stay within image bounds.

- [ ] Add unit tests inside `main/src/geometrical_shapes.rs`.
- [ ] Test that random point generation never exceeds the given width and height.
- [ ] Test that random line generation uses points within image bounds.
- [ ] Test that random circle generation stays within image bounds.
- [ ] Test rectangle initialization with reversed points.
- [ ] Test a zero-length line.

- [ ] Run `cargo test`.
- [ ] Run the program and verify it writes `image.png`.


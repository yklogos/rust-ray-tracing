# Rust Ray Tracer

A small ray tracer written in Rust while learning the fundamentals of computer graphics and physically-based rendering.

The renderer implements the basic ideas behind ray tracing: casting rays from a camera, testing intersections with objects, and computing colors based on surface normals or the background.

Current features:

* Ray–sphere intersection
* Surface normal shading
* Gradient sky background
* PPM image output

## Run

```
cargo run > image.ppm
```

Convert the output if needed:

```
convert image.ppm image.png
```

## Credits

This project was built while following these resources:

* **Ray Tracing in One Weekend**
  https://raytracing.github.io/books/RayTracingInOneWeekend.html

* **Ray Tracing Tutorial Video**
  https://www.youtube.com/watch?v=1ZhIWonhTGM

Both resources provide excellent explanations of the math and rendering concepts behind this implementation.

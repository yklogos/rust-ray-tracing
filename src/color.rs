use std::io::Write;

pub struct Color {
    r : f64,
    g : f64,
    b : f64,
}

impl Color {
    pub fn new(r: f64, g: f64, b: f64) -> Color {
        Color {r, g, b}
    }
}

pub fn write_color(out: &mut impl Write, pixel_color: Color) {
    let rbyte = (pixel_color.r * 255.999) as usize; 
    let gbyte = (pixel_color.g * 255.999) as usize; 
    let bbyte = (pixel_color.b * 255.999) as usize; 

    write!(out, "{rbyte} {gbyte} {bbyte}").unwrap();
}

use std::io::Write;
use std::ops::{Add, Mul};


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

impl Add for Color {
    type Output = Color;

    fn add(self, other: Color) -> Color {
        Color::new(self.r + other.r, self.g + other.g, self.b + other.b)

    }
}

impl<T> Mul<T> for Color
where
    T: Into<f64> + Copy
{
    type Output = Color;

    fn mul(self, t: T) -> Color {
        let t = t.into();
        Color::new(self.r * t, self.g * t, self.b * t)
    }
}

pub fn write_color(out: &mut impl std::io::Write, pixel_color: Color) {
    let rbyte = (pixel_color.r * 255.999) as i32;
    let gbyte = (pixel_color.g * 255.999) as i32;
    let bbyte = (pixel_color.b * 255.999) as i32;

    writeln!(out, "{rbyte} {gbyte} {bbyte}").unwrap();
}

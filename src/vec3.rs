use std::ops::{Add, Div, Mul, Sub};

#[derive(Copy, Clone, Default, Debug, PartialEq)]
pub struct Vec3 {
    pub x : f64,
    pub y : f64,
    pub z : f64,
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3 {x, y, z}
    }

    pub fn zero() -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }

    pub fn length(&self) -> f64 {
        self.length_squared().sqrt()
    }

    pub fn length_squared(&self) -> f64 {
        self.x*self.x + self.y*self.y + self.z*self.z
    }

    pub fn unit_vector(&self) -> Vec3 {
        *self / self.length()
    }

    pub fn dot(self, other: Vec3) -> f64 {
        (self.x * other.x + self.y * other.y + self.z * other.z)
    }
}

impl Add for Vec3 {
    type Output = Vec3;

    fn add(self, other: Vec3) -> Vec3 {
        Vec3::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for Vec3 {
    type Output = Vec3;

    fn sub(self, other: Vec3) -> Vec3 {
        Vec3::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl<T> Mul<T> for Vec3
where
    T: Into<f64> + Copy
{
    type Output = Vec3;

    fn mul(self, t: T) -> Vec3 {
        let t = t.into();
        Vec3::new(self.x * t, self.y * t, self.z * t)
    }
}

impl<T> Div<T> for Vec3
where
    T: Into<f64> + Copy
{
    type Output = Vec3;

    fn div(self, t: T) -> Vec3 {
        let t = t.into();
        Vec3::new(self.x / t, self.y / t, self.z / t)
    }
}

pub type Point3 = Vec3;

#[cfg(test)]
mod tests {

    use crate::vec3::Vec3;

    #[test]
    fn test_add() {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, 5.0, 6.0);
        assert_eq!(a + b, Vec3::new(5.0, 7.0, 9.0));
    }

    #[test]
    fn test_sub() {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, 5.0, 6.0);
        assert_eq!(a - b, Vec3::new(-3.0, -3.0, -3.0));
    }

    #[test]
    fn test_muli32() {
        let a = Vec3::new(2.0, 4.0, 6.0);
        let b = 2;
        assert_eq!(a * b, Vec3::new(4.0, 8.0, 12.0));
    }

    #[test]
    fn test_mulf64() {
        let a = Vec3::new(2.0, 4.0, 6.0);
        let b = 2.0;
        assert_eq!(a * b, Vec3::new(4.0, 8.0, 12.0));
    }

    #[test]
    fn test_subi32() {
        let a = Vec3::new(2.0, 2.0, 2.0);
        let b: i32 = 2;
        assert_eq!(a / b, Vec3::new(1.0, 1.0, 1.0));
    }

    #[test]
    fn test_subf64() {
        let a = Vec3::new(2.0, 2.0, 2.0);
        let b: f64 = 2.0;
        assert_eq!(a / b, Vec3::new(1.0, 1.0, 1.0));
    }
}

use crate::hittable::{Hittable, HitRecord};
use crate::ray::{Ray};
use crate::vec3::{Point3, Vec3};

#[derive(Default)]
pub struct Sphere {
    pub center: Point3,
    pub radius: f64,
}

impl Sphere {
    pub fn new(center: Point3, radius: f64) -> Sphere {
        Sphere {center, radius}
    }
}

fn dot_product(a: Vec3, b: Vec3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

impl Hittable for Sphere {
    fn hit(&self, r: Ray, ray_tmin: f64, ray_tmax: f64, rec: HitRecord) -> Option<HitRecord> {
        let oc = self.center - r.origin;
        let a = r.direction.length_squared();
        let h =  r.direction.dot(oc);
        let c = oc.length_squared() - self.radius * self.radius;
        let delta = h*h - a*c;
        if delta < 0.0 {
            return None
        } else {}
        let sqrtd = delta.sqrt();
        let mut root = (h - sqrtd) / a;
        if(root <= ray_tmin || ray_tmax <= root) {
            root = (h + sqrtd) / a;
            if(root <= ray_tmin || ray_tmax <= root) {
                return None
            }
        }

        let p = r.at(root);
        let normal = (p - self.center) / self.radius;
        let mut hit_record: HitRecord = HitRecord::new(r.at(root), (r.at(root) - self.center) / self.radius, root, true);
        hit_record.set_face_normal(r, normal);
        Some(hit_record)
    }
}

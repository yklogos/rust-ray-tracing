use core::f64;

use crate::hittable::{Hittable, HitRecord};
use crate::ray::{Ray};

#[derive(Default)]
pub struct HittableList<T> where T: Hittable {
    pub hittable_list: Vec<T>,
}

impl<T: Hittable> HittableList<T> {
    pub fn add(&mut self, object: T) {
        self.hittable_list.push(object);
    }

    pub fn clear(&mut self) {
        self.hittable_list.clear();
    }

}

impl<T: Hittable> Hittable for HittableList<T> {
    fn hit(&self, r: Ray, ray_tmin: f64, ray_tmax: f64, _: HitRecord) -> Option<HitRecord> {

        let mut closest_so_far = ray_tmax;
        let mut hit_record: Option<HitRecord> = None;

        for object in &self.hittable_list {

            if let Some(temp_rec) =
                object.hit(r, ray_tmin, closest_so_far, HitRecord::default())
            {
                closest_so_far = temp_rec.t;
                hit_record = Some(temp_rec);
            }
        }

        hit_record
    }
}
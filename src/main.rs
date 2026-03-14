mod color;
mod hittable;
mod hittable_list;
mod ray;
mod sphere;
mod vec3;

use color::{Color, write_color};
use hittable::{Hittable, HitRecord};
use hittable_list::{HittableList};
use ray::{Ray};
use sphere::{Sphere};
use vec3::{Point3, Vec3};

use std::cmp::max;

fn ray_color<T>(r: Ray, world: &T) -> Color 
where T: Hittable 
{
    if let Some(rec) = world.hit(r, 0.0, f64::MAX, HitRecord::default()) {
        let N = rec.normal;
        return Color::new(N.x + 1.0, N.y + 1.0, N.z + 1.0) * 0.5;
    }

    let unit_direction = r.direction.unit_vector();
    let a = 0.5 * (unit_direction.y + 1.0);

    Color::new(1.0,1.0,1.0)*(1.0-a) + Color::new(0.5,0.7,1.0)*a
}

fn main() {
    let aspect_ratio = 16.0 / 9.0;
    let image_width = 400;

    let image_height = max(1, (image_width as f64 / aspect_ratio) as i32);

    let mut world = HittableList::default();
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5));
    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0));

    let focal_length = 1.0;
    let viewport_height = 2.0;
    let viewport_width = viewport_height * aspect_ratio;
    let camera_center = Point3::new(0.0, 0.0, 0.0);

    let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
    let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

    let pixel_delta_u = viewport_u / image_width;
    let pixel_delta_v = viewport_v / image_height;

    let viewport_upper_left = camera_center - Vec3::new(0.0, 0.0, focal_length) - (viewport_u / 2) - (viewport_v / 2);
    let pixel00_loc = viewport_upper_left + (pixel_delta_u + pixel_delta_v) * 0.5;

    let mut out = std::io::stdout();

    println!("P3\n{image_width} {image_height}\n255");

    for j in 0..image_height {
        for i in 0..image_width {
            let pixel_center = pixel00_loc + (pixel_delta_u * i) + (pixel_delta_v * j);
            let ray_direction = pixel_center - camera_center;
            let r = Ray::new(camera_center, ray_direction);
            let pixel_color = ray_color(r, &world);

            write_color(&mut out, pixel_color);
        }
    }
}

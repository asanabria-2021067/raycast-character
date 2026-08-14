use raylib::prelude::{Color, Vector3};

use crate::ray::Ray;

pub struct Sphere {
    pub center: Vector3,
    pub radius: f32,
    pub color: Color,
}

impl Sphere {
    pub fn ray_intersect(&self, ray: &Ray) -> Option<f32> {
        let oc = ray.origin - self.center;
        let a = ray.direction.dot(ray.direction);
        let b = 2.0 * oc.dot(ray.direction);
        let c = oc.dot(oc) - self.radius * self.radius;
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 {
            return None;
        }

        let sqrt_disc = disc.sqrt();
        let t0 = (-b - sqrt_disc) / (2.0 * a);
        if t0 > 1e-4 {
            return Some(t0);
        }
        let t1 = (-b + sqrt_disc) / (2.0 * a);
        if t1 > 1e-4 {
            return Some(t1);
        }
        None
    }
}

use raylib::prelude::Vector3;

use crate::ray::Ray;

pub struct Camera {
    pub origin: Vector3,
    pub width: i32,
    pub height: i32,
    pub fov: f32,
}

impl Camera {
    pub fn new(width: i32, height: i32, fov: f32) -> Self {
        Self {
            origin: Vector3::new(0.0, 0.0, 0.0),
            width,
            height,
            fov,
        }
    }

    pub fn ray_for_pixel(&self, x: i32, y: i32) -> Ray {
        let mut sx = (2.0 * (x as f32 + 0.5) / self.width as f32) - 1.0;
        let mut sy = 1.0 - (2.0 * (y as f32 + 0.5) / self.height as f32);
        sx *= (self.width as f32 / self.height as f32) * (self.fov / 2.0).tan();
        sy *= (self.fov / 2.0).tan();
        let direction = Vector3::new(sx, sy, -1.0).normalized();
        Ray {
            origin: self.origin,
            direction,
        }
    }
}

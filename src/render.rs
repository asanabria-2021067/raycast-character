use raylib::prelude::Color;

use crate::camera::Camera;
use crate::framebuffer::Framebuffer;
use crate::sphere::Sphere;

pub fn render(fb: &mut Framebuffer, camera: &Camera, scene: &[Sphere], background: Color) {
    for y in 0..fb.height {
        for x in 0..fb.width {
            let ray = camera.ray_for_pixel(x, y);

            let mut closest_t = f32::INFINITY;
            let mut hit_color = background;
            for sphere in scene {
                if let Some(t) = sphere.ray_intersect(&ray) {
                    if t < closest_t {
                        closest_t = t;
                        hit_color = sphere.color;
                    }
                }
            }

            fb.set_pixel(x, y, hit_color);
        }
    }
}

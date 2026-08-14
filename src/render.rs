use raylib::prelude::Color;

use crate::camera::Camera;
use crate::framebuffer::Framebuffer;

pub fn render_directions(fb: &mut Framebuffer, camera: &Camera) {
    for y in 0..fb.height {
        for x in 0..fb.width {
            let ray = camera.ray_for_pixel(x, y);
            let r = ((ray.direction.x + 1.0) * 0.5 * 255.0) as u8;
            let g = ((ray.direction.y + 1.0) * 0.5 * 255.0) as u8;
            let b = ((ray.direction.z + 1.0) * 0.5 * 255.0) as u8;
            fb.set_pixel(x, y, Color::new(r, g, b, 255));
        }
    }
}

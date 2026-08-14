mod camera;
mod framebuffer;
mod ray;
mod render;
mod sphere;

use std::f32::consts::PI;

use camera::Camera;
use framebuffer::Framebuffer;
use raylib::prelude::*;
use sphere::Sphere;

const WIDTH: i32 = 800;
const HEIGHT: i32 = 600;
const BACKGROUND: Color = Color::new(10, 10, 40, 255);

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIDTH, HEIGHT)
        .title("Raycast Character")
        .build();

    let mut fb = Framebuffer::new(WIDTH, HEIGHT);
    let camera = Camera::new(WIDTH, HEIGHT, PI / 3.0);
    let scene = vec![Sphere {
        center: Vector3::new(0.0, 0.0, -5.0),
        radius: 1.0,
        color: Color::RED,
    }];
    render::render(&mut fb, &camera, &scene, BACKGROUND);

    let image = Image::gen_image_color(WIDTH, HEIGHT, Color::BLACK);
    let mut texture = rl
        .load_texture_from_image(&thread, &image)
        .expect("no se pudo crear la textura");
    texture
        .update_texture(fb.as_bytes())
        .expect("no se pudo actualizar la textura");

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.draw_texture(&texture, 0, 0, Color::WHITE);
    }
}

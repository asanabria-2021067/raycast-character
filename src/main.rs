mod camera;
mod framebuffer;
mod ray;
mod render;

use std::f32::consts::PI;

use camera::Camera;
use framebuffer::Framebuffer;
use raylib::prelude::*;

const WIDTH: i32 = 800;
const HEIGHT: i32 = 600;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIDTH, HEIGHT)
        .title("Raycast Character")
        .build();

    let mut fb = Framebuffer::new(WIDTH, HEIGHT);
    let camera = Camera::new(WIDTH, HEIGHT, PI / 3.0);
    render::render_directions(&mut fb, &camera);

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

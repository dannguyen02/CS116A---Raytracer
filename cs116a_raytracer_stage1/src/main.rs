
mod camera;
mod film;
mod render; 
mod sphere;

use camera::Camera;
use film::Film;
use glam::Vec3;
use render::{render, Scene};
use sphere::Sphere;

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;

fn main() {
    //Three spheres roughly in a row along the x axis so that looking down that row, each one hides part of the one behind it.
    let scene = Scene {
        spheres: vec![
            Sphere::new(Vec3::new(-2.0, 0.0, 0.0), 1.2, Vec3::new(0.90, 0.25, 0.25)), // red
            Sphere::new(Vec3::new(0.0, 0.3, -0.6), 1.0, Vec3::new(0.25, 0.80, 0.35)), // green
            Sphere::new(Vec3::new(2.2, 0.0, 0.4), 1.4, Vec3::new(0.25, 0.45, 0.95)),  // blue
        ],
        background: Vec3::new(0.12, 0.13, 0.16),
    };

    let target = Vec3::new(0.0, 0.0, 0.0);
    let views = [
        // (file name, eye position)
        ("front.png", Vec3::new(-4.0, 1.5, 9.0)), // red overlaps green, green overlaps blue
        ("left.png", Vec3::new(-9.0, 1.0, 3.0)), // red in front of green and blue
        ("right.png", Vec3::new(9.0, 2.0, 2.5)), // blue in front of green and red
    ];

    let mut film = Film::new(WIDTH, HEIGHT);
    for (name, eye) in views {
        let cam = Camera::new(eye, target, Vec3::Y, 45.0, film.aspect());
        render(&scene, &cam, &mut film);
        film.save_png(name).expect("failed to save png");
        println!("wrote {name}  (eye = {eye})");
    }
}

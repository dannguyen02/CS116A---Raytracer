// CS116A Ray Tracer, Stage 4: Basic texture mapping (Option 1: Earth map)

mod camera;
mod film;
mod light;
mod material;
#[allow(dead_code)]
mod mesh;
#[allow(dead_code)]
mod obj;
#[allow(dead_code)]
mod plane;
mod render;
mod scene;
mod shape;
mod sphere;
mod texture;
mod transform;

use camera::Camera;
use film::Film;
use glam::{Quat, Vec3};
use light::PointLight;
use material::Material;
use render::render;
use scene::Scene;
use sphere::Sphere;
use std::time::Instant;
use texture::Texture;
use transform::Transform;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 960;
const SAMPLES: u32 = 2; // 2 x 2 = 4 rays per pixel

const EARTH_PATH: &str = "textures/earth-map.jpg"; // provided with the assignment
const GRID_PATH: &str = "textures/uv_test_grid.png";

fn save(scene: &Scene, eye: Vec3, target: Vec3, fov: f32, name: &str) {
    let start = Instant::now();
    let mut film = Film::new(WIDTH, HEIGHT);
    let cam = Camera::new(eye, target, Vec3::Y, fov, film.aspect());
    render(scene, &cam, &mut film, SAMPLES);
    film.save_png(name).expect("failed to save png");
    println!("wrote {name} in {:.1}s", start.elapsed().as_secs_f32());
}

/// A sphere whose texture is turned `spin_deg` around its own axis, then tilted.
fn textured_sphere(center: Vec3, radius: f32, spin_deg: f32, tilt_deg: f32, material: Material) -> Sphere {
    // Spin about the local y axis first, then tilt about z (rightmost acts first).
    let r = Quat::from_rotation_z(tilt_deg.to_radians()) * Quat::from_rotation_y(spin_deg.to_radians());
    Sphere::with_transform(Transform::new(center, r, Vec3::splat(radius)), material)
}

/// Test 1: the numbered grid on three spheres turned -90, 0 and +90 degrees.
/// Letters must read normally (not mirrored), row 1 and the white band at the top (north).
fn grid_test() {
    let tex = match Texture::load(GRID_PATH) {
        Ok(t) => t,
        Err(e) => return println!("skipping grid test: {e}"),
    };
    let mut s = Scene::new();
    s.sky_top = Vec3::splat(0.08);
    s.sky_horizon = Vec3::splat(0.12);
    s.ambient = Vec3::splat(0.25);
    let id = s.add_texture(tex);
    let m = Material::blinn_phong(Vec3::ONE, Vec3::splat(0.2), 48.0).with_texture(id);
    for (i, spin) in [-90.0, 0.0, 90.0].into_iter().enumerate() {
        s.add(textured_sphere(Vec3::new(-2.3 + 2.3 * i as f32, 0.0, 0.0), 1.0, spin, 0.0, m));
    }
    s.add_light(PointLight::new(Vec3::new(0.0, 4.0, 10.0), Vec3::ONE, 0.9));
    save(&s, Vec3::new(0.0, 0.0, 8.0), Vec3::ZERO, 40.0, "test_grid.png");
}

/// Tiny deterministic random numbers (so the starfield is the same every run).
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
}

/// Part 2: a few hundred small glowing spheres far behind the Earth, on a black sky.
fn add_starfield(s: &mut Scene, count: usize) {
    let mut rng = Lcg(116);
    let tints = [Vec3::ONE, Vec3::new(0.75, 0.85, 1.0), Vec3::new(1.0, 0.9, 0.7)];
    for _ in 0..count {
        let x = (rng.next() * 2.0 - 1.0) * 34.0;
        let y = (rng.next() * 2.0 - 1.0) * 25.0;
        let z = -50.0 - rng.next() * 15.0;
        let r = 0.04 + 0.10 * rng.next().powi(3); // mostly small, a few big ones
        let brightness = 0.6 + 1.4 * rng.next().powi(2);
        let tint = tints[(rng.next() * 3.0) as usize % 3];
        s.add(Sphere::new(Vec3::new(x, y, z), r, Material::emissive(tint * brightness)));
    }
}

/// Option 1: the Earth map on a sphere, lit by the sun, against a starfield.
fn earth() {
    let tex = match Texture::load(EARTH_PATH) {
        Ok(t) => t,
        Err(e) => {
            return println!("skipping Earth: {e}\n  put the assignment's earth-map.jpg in the textures folder");
        }
    };
    let mut s = Scene::new();
    s.sky_top = Vec3::ZERO; // black space
    s.sky_horizon = Vec3::ZERO;
    s.ambient = Vec3::splat(0.03); // night side stays nearly dark
    let id = s.add_texture(tex);

    // White diffuse so the map's colors show as they are; a soft highlight for the oceans.
    let earth = Material::blinn_phong(Vec3::ONE, Vec3::splat(0.12), 90.0).with_texture(id);
    // Spin turns the planet to show the Atlantic; tilt is Earth's 23.4 degree axis.
    s.add(textured_sphere(Vec3::ZERO, 2.0, 20.0, -23.4, earth));

    // The sun: one strong light from the upper left, slightly in front.
    s.add_light(PointLight::new(Vec3::new(-30.0, 10.0, 18.0), Vec3::new(1.0, 0.97, 0.92), 1.45));
    add_starfield(&mut s, 450);

    save(&s, Vec3::new(0.0, 0.6, 7.6), Vec3::new(0.25, 0.0, 0.0), 40.0, "earth.png");
}

fn main() {
    // cargo run --release           renders both
    // cargo run --release -- grid   only the test grid
    // cargo run --release -- earth  only the Earth
    let only = std::env::args().nth(1);
    let want = |name: &str| only.as_deref().map_or(true, |o| o == name);
    if want("grid") {
        grid_test();
    }
    if want("earth") {
        earth();
    }
}

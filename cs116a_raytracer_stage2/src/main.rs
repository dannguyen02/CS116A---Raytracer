mod camera;
mod film;
mod light;
mod material;
mod plane;
mod render;
mod scene;
mod shape;
mod sphere;
mod transform;

use camera::Camera;
use film::Film;
use glam::Vec3;
use light::PointLight;
use material::Material;
use plane::Plane;
use render::render;
use scene::Scene;
use sphere::Sphere;

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;
const SAMPLES: u32 = 3; // 3 x 3 = 9 rays per pixel for smooth edges

const RED: Vec3 = Vec3::new(0.75, 0.08, 0.06);
const GREEN: Vec3 = Vec3::new(0.10, 0.50, 0.12);
const BLUE: Vec3 = Vec3::new(0.06, 0.16, 0.70);
const GOLD: Vec3 = Vec3::new(0.80, 0.55, 0.10);

const LAYOUT: [(Vec3, f32); 4] = [
    (Vec3::new(-2.3, 1.0, 0.2), 1.0),
    (Vec3::new(0.1, 1.35, -1.3), 1.35),
    (Vec3::new(2.4, 0.9, 0.0), 0.9),
    (Vec3::new(0.3, 0.6, 1.7), 0.6),
];

fn floor() -> Plane {
    Plane::new(Vec3::ZERO, Vec3::Y, Material::lambert(Vec3::splat(0.55)))
}

fn four_spheres(materials: [Material; 4]) -> Scene {
    let mut scene = Scene::new();
    scene.add(floor());
    for ((center, radius), m) in LAYOUT.iter().zip(materials) {
        scene.add(Sphere::new(*center, *radius, m));
    }
    scene
}

fn white_lights(scene: &mut Scene) {
    scene.add_light(PointLight::new(Vec3::new(-6.0, 9.0, 7.0), Vec3::ONE, 0.85));
    scene.add_light(PointLight::new(Vec3::new(7.0, 6.0, 4.0), Vec3::new(0.9, 0.95, 1.0), 0.40));
}

fn save(scene: &Scene, eye: Vec3, target: Vec3, fov: f32, name: &str) {
    let mut film = Film::new(WIDTH, HEIGHT);
    let cam = Camera::new(eye, target, Vec3::Y, fov, film.aspect());
    render(scene, &cam, &mut film, SAMPLES);
    film.save_png(name).expect("failed to save png");
    println!("wrote {name}");
}

fn main() {
    let eye = Vec3::new(0.0, 3.2, 10.0);
    let target = Vec3::new(0.0, 0.9, 0.0);
    let spec = Vec3::splat(0.6);

    //Blinn-Phong: every sphere glossy, two white lights.
    let mut s1 = four_spheres([
        Material::blinn_phong(RED, spec, 64.0),
        Material::blinn_phong(GREEN, spec, 64.0),
        Material::blinn_phong(BLUE, spec, 64.0),
        Material::blinn_phong(GOLD, spec, 64.0),
    ]);
    white_lights(&mut s1);
    save(&s1, eye, target, 42.0, "blinn_phong.png");

    //Lambert: same scene and lights, specular turned off.
    let mut s2 = four_spheres([
        Material::lambert(RED),
        Material::lambert(GREEN),
        Material::lambert(BLUE),
        Material::lambert(GOLD),
    ]);
    white_lights(&mut s2);
    save(&s2, eye, target, 42.0, "lambert.png");

    //Colored lights: warm from the left, cool from the right, low and dramatic.
    let mut s3 = four_spheres([Material::blinn_phong(Vec3::splat(0.8), spec, 48.0); 4]);
    s3.ambient = Vec3::splat(0.03);
    s3.sky_top = Vec3::new(0.02, 0.05, 0.20);
    s3.sky_horizon = Vec3::new(0.20, 0.30, 0.60);
    s3.add_light(PointLight::new(Vec3::new(-9.0, 6.0, 3.0), Vec3::new(1.0, 0.55, 0.25), 1.0));
    s3.add_light(PointLight::new(Vec3::new(8.0, 8.0, -3.0), Vec3::new(0.30, 0.55, 1.0), 0.9));
    save(&s3, Vec3::new(-3.0, 2.6, 9.5), target, 42.0, "colored_lights.png");

    //Shininess: four identical blue spheres, only the Phong power changes.
    let mut s4 = Scene::new();
    s4.add(floor());
    for (i, p) in [8.0, 32.0, 128.0, 512.0].into_iter().enumerate() {
        let x = -3.3 + 2.2 * i as f32;
        s4.add(Sphere::new(
            Vec3::new(x, 0.9, 0.0),
            0.9,
            Material::blinn_phong(BLUE, Vec3::splat(0.8), p),
        ));
    }
    s4.add_light(PointLight::new(Vec3::new(-3.0, 8.0, 8.0), Vec3::ONE, 0.85));
    s4.add_light(PointLight::new(Vec3::new(6.0, 5.0, 5.0), Vec3::ONE, 0.30));
    save(&s4, Vec3::new(0.0, 2.6, 9.0), Vec3::new(0.0, 0.8, 0.0), 42.0, "shininess.png");

    //Mixed: left two Lambert, right two Blinn-Phong, seen from higher up.
    let mut s5 = four_spheres([
        Material::lambert(RED),
        Material::lambert(GREEN),
        Material::blinn_phong(BLUE, Vec3::splat(0.7), 96.0),
        Material::blinn_phong(GOLD, Vec3::splat(0.7), 96.0),
    ]);
    white_lights(&mut s5);
    save(&s5, Vec3::new(5.5, 7.0, 8.0), Vec3::new(0.0, 0.6, 0.0), 42.0, "mixed_shaders.png");
}

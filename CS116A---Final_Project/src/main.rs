// CS116A Final Project: Gemstones
// Modeling and rendering cut stones with refraction, Fresnel, total internal reflection
// and Beer-Lambert absorption, on top of the course ray tracer.

mod camera;
mod film;
mod gem;
mod light;
#[allow(dead_code)]
mod material;
#[allow(dead_code)]
mod mesh;
#[allow(dead_code)]
mod obj;
mod optics;
mod plane;
mod render;
#[allow(dead_code)]
mod scene;
mod shape;
mod sphere;
#[allow(dead_code)]
mod texture;
mod transform;

use camera::Camera;
use film::Film;
use gem::{round_brilliant, CutParams};
use glam::{Quat, Vec3};
use light::PointLight;
use material::Material;
use mesh::PolyMesh;
use plane::Plane;
use render::{render, reset_counters, Settings};
use scene::Scene;
use std::sync::atomic::Ordering;
use std::time::Instant;
use transform::Transform;

const HERO_W: u32 = 1920;
const HERO_H: u32 = 1080;

/// One stone in the scene: what it is made of and where it sits.
#[allow(dead_code)]
struct Stone {
    name: &'static str,
    ior: f32,
    absorption: Vec3, // Beer-Lambert sigma (RGB): high red + green absorption = blue stone
    dispersion: f32,
    opaque_color: Vec3, // for the "before" image
    position: Vec3,
    size: f32,
    spin: f32,
}

fn stones() -> [Stone; 3] {
    [
        Stone { name: "sapphire", ior: 1.77, absorption: Vec3::new(2.6, 1.5, 0.12), dispersion: 0.006,
                opaque_color: Vec3::new(0.1, 0.2, 0.7), position: Vec3::new(-2.35, 0.0, 0.2), size: 0.95, spin: 8.0 },
        Stone { name: "diamond", ior: 2.42, absorption: Vec3::new(0.01, 0.01, 0.02), dispersion: 0.022,
                opaque_color: Vec3::splat(0.85), position: Vec3::new(0.0, 0.0, -0.3), size: 1.1, spin: 0.0 },
        Stone { name: "emerald", ior: 1.57, absorption: Vec3::new(1.9, 0.15, 1.2), dispersion: 0.005,
                opaque_color: Vec3::new(0.1, 0.55, 0.25), position: Vec3::new(2.35, 0.0, 0.2), size: 0.95, spin: 15.0 },
    ]
}

/// A one-sided glowing rectangle (a photo studio softbox). Gems reflect these,
/// which is where most of their sparkle comes from.
fn softbox(center: Vec3, half_u: Vec3, half_v: Vec3, brightness: f32) -> PolyMesh {
    let mut m = PolyMesh::new(Material::emissive(Vec3::splat(brightness)));
    let a = m.add_vertex(center - half_u - half_v);
    let b = m.add_vertex(center + half_u - half_v);
    let c = m.add_vertex(center + half_u + half_v);
    let d = m.add_vertex(center - half_u + half_v);
    m.add_triangle([a, b, c], [0, 0, 0]);
    m.add_triangle([a, c, d], [0, 0, 0]);
    m.set_flat_normals();
    m.update_bounds();
    m
}

/// The studio: a soft gray floor, a dark backdrop, three point lights and two softboxes.
/// `as_gems = false` swaps every stone for an opaque Blinn Phong copy (the "before" image).
fn studio(as_gems: bool) -> Scene {
    let mut s = Scene::new();
    s.sky_top = Vec3::splat(0.01);
    s.sky_horizon = Vec3::new(0.10, 0.10, 0.12);
    s.ambient = Vec3::splat(0.04);
    s.add(Plane::new(Vec3::ZERO, Vec3::Y, Material::blinn_phong(Vec3::splat(0.36), Vec3::splat(0.08), 30.0)));

    s.add_light(PointLight::new(Vec3::new(-5.0, 8.0, 6.0), Vec3::new(1.0, 0.97, 0.92), 0.9)); // key
    s.add_light(PointLight::new(Vec3::new(6.0, 5.0, 4.0), Vec3::new(0.85, 0.9, 1.0), 0.35)); // fill
    s.add_light(PointLight::new(Vec3::new(0.0, 9.0, -5.0), Vec3::ONE, 0.45)); // top back
    s.add(softbox(Vec3::new(0.0, 7.0, 2.5), Vec3::new(4.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.5), 2.2));
    s.add(softbox(Vec3::new(-8.0, 3.5, 1.0), Vec3::new(0.0, 0.0, 2.0), Vec3::new(0.0, 2.0, 0.0), 1.2));

    let p = CutParams::default();
    for st in stones() {
        let mat = if as_gems {
            Material::gem(st.ior, st.absorption, st.dispersion)
        } else {
            Material::blinn_phong(st.opaque_color, Vec3::splat(0.6), 80.0)
        };
        // Tilt each stone 28 degrees toward the camera so both the table and the crown show,
        // then lift it so the lowest point just touches the floor.
        let r = Quat::from_rotation_x(28f32.to_radians()) * Quat::from_rotation_y(st.spin.to_radians());
        let mut g = round_brilliant(p, mat);
        let lowest = g.vertices.iter().map(|&v| (r * v).y).fold(f32::INFINITY, f32::min);
        let pos = st.position + Vec3::Y * (-lowest * st.size + 0.002);
        g.transform = Transform::new(pos, r, Vec3::splat(st.size));
        s.add(g);
    }
    s
}

fn save(scene: &Scene, w: u32, h: u32, eye: Vec3, target: Vec3, fov: f32, cfg: &Settings, name: &str) -> f32 {
    let start = Instant::now();
    let mut film = Film::new(w, h);
    let cam = Camera::new(eye, target, Vec3::Y, fov, film.aspect());
    render(scene, &cam, &mut film, cfg);
    film.save_png(name).expect("failed to save png");
    let secs = start.elapsed().as_secs_f32();
    println!("wrote {name} ({w}x{h}, {} spp, depth {}) in {secs:.1}s", cfg.samples * cfg.samples, cfg.max_depth);
    secs
}

const EYE: Vec3 = Vec3::new(0.0, 3.1, 7.6);
const TARGET: Vec3 = Vec3::new(0.0, 0.45, 0.0);

/// Hero image: three stones that read as different materials.
fn hero() {
    save(&studio(true), HERO_W, HERO_H, EYE, TARGET, 33.0, &Settings::default(), "images/hero.png");
}

/// Before and after, same camera: the base renderer (opaque Blinn Phong) vs. the gem material.
fn before_after() {
    let cfg = Settings::default();
    save(&studio(false), HERO_W / 2, HERO_H / 2, EYE, TARGET, 33.0, &cfg, "images/before_opaque.png");
    save(&studio(true), HERO_W / 2, HERO_H / 2, EYE, TARGET, 33.0, &cfg, "images/after_gems.png");
}

/// Known bug and its fix: new rays started exactly ON the surface (epsilon = 0) hit the
/// facet they leave, so random pixels get the wrong color (speckles and dark blotches).
fn bug_and_fix() {
    let s = studio(true);
    let (eye, target) = (Vec3::new(0.0, 2.6, 3.9), Vec3::new(0.0, 0.45, -0.3)); // close on the diamond
    let bug = Settings { epsilon: 0.0, ..Settings::default() };
    save(&s, 800, 600, eye, target, 30.0, &bug, "images/bug_no_epsilon.png");
    save(&s, 800, 600, eye, target, 30.0, &Settings::default(), "images/bug_fixed_epsilon.png");
}

/// Dispersion off and on, close on the diamond: the colored "fire" comes from blue bending more than red.
fn fire() {
    let s = studio(true);
    let (eye, target) = (Vec3::new(0.0, 2.6, 3.9), Vec3::new(0.0, 0.45, -0.3));
    let off = Settings { dispersion: false, ..Settings::default() };
    save(&s, 800, 600, eye, target, 30.0, &off, "images/fire_off.png");
    save(&s, 800, 600, eye, target, 30.0, &Settings::default(), "images/fire_on.png");
}

/// The measurement: render time and how often light is trapped by total internal reflection,
/// for different recursion depth limits. Writes images/depth_measurement.csv.
fn measure() {
    let s = studio(true);
    let (w, h) = (640, 360);
    let threads = std::thread::available_parallelism().map_or(1, |c| c.get());
    let mut csv = String::from("max_depth,seconds,tir_percent,depth_limit_hits\n");
    println!("\n{w}x{h}, 4 spp jittered, {} stones x 112 triangles, {threads} threads", stones().len());
    println!("| max depth | time (s) | % of inside hits that are TIR | rays cut by depth limit |");
    println!("|---|---|---|---|");
    for depth in [2, 4, 8, 16] {
        reset_counters();
        let cfg = Settings { samples: 2, max_depth: depth, ..Settings::default() };
        let secs = save(&s, w, h, EYE, TARGET, 33.0, &cfg, &format!("images/depth_{depth:02}.png"));
        let inside = render::GEM_HITS_FROM_INSIDE.load(Ordering::Relaxed).max(1) as f64;
        let tir = render::TIR_EVENTS.load(Ordering::Relaxed) as f64 / inside * 100.0;
        let cut = render::DEPTH_LIMIT_HITS.load(Ordering::Relaxed);
        println!("| {depth} | {secs:.1} | {tir:.1} % | {cut} |");
        csv += &format!("{depth},{secs:.2},{tir:.2},{cut}\n");
    }
    std::fs::write("images/depth_measurement.csv", csv).expect("write csv");
}

fn main() {
    // cargo run --release                 renders everything
    // cargo run --release -- hero         only the hero image
    // (also: pair, bug, fire, measure)
    std::fs::create_dir_all("images").expect("create images folder");
    let only = std::env::args().nth(1);
    let want = |name: &str| only.as_deref().map_or(true, |o| o == name);
    if want("hero") {
        hero();
    }
    if want("pair") {
        before_after();
    }
    if want("bug") {
        bug_and_fix();
    }
    if want("fire") {
        fire();
    }
    if want("measure") {
        measure();
    }
}

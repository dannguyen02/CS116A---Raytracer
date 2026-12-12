mod camera;
mod film;
mod light;
mod material;
mod mesh;
mod obj;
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
use mesh::{low_poly_sphere, pyramid, PolyMesh};
use plane::Plane;
use render::render;
use scene::Scene;
use std::time::Instant;
use transform::Transform;

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;
const SAMPLES: u32 = 2; // 2 x 2 = 4 rays per pixel

const TEAPOT_PATH: &str = "models/teapot.obj";
const SCENE_PATH: &str = "models/scene.obj"; // your Blender export goes here

const RED: Vec3 = Vec3::new(0.75, 0.08, 0.06);
const BLUE: Vec3 = Vec3::new(0.06, 0.16, 0.70);
const GOLD: Vec3 = Vec3::new(0.80, 0.55, 0.10);
const TEAL: Vec3 = Vec3::new(0.05, 0.45, 0.45);

fn floor() -> Plane {
    Plane::new(Vec3::ZERO, Vec3::Y, Material::lambert(Vec3::splat(0.55)))
}

fn white_lights(scene: &mut Scene) {
    scene.add_light(PointLight::new(Vec3::new(-6.0, 9.0, 7.0), Vec3::ONE, 0.85));
    scene.add_light(PointLight::new(Vec3::new(7.0, 6.0, 4.0), Vec3::new(0.9, 0.95, 1.0), 0.40));
}

fn save(scene: &Scene, eye: Vec3, target: Vec3, fov: f32, name: &str) {
    let start = Instant::now();
    let mut film = Film::new(WIDTH, HEIGHT);
    let cam = Camera::new(eye, target, Vec3::Y, fov, film.aspect());
    render(scene, &cam, &mut film, SAMPLES);
    film.save_png(name).expect("failed to save png");
    println!("wrote {name} in {:.1}s", start.elapsed().as_secs_f32());
}

/// Scale a mesh to the given height and stand it on the floor at `position`.
fn place_on_floor(mesh: &PolyMesh, position: Vec3, height: f32, turn_deg: f32) -> Transform {
    let (lo, hi) = mesh.bounds();
    let s = height / (hi.y - lo.y);
    let base_center = Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
    let r = glam::Quat::from_rotation_y(turn_deg.to_radians());
    Transform::new(position - r * (base_center * s), r, Vec3::splat(s))
}

/// Test 1: hardcoded meshes. Pyramid = hard edges, spheres = flat vs smooth normals.
fn hardcoded_meshes() {
    let spec = Vec3::splat(0.6);
    let mut s = Scene::new();
    s.add(floor());
    let t = Transform::from_euler_degrees(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(0.0, 25.0, 0.0), Vec3::new(1.2, 1.8, 1.2));
    s.add(pyramid(Material::blinn_phong(GOLD, spec, 64.0)).with_transform(t));

    let flat = Transform::from_euler_degrees(Vec3::new(0.0, 1.0, 0.0), Vec3::ZERO, Vec3::ONE);
    s.add(low_poly_sphere(14, 22, false, Material::blinn_phong(RED, spec, 64.0)).with_transform(flat));
    let smooth = Transform::from_euler_degrees(Vec3::new(2.8, 1.0, 0.0), Vec3::ZERO, Vec3::ONE);
    s.add(low_poly_sphere(14, 22, true, Material::blinn_phong(BLUE, spec, 64.0)).with_transform(smooth));
    white_lights(&mut s);
    save(&s, Vec3::new(0.0, 3.0, 9.0), Vec3::new(0.0, 0.9, 0.0), 42.0, "mesh_hardcoded.png");
}

/// Test 2: a public domain model read from an .obj file (Utah teapot, 6,320 triangles).
fn teapot() {
    let mesh = match obj::load_obj(TEAPOT_PATH, Material::blinn_phong(TEAL, Vec3::splat(0.7), 96.0)) {
        Ok(m) => m,
        Err(e) => {
            println!("skipping teapot: {e}");
            return;
        }
    };
    println!("teapot: {} vertices, {} normals, {} triangles", mesh.vertices.len(), mesh.normals.len(), mesh.triangles.len());
    let t = place_on_floor(&mesh, Vec3::ZERO, 1.6, -30.0);
    let mut s = Scene::new();
    s.add(floor());
    s.add(mesh.with_transform(t));
    white_lights(&mut s);
    save(&s, Vec3::new(0.0, 2.6, 6.5), Vec3::new(0.0, 0.8, 0.0), 40.0, "mesh_teapot.png");
}

/// Material for each object in the Blender scene, chosen by the object's name.
fn material_for(name: &str) -> Material {
    let n = name.to_lowercase();
    if n.contains("vase") {
        Material::blinn_phong(Vec3::new(0.10, 0.25, 0.60), Vec3::splat(0.8), 128.0)
    } else if n.contains("table") {
        Material::blinn_phong(Vec3::new(0.40, 0.22, 0.10), Vec3::splat(0.2), 24.0)
    } else if n.contains("backdrop") || n.contains("plane") || n.contains("wall") {
        Material::lambert(Vec3::splat(0.75))
    } else {
        Material::blinn_phong(Vec3::splat(0.6), Vec3::splat(0.3), 32.0)
    }
}

/// Test 3: the Blender scene (vase, table, backdrop) from three camera angles.
fn blender_scene() {
    let objects = match obj::load_obj_objects(SCENE_PATH, Material::lambert(Vec3::ONE)) {
        Ok(o) => o,
        Err(e) => {
            println!("skipping Blender scene: {e}");
            return;
        }
    };
    let mut s = Scene::new();
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    // "Subject" = everything except the backdrop: the cameras aim at this.
    let mut sub_lo = Vec3::splat(f32::INFINITY);
    let mut sub_hi = Vec3::splat(f32::NEG_INFINITY);
    for mut o in objects {
        println!("  {}: {} triangles", o.name, o.mesh.triangles.len());
        o.mesh.material = material_for(&o.name);
        let (a, b) = o.mesh.bounds();
        lo = lo.min(a);
        hi = hi.max(b);
        let n = o.name.to_lowercase();
        if !(n.contains("backdrop") || n.contains("plane") || n.contains("wall")) {
            sub_lo = sub_lo.min(a);
            sub_hi = sub_hi.max(b);
        }
        s.add(o.mesh);
    }
    if sub_lo.x > sub_hi.x {
        (sub_lo, sub_hi) = (lo, hi); // only a backdrop: frame the whole scene
    }

    // Lights and cameras are placed relative to the model's size, so any scale works.
    let size = (hi - lo).length();
    let center = (lo + hi) * 0.5;
    s.ambient = Vec3::splat(0.06);
    s.add_light(PointLight::new(center + Vec3::new(-0.6, 0.8, 0.9) * size, Vec3::new(1.0, 0.95, 0.85), 0.80)); // key
    s.add_light(PointLight::new(center + Vec3::new(0.8, 0.5, 0.6) * size, Vec3::new(0.80, 0.85, 1.0), 0.35)); // fill
    s.add_light(PointLight::new(center + Vec3::new(0.0, 1.0, -0.2) * size, Vec3::ONE, 0.25)); // top

    let target = (sub_lo + sub_hi) * 0.5;
    let dist = (sub_hi - sub_lo).length() * 1.3;
    let cams = [
        ("scene_front.png", Vec3::new(0.0, 0.30, 1.0)),
        ("scene_left.png", Vec3::new(-0.80, 0.35, 0.70)),
        ("scene_high.png", Vec3::new(0.50, 0.90, 0.70)),
    ];
    for (name, dir) in cams {
        save(&s, target + dir.normalize() * dist, target, 45.0, name);
    }
}

fn main() {
    // cargo run --release            renders everything
    // cargo run --release -- scene   renders only the Blender scene (also: hardcoded, teapot)
    let only = std::env::args().nth(1);
    let want = |name: &str| only.as_deref().map_or(true, |o| o == name);
    if want("hardcoded") {
        hardcoded_meshes();
    }
    if want("teapot") {
        teapot();
    }
    if want("scene") {
        blender_scene();
    }
}

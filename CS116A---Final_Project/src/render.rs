use crate::camera::{Camera, Ray};
use crate::film::Film;
use crate::material::{shade_pixel, Dielectric};
use crate::optics::{beer_lambert, reflect, refract, schlick};
use crate::scene::Scene;
use crate::shape::HitRecord;
use glam::Vec3;
use std::sync::atomic::{AtomicU64, Ordering};

pub const GAMMA: f32 = 2.2;

/// Knobs for one render.
#[derive(Debug, Clone, Copy)]
pub struct Settings {
    pub samples: u32,    // n x n rays per pixel
    pub jitter: bool,    // random sample positions inside each pixel (removes aliasing on sparkles)
    pub max_depth: u32,  // how many bounces a ray may take (light can bounce many times inside a stone)
    pub epsilon: f32,    // offset for new rays so they do not hit the surface they start on
    pub dispersion: bool // trace red, green and blue separately in dispersive stones (fire)
}

impl Default for Settings {
    fn default() -> Self {
        Self { samples: 3, jitter: true, max_depth: 12, epsilon: 1e-4, dispersion: true }
    }
}

/// Counters for the measurement: how often light refracts out of a stone vs. is trapped by TIR.
pub static GEM_HITS_FROM_INSIDE: AtomicU64 = AtomicU64::new(0);
pub static TIR_EVENTS: AtomicU64 = AtomicU64::new(0);
pub static DEPTH_LIMIT_HITS: AtomicU64 = AtomicU64::new(0);

pub fn reset_counters() {
    GEM_HITS_FROM_INSIDE.store(0, Ordering::Relaxed);
    TIR_EVENTS.store(0, Ordering::Relaxed);
    DEPTH_LIMIT_HITS.store(0, Ordering::Relaxed);
}

/// The color seen along a ray (Whitted style recursion).
/// `channel` is Some(0, 1 or 2) once the ray has been split into red, green or blue for dispersion.
pub fn trace(scene: &Scene, ray: &Ray, depth: u32, channel: Option<usize>, cfg: &Settings) -> Vec3 {
    if depth > cfg.max_depth {
        DEPTH_LIMIT_HITS.fetch_add(1, Ordering::Relaxed);
        return Vec3::ZERO; // stop: the ray bounced too many times
    }
    let t_min = cfg.epsilon.max(1e-7);
    let Some(hit) = scene.closest_hit(ray, t_min, f32::INFINITY) else {
        return scene.background(ray);
    };
    match hit.material.dielectric {
        Some(gem) => shade_gem(scene, ray, &hit, gem, depth, channel, cfg),
        None => shade_pixel(&hit, ray, scene),
    }
}

/// A ray meets the surface of a stone: split it into a reflected and a refracted ray.
fn shade_gem(scene: &Scene, ray: &Ray, hit: &HitRecord, gem: Dielectric, depth: u32,
             channel: Option<usize>, cfg: &Settings) -> Vec3 {
    // Dispersion: the first time white light meets a dispersive stone, split it into
    // red, green and blue, each traced with its own index of refraction.
    if cfg.dispersion && gem.dispersion > 0.0 && channel.is_none() {
        let mut c = Vec3::ZERO;
        for ch in 0..3 {
            c[ch] = shade_gem(scene, ray, hit, gem, depth, Some(ch), cfg)[ch];
        }
        return c;
    }

    let d = ray.direction;
    let n = hit.normal;              // faces the incoming ray
    let entering = hit.front_face;   // outside -> inside the stone?
    let ior = gem.ior_for_channel(channel);
    let (n1, n2) = if entering { (1.0, ior) } else { (ior, 1.0) };
    let eta = n1 / n2;
    let cos_i = -d.dot(n);

    // New rays start a tiny step off the surface, on the side they travel to (the epsilon fix).
    let reflected_ray = Ray::new(hit.point + n * cfg.epsilon, reflect(d, n));
    if !entering {
        GEM_HITS_FROM_INSIDE.fetch_add(1, Ordering::Relaxed);
    }

    let mut color = match refract(d, n, eta) {
        // Total internal reflection: no light escapes, all of it reflects back inside.
        None => {
            TIR_EVENTS.fetch_add(1, Ordering::Relaxed);
            trace(scene, &reflected_ray, depth + 1, channel, cfg)
        }
        // Fresnel (Schlick): R reflects, 1 - R refracts. Use the angle on the air side.
        Some(t_dir) => {
            let cos_air = if entering { cos_i } else { -t_dir.dot(n) };
            let r = schlick(cos_air, 1.0, ior);
            let refracted_ray = Ray::new(hit.point - n * cfg.epsilon, t_dir);
            r * trace(scene, &reflected_ray, depth + 1, channel, cfg)
                + (1.0 - r) * trace(scene, &refracted_ray, depth + 1, channel, cfg)
        }
    };

    // Glints: the lights' own highlights on the outside of the facets.
    if entering {
        for light in &scene.lights {
            let to_light = light.position - hit.point;
            let l = to_light.normalize();
            let h = (l - d).normalize();
            let spec = n.dot(h).max(0.0).powf(hit.material.shininess);
            if spec > 1e-3 {
                let through = scene.transmittance(hit.point + n * cfg.epsilon, l, to_light.length());
                color += hit.material.specular * light.radiance() * through * spec;
            }
        }
    }

    // Beer-Lambert: a ray that hits the stone from INSIDE has just travelled hit.t through it,
    // so everything it carries back is absorbed by e^(-sigma t).
    if !entering {
        color *= beer_lambert(gem.absorption, hit.t);
    }
    color
}

pub fn to_display(c: Vec3) -> Vec3 {
    c.clamp(Vec3::ZERO, Vec3::ONE).powf(1.0 / GAMMA)
}

/// Small, fast hash so each pixel and sample gets its own repeatable random offset.
fn hash01(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

pub fn render(scene: &Scene, camera: &Camera, film: &mut Film, cfg: &Settings) {
    let (width, height) = (film.width, film.height);
    let (w, h) = (width as f32, height as f32);
    let n = cfg.samples.max(1);
    let inv = 1.0 / (n * n) as f32;

    // One pixel's color: average of n x n rays. With jitter, each ray lands at a random
    // spot inside its own sub-cell of the pixel (stratified sampling).
    let pixel = |x: u32, y: u32| -> Vec3 {
        let mut sum = Vec3::ZERO;
        for sy in 0..n {
            for sx in 0..n {
                let (jx, jy) = if cfg.jitter {
                    let seed = (y * width + x) * 64 + sy * n + sx;
                    (hash01(seed * 2 + 1), hash01(seed * 2 + 2))
                } else {
                    (0.5, 0.5)
                };
                let s = (x as f32 + (sx as f32 + jx) / n as f32) / w;
                let t = 1.0 - (y as f32 + (sy as f32 + jy) / n as f32) / h;
                sum += trace(scene, &camera.get_ray(s, t), 0, None, cfg);
            }
        }
        to_display(sum * inv)
    };

    // Pixels are independent, so split the rows across CPU cores.
    // Thread k renders rows k, k + threads, k + 2 * threads, ...
    let threads = std::thread::available_parallelism().map_or(4, |c| c.get()) as u32;
    let rows: Vec<(u32, Vec<Vec3>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|k| {
                let pixel = &pixel;
                scope.spawn(move || {
                    (k..height)
                        .step_by(threads as usize)
                        .map(|y| (y, (0..width).map(|x| pixel(x, y)).collect()))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles.into_iter().flat_map(|hd| hd.join().unwrap()).collect()
    });
    for (y, row) in rows {
        for (x, c) in row.into_iter().enumerate() {
            film.set_pixel(x as u32, y, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::light::PointLight;
    use crate::material::Material;
    use crate::sphere::Sphere;

    #[test]
    fn center_is_sphere_corner_is_sky() {
        let mut scene = Scene::new();
        scene.add(Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, Material::lambert(Vec3::X)));
        scene.add_light(PointLight::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ONE, 1.0));
        let cam = Camera::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), Vec3::Y, 60.0, 1.0);
        let mut film = Film::new(21, 21);
        render(&scene, &cam, &mut film, &Settings { samples: 1, jitter: false, ..Settings::default() });
        let c = film.get_pixel(10, 10);
        assert!(c.x > 0.9 && c.y < 0.1 && c.z < 0.1, "center should be lit red, got {c}");
        let corner = film.get_pixel(0, 0);
        assert!(corner.z > corner.x, "corner should be blue sky, got {corner}");
    }

    #[test]
    fn gamma_keeps_black_and_white() {
        assert_eq!(to_display(Vec3::ZERO), Vec3::ZERO);
        assert_eq!(to_display(Vec3::ONE), Vec3::ONE);
        assert_eq!(to_display(Vec3::splat(5.0)), Vec3::ONE); // clamped
    }
}

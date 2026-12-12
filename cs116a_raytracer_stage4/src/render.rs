use crate::camera::{Camera, Ray};
use crate::film::Film;
use crate::material::shade_pixel;
use crate::scene::Scene;
use glam::Vec3;

pub const GAMMA: f32 = 2.2;

pub fn trace(scene: &Scene, ray: &Ray) -> Vec3 {
    let bg = scene.background(ray);
    match scene.closest_hit(ray, 1e-4, f32::INFINITY) {
        Some(hit) => {
            let c = shade_pixel(&hit, ray, scene);
            match scene.fog_distance {
                Some(d) => c.lerp(bg, 1.0 - (-(hit.t / d).powi(4)).exp()),
                None => c,
            }
        }
        None => bg,
    }
}

pub fn to_display(c: Vec3) -> Vec3 {
    c.clamp(Vec3::ZERO, Vec3::ONE).powf(1.0 / GAMMA)
}

pub fn render(scene: &Scene, camera: &Camera, film: &mut Film, samples: u32) {
    let (width, height) = (film.width, film.height);
    let (w, h) = (width as f32, height as f32);
    let n = samples.max(1);
    let inv = 1.0 / (n * n) as f32;

    // One pixel's color: average of n x n rays spread evenly over the pixel.
    let pixel = |x: u32, y: u32| -> Vec3 {
        let mut sum = Vec3::ZERO;
        for sy in 0..n {
            for sx in 0..n {
                let ox = (sx as f32 + 0.5) / n as f32;
                let oy = (sy as f32 + 0.5) / n as f32;
                let s = (x as f32 + ox) / w;
                let t = 1.0 - (y as f32 + oy) / h;
                sum += trace(scene, &camera.get_ray(s, t));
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
        render(&scene, &cam, &mut film, 1);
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

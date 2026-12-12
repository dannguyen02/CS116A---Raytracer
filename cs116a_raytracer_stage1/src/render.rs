use crate::camera::{Camera, Ray};
use crate::film::Film;
use crate::sphere::{Hit, Sphere};
use glam::Vec3;

pub struct Scene {
    pub spheres: Vec<Sphere>,
    pub background: Vec3,
}

impl Scene {
    //Closest hit along the ray across all spheres.
    pub fn closest_hit(&self, ray: &Ray) -> Option<Hit> {
        let mut closest: Option<Hit> = None;
        let mut t_max = f32::INFINITY;
        for s in &self.spheres {
            if let Some(h) = s.intersect(ray, 1e-4, t_max) {
                t_max = h.t; // shrink the window so only nearer hits count
                closest = Some(h);
            }
        }
        closest
    }
}

//Render the scene through the camera into the film.
pub fn render(scene: &Scene, camera: &Camera, film: &mut Film) {
    let (w, h) = (film.width, film.height);
    for y in 0..h {
        for x in 0..w {
            let s = (x as f32 + 0.5) / w as f32;
            let t = 1.0 - (y as f32 + 0.5) / h as f32;
            let ray = camera.get_ray(s, t);
            let color = match scene.closest_hit(&ray) {
                Some(hit) => hit.color,
                None => scene.background,
            };
            film.set_pixel(x, y, color);
        }
    }
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;

    const RED: Vec3 = Vec3::new(1.0, 0.0, 0.0);
    const BLUE: Vec3 = Vec3::new(0.0, 0.0, 1.0);
    const BG: Vec3 = Vec3::new(0.1, 0.1, 0.1);

    #[test]
    fn nearest_sphere_wins_in_any_order() {
        let near = Sphere::new(Vec3::new(0.0, 0.0, -3.0), 1.0, RED);
        let far = Sphere::new(Vec3::new(0.0, 0.0, -8.0), 2.0, BLUE);
        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));
        for spheres in [vec![near, far], vec![far, near]] {
            let scene = Scene { spheres, background: BG };
            assert_eq!(scene.closest_hit(&ray).unwrap().color, RED);
        }
    }

    #[test]
    fn center_pixel_hit_corner_pixel_background() {
        let scene = Scene {
            spheres: vec![Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, RED)],
            background: BG,
        };
        let cam = Camera::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), Vec3::Y, 60.0, 1.0);
        let mut film = Film::new(21, 21);
        render(&scene, &cam, &mut film);
        assert_eq!(film.get_pixel(10, 10), RED);
        assert_eq!(film.get_pixel(0, 0), BG);
    }
}

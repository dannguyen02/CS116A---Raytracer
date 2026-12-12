use crate::camera::Ray;
use crate::material::Material;
use crate::shape::Shape;
use crate::transform::Transform;
use glam::{Quat, Vec3};

pub struct Plane {
    pub transform: Transform,
    pub material: Material,
}

impl Plane {
    pub fn new(point: Vec3, normal: Vec3, material: Material) -> Self {
        // Rotation that turns local +Y into the requested normal.
        let rotation = Quat::from_rotation_arc(Vec3::Y, normal.normalize());
        Self {
            transform: Transform::new(point, rotation, Vec3::ONE),
            material,
        }
    }
}

impl Shape for Plane {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn material(&self) -> &Material {
        &self.material
    }

    fn local_intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<(f32, Vec3)> {
        if ray.direction.y.abs() < 1e-8 {
            return None; // parallel
        }
        let t = -ray.origin.y / ray.direction.y;
        if t <= t_min || t >= t_max {
            return None;
        }
        Some((t, Vec3::Y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-4;

    fn ground() -> Plane {
        Plane::new(Vec3::ZERO, Vec3::Y, Material::lambert(Vec3::splat(0.5)))
    }

    #[test]
    fn straight_down_hit() {
        //From (2, 5, -3) straight down: hits (2, 0, -3) at t = 5.
        let r = Ray::new(Vec3::new(2.0, 5.0, -3.0), -Vec3::Y);
        let h = ground().hit(&r, 0.0, f32::INFINITY).expect("hit");
        assert!((h.t - 5.0).abs() < EPS);
        assert!((h.point - Vec3::new(2.0, 0.0, -3.0)).length() < EPS);
        assert!((h.normal - Vec3::Y).length() < EPS);
    }

    #[test]
    fn angled_hit() {
        //From (0, 2, 0) toward (1, -1, -1): t = 2 * sqrt(3), point (2, 0, -2).
        let r = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::new(1.0, -1.0, -1.0));
        let h = ground().hit(&r, 0.0, f32::INFINITY).expect("hit");
        assert!((h.t - 2.0 * 3.0_f32.sqrt()).abs() < EPS);
        assert!((h.point - Vec3::new(2.0, 0.0, -2.0)).length() < EPS);
    }

    #[test]
    fn parallel_ray_misses() {
        let r = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::X);
        assert!(ground().hit(&r, 0.0, f32::INFINITY).is_none());
    }

    #[test]
    fn pointing_away_misses() {
        let r = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
        assert!(ground().hit(&r, 0.0, f32::INFINITY).is_none());
    }

    #[test]
    fn moved_and_rotated_plane() {
        // A wall at z = -4 facing +z. Ray down -z from the origin hits it at t = 4.
        let wall = Plane::new(Vec3::new(0.0, 0.0, -4.0), Vec3::Z, Material::lambert(Vec3::ONE));
        let r = Ray::new(Vec3::ZERO, -Vec3::Z);
        let h = wall.hit(&r, 0.0, f32::INFINITY).expect("hit");
        assert!((h.t - 4.0).abs() < EPS);
        assert!((h.normal - Vec3::Z).length() < EPS);
    }

    #[test]
    fn normal_flips_to_face_ray_from_below() {
        let r = Ray::new(Vec3::new(0.0, -3.0, 0.0), Vec3::Y);
        let h = ground().hit(&r, 0.0, f32::INFINITY).expect("hit");
        assert!((h.normal + Vec3::Y).length() < EPS);
    }
}

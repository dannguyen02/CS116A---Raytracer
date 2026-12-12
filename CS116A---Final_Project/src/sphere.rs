use crate::camera::Ray;
use crate::material::Material;
use crate::shape::Shape;
use crate::transform::Transform;
use crate::texture::sphere_uv;
use glam::{Vec2, Vec3};

pub struct Sphere {
    pub transform: Transform,
    pub material: Material,
}

impl Sphere {
    #[allow(dead_code)]
    pub fn new(center: Vec3, radius: f32, material: Material) -> Self {
        Self {
            transform: Transform::from_euler_degrees(center, Vec3::ZERO, Vec3::splat(radius)),
            material,
        }
    }

    #[allow(dead_code)]
    pub fn with_transform(transform: Transform, material: Material) -> Self {
        Self { transform, material }
    }
}

impl Shape for Sphere {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn material(&self) -> &Material {
        &self.material
    }

    fn local_intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<(f32, Vec3)> {
        let o = ray.origin;
        let d = ray.direction;
        let a = d.dot(d);
        let half_b = d.dot(o);
        let c = o.dot(o) - 1.0;
        let disc = half_b * half_b - a * c;
        if disc < 0.0 {
            return None;
        }
        let sq = disc.sqrt();

        let mut t = (-half_b - sq) / a; // near root first
        if t <= t_min || t >= t_max {
            t = (-half_b + sq) / a; // then far root
            if t <= t_min || t >= t_max {
                return None;
            }
        }
        let local_point = o + t * d;
        Some((t, local_point)) // unit sphere: normal = point
    }

    fn local_uv(&self, local_point: Vec3) -> Vec2 {
        sphere_uv(local_point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-4;

    fn mat() -> Material {
        Material::lambert(Vec3::new(1.0, 0.0, 0.0))
    }

    #[test]
    fn head_on_hit_matches_stage1() {
        // Same numbers as Stage 1: unit sphere at (0,0,-5), hit at t = 4.
        let s = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, mat());
        let r = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));
        let h = s.hit(&r, 0.0, f32::INFINITY).expect("hit");
        assert!((h.t - 4.0).abs() < EPS);
        assert!((h.point - Vec3::new(0.0, 0.0, -4.0)).length() < EPS);
        assert!((h.normal - Vec3::Z).length() < EPS);
    }

    #[test]
    fn scaled_sphere_radius_comes_from_transform() {
        // Radius 2 at (0,0,-10): front surface at z = -8, so t = 8.
        let s = Sphere::new(Vec3::new(0.0, 0.0, -10.0), 2.0, mat());
        let r = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));
        let h = s.hit(&r, 0.0, f32::INFINITY).expect("hit");
        assert!((h.t - 8.0).abs() < EPS);
        assert!(((h.point - Vec3::new(0.0, 0.0, -10.0)).length() - 2.0).abs() < EPS);
    }

    #[test]
    fn miss() {
        let s = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, mat());
        let r = Ray::new(Vec3::new(1.01, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(s.hit(&r, 0.0, f32::INFINITY).is_none());
    }

    #[test]
    fn off_axis_hit_on_surface_with_unit_normal() {
        let s = Sphere::new(Vec3::new(1.0, 2.0, -10.0), 2.0, mat());
        let r = Ray::new(Vec3::ZERO, Vec3::new(1.0, 2.5, -10.0));
        let h = s.hit(&r, 0.0, f32::INFINITY).expect("hit");
        assert!(((h.point - s.transform.translation).length() - 2.0).abs() < EPS);
        assert!((h.normal.length() - 1.0).abs() < EPS);
        let expected_n = (h.point - s.transform.translation).normalize();
        assert!((h.normal - expected_n).length() < EPS);
    }

    #[test]
    fn behind_ray_is_missed() {
        let s = Sphere::new(Vec3::new(0.0, 0.0, 5.0), 1.0, mat());
        let r = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));
        assert!(s.hit(&r, 0.0, f32::INFINITY).is_none());
    }

    #[test]
    fn hit_record_carries_material() {
        let m = Material::blinn_phong(Vec3::new(0.2, 0.3, 0.4), Vec3::ONE, 64.0);
        let s = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, m);
        let r = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));
        let h = s.hit(&r, 0.0, f32::INFINITY).unwrap();
        assert_eq!(h.material.diffuse, m.diffuse);
        assert_eq!(h.material.shininess, 64.0);
    }
}

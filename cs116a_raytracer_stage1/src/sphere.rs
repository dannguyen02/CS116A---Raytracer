use crate::camera::Ray;
use glam::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
    pub color: Vec3,
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct Hit {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub color: Vec3,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f32, color: Vec3) -> Self {
        Self { center, radius, color }
    }

    //Return the nearest hit with t in (t_min, t_max), or None.
    pub fn intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let oc = ray.origin - self.center;
        let a = ray.direction.dot(ray.direction);
        let half_b = ray.direction.dot(oc);
        let cc = oc.dot(oc) - self.radius * self.radius;
        let disc = half_b * half_b - a * cc;
        if disc < 0.0 {
            return None;
        }
        let sq = disc.sqrt();

        // Try the near root first, then the far root.
        let mut t = (-half_b - sq) / a;
        if t <= t_min || t >= t_max {
            t = (-half_b + sq) / a;
            if t <= t_min || t >= t_max {
                return None;
            }
        }

        let point = ray.at(t);
        Some(Hit {
            t,
            point,
            normal: (point - self.center) / self.radius,
            color: self.color,
        })
    }
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-4;
    const RED: Vec3 = Vec3::new(1.0, 0.0, 0.0);

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < EPS
    }

    #[test]
    fn head_on_hit() {
        // Unit sphere at (0,0,-5); ray from origin down -z hits front at z = -4.
        let s = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, RED);
        let r = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));
        let h = s.intersect(&r, 0.0, f32::INFINITY).expect("should hit");
        assert!((h.t - 4.0).abs() < EPS);
        assert!(close(h.point, Vec3::new(0.0, 0.0, -4.0)));
        assert!(close(h.normal, Vec3::new(0.0, 0.0, 1.0)));
        assert_eq!(h.color, RED);
    }

    #[test]
    fn clean_miss() {
        let s = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, RED);
        let r = Ray::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0));
        assert!(s.intersect(&r, 0.0, f32::INFINITY).is_none());
        // just past the edge
        let r2 = Ray::new(Vec3::new(1.01, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(s.intersect(&r2, 0.0, f32::INFINITY).is_none());
    }

    #[test]
    fn off_axis_hit_is_on_surface() {
        // Radius 2 sphere at (1,2,-10), diagonal ray. Point must lie on the sphere AND on the ray.
        let s = Sphere::new(Vec3::new(1.0, 2.0, -10.0), 2.0, RED);
        let r = Ray::new(Vec3::ZERO, Vec3::new(1.0, 2.5, -10.0));
        let h = s.intersect(&r, 0.0, f32::INFINITY).expect("should hit");
        assert!(((h.point - s.center).length() - s.radius).abs() < EPS);
        assert!(close(h.point, r.at(h.t)));
    }

    #[test]
    fn tangent_hit() {
        //Ray grazing the top of a unit sphere at (0,0,-5): hits (0,1,-5).
        let s = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, RED);
        let r = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let h = s.intersect(&r, 0.0, f32::INFINITY).expect("tangent should hit");
        assert!(close(h.point, Vec3::new(0.0, 1.0, -5.0)));
    }

    #[test]
    fn sphere_behind_ray_is_missed() {
        let s = Sphere::new(Vec3::new(0.0, 0.0, 5.0), 1.0, RED);
        let r = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));
        assert!(s.intersect(&r, 0.0, f32::INFINITY).is_none());
    }

    #[test]
    fn origin_inside_returns_far_root() {
        // Ray from the center of a radius 3 sphere exits at t = 3.
        let s = Sphere::new(Vec3::ZERO, 3.0, RED);
        let r = Ray::new(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0));
        let h = s.intersect(&r, 0.0, f32::INFINITY).expect("should hit");
        assert!((h.t - 3.0).abs() < EPS);
        assert!(close(h.point, Vec3::new(3.0, 0.0, 0.0)));
    }

    #[test]
    fn t_max_limits_hit() {
        let s = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, RED);
        let r = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));
        assert!(s.intersect(&r, 0.0, 3.0).is_none());
    }
}

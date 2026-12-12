use glam::Vec3;

//A ray origin + t * direction (direction is kept unit length).
#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self {
            origin,
            direction: direction.normalize(),
        }
    }

    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + t * self.direction
    }
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_deg: f32,
    pub aspect: f32,

    pub u: Vec3,
    pub v: Vec3,
    pub w: Vec3,
    pub half_w: f32,
    pub half_h: f32,
}

impl Camera {
    //Build a camera from the look-at triple, vertical fov (degrees) and aspect ratio (width / height). The basis is computed here once.
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, fov_deg: f32, aspect: f32) -> Self {
        let w = (eye - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        let half_h = (fov_deg.to_radians() / 2.0).tan();
        let half_w = aspect * half_h;

        Self {
            eye,
            target,
            up,
            fov_deg,
            aspect,
            u,
            v,
            w,
            half_w,
            half_h,
        }
    }

    //The point on the view plane for normalized coordinate (s, t).
    pub fn view_plane_point(&self, s: f32, t: f32) -> Vec3 {
        let x = (2.0 * s - 1.0) * self.half_w;
        let y = (2.0 * t - 1.0) * self.half_h;
        self.eye - self.w + x * self.u + y * self.v
    }

    //Camera ray through normalized view plane coordinate (s, t).
    pub fn get_ray(&self, s: f32, t: f32) -> Ray {
        let p = self.view_plane_point(s, t);
        Ray::new(self.eye, p - self.eye)
    }
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-5;

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < EPS
    }

    fn simple_cam() -> Camera {
        Camera::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), Vec3::Y, 90.0, 1.0)
    }

    #[test]
    fn basis_is_orthonormal_and_right_handed() {
        let c = Camera::new(
            Vec3::new(3.0, 4.0, 5.0),
            Vec3::new(-1.0, 0.5, 2.0),
            Vec3::Y,
            60.0,
            4.0 / 3.0,
        );
        assert!((c.u.length() - 1.0).abs() < EPS);
        assert!((c.v.length() - 1.0).abs() < EPS);
        assert!((c.w.length() - 1.0).abs() < EPS);
        assert!(c.u.dot(c.v).abs() < EPS);
        assert!(c.u.dot(c.w).abs() < EPS);
        assert!(c.v.dot(c.w).abs() < EPS);
        // right handed: u x v = w
        assert!(close(c.u.cross(c.v), c.w));
    }

    #[test]
    fn simple_basis_matches_hand_calc() {
        let c = simple_cam();
        assert!(close(c.w, Vec3::Z)); // backward
        assert!(close(c.u, Vec3::X)); // right
        assert!(close(c.v, Vec3::Y)); // up
        assert!((c.half_h - 1.0).abs() < EPS);
        assert!((c.half_w - 1.0).abs() < EPS);
    }

    #[test]
    fn center_ray_points_at_target() {
        let c = Camera::new(
            Vec3::new(2.0, 3.0, 8.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::Y,
            45.0,
            16.0 / 9.0,
        );
        let r = c.get_ray(0.5, 0.5);
        let expected = (c.target - c.eye).normalize();
        assert!(close(r.origin, c.eye));
        assert!(close(r.direction, expected));
    }

    #[test]
    fn corner_rays_simple_camera() {
        let c = simple_cam();
        let cases = [
            ((0.0, 0.0), Vec3::new(-1.0, -1.0, -1.0)), // bottom left
            ((1.0, 0.0), Vec3::new(1.0, -1.0, -1.0)),  // bottom right
            ((0.0, 1.0), Vec3::new(-1.0, 1.0, -1.0)),  // top left
            ((1.0, 1.0), Vec3::new(1.0, 1.0, -1.0)),   // top right
        ];
        for ((s, t), corner) in cases {
            let p = c.view_plane_point(s, t);
            assert!(close(p, corner), "plane point {:?} != {:?}", p, corner);
            let r = c.get_ray(s, t);
            assert!(close(r.direction, corner.normalize()));
        }
    }

    #[test]
    fn corner_rays_with_aspect_and_fov() {
        //60 degree fov, aspect 2: half_h = tan(30) = 0.57735, half_w = 1.1547
        let c = Camera::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), Vec3::Y, 60.0, 2.0);
        let hh = (30.0_f32).to_radians().tan();
        let hw = 2.0 * hh;
        let tr = c.get_ray(1.0, 1.0);
        assert!(close(tr.direction, Vec3::new(hw, hh, -1.0).normalize()));
        let bl = c.get_ray(0.0, 0.0);
        assert!(close(bl.direction, Vec3::new(-hw, -hh, -1.0).normalize()));
    }

    #[test]
    fn corner_rays_rotated_camera() {
        let c = Camera::new(Vec3::new(5.0, 0.0, 0.0), Vec3::ZERO, Vec3::Y, 90.0, 1.0);
        assert!(close(c.w, Vec3::X));
        assert!(close(c.u, -Vec3::Z));
        assert!(close(c.v, Vec3::Y));
        let p = c.view_plane_point(1.0, 1.0);
        assert!(close(p, Vec3::new(4.0, 1.0, -1.0)));
        let r = c.get_ray(1.0, 1.0);
        assert!(close(r.direction, Vec3::new(-1.0, 1.0, -1.0).normalize()));
    }
}

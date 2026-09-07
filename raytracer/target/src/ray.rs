use std::fmt;
use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Vec3 { x, y, z }
    }

    pub fn zero() -> Self {
        Vec3::new(0.0, 0.0, 0.0)
    }

    pub fn dot(&self, other: &Vec3) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn length(&self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn normalized(&self) -> Vec3 {
        let len = self.length();
        if len == 0.0 {
            *self
        } else {
            Vec3::new(self.x / len, self.y / len, self.z / len)
        }
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, other: Vec3) -> Vec3 {
        Vec3::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, other: Vec3) -> Vec3 {
        Vec3::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f64) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
}

impl fmt::Display for Vec3 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({:.4}, {:.4}, {:.4})", self.x, self.y, self.z)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4 {
    pub m: [[f64; 4]; 4],
}

impl Mat4 {
    pub fn new(m: [[f64; 4]; 4]) -> Self {
        Mat4 { m }
    }

    pub fn identity() -> Self {
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 {
            m[i][i] = 1.0;
        }
        Mat4::new(m)
    }

    pub fn translation(x: f64, y: f64, z: f64) -> Self {
        let mut mat = Mat4::identity();
        mat.m[0][3] = x;
        mat.m[1][3] = y;
        mat.m[2][3] = z;
        mat
    }

    pub fn scaling(x: f64, y: f64, z: f64) -> Self {
        let mut mat = Mat4::identity();
        mat.m[0][0] = x;
        mat.m[1][1] = y;
        mat.m[2][2] = z;
        mat
    }

    pub fn rotation_y(radians: f64) -> Self {
        let mut mat = Mat4::identity();
        let (s, c) = radians.sin_cos();
        mat.m[0][0] = c;
        mat.m[0][2] = s;
        mat.m[2][0] = -s;
        mat.m[2][2] = c;
        mat
    }

    pub fn mul_point(&self, p: &Vec3) -> Vec3 {
        let m = &self.m;
        Vec3::new(
            m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z + m[0][3],
            m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z + m[1][3],
            m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z + m[2][3],
        )
    }

    pub fn mul_vector(&self, v: &Vec3) -> Vec3 {
        let m = &self.m;
        Vec3::new(
            m[0][0] * v.x + m[0][1] * v.y + m[0][2] * v.z,
            m[1][0] * v.x + m[1][1] * v.y + m[1][2] * v.z,
            m[2][0] * v.x + m[2][1] * v.y + m[2][2] * v.z,
        )
    }
}

impl Mul for Mat4 {
    type Output = Mat4;
    fn mul(self, rhs: Mat4) -> Mat4 {
        let mut result = [[0.0; 4]; 4];
        for r in 0..4 {
            for c in 0..4 {
                let mut sum = 0.0;
                for k in 0..4 {
                    sum += self.m[r][k] * rhs.m[k][c];
                }
                result[r][c] = sum;
            }
        }
        Mat4::new(result)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Ray { origin, direction }
    }

    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    pub fn position(&self, t: f64) -> Vec3 {
        self.origin + self.direction * t
    }

    pub fn transform(&self, m: &Mat4) -> Ray {
        Ray::new(m.mul_point(&self.origin), m.mul_vector(&self.direction))
    }
}

impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Ray(origin: {}, direction: {})",
            self.origin, self.direction
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    fn vec3_approx_eq(a: Vec3, b: Vec3) -> bool {
        approx_eq(a.x, b.x) && approx_eq(a.y, b.y) && approx_eq(a.z, b.z)
    }

    #[test]
    fn test_new_creates_ray_with_given_origin_and_direction() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(4.0, 5.0, 6.0);
        let r = Ray::new(origin, direction);

        assert_eq!(r.origin(), origin);
        assert_eq!(r.direction(), direction);
    }

    #[test]
    fn test_accessors_return_expected_values() {
        let origin = Vec3::new(0.0, 0.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let r = Ray::new(origin, direction);

        assert_eq!(r.origin(), Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(r.direction(), Vec3::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_position_at_t_zero_returns_origin() {
        let origin = Vec3::new(2.0, 3.0, 4.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let r = Ray::new(origin, direction);

        assert_eq!(r.position(0.0), origin);
    }

    #[test]
    fn test_position_computes_point_along_ray() {
        let origin = Vec3::new(2.0, 3.0, 4.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let r = Ray::new(origin, direction);

        assert_eq!(r.position(1.0), Vec3::new(3.0, 3.0, 4.0));
        assert_eq!(r.position(-1.0), Vec3::new(1.0, 3.0, 4.0));
        assert_eq!(r.position(2.5), Vec3::new(4.5, 3.0, 4.0));
    }

    #[test]
    fn test_transform_with_translation_moves_origin_not_direction() {
        let r = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 1.0, 0.0));
        let m = Mat4::translation(3.0, 4.0, 5.0);

        let r2 = r.transform(&m);

        assert_eq!(r2.origin(), Vec3::new(4.0, 6.0, 8.0));
        assert_eq!(r2.direction(), Vec3::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn test_transform_with_scaling_scales_origin_and_direction() {
        let r = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 1.0, 0.0));
        let m = Mat4::scaling(2.0, 3.0, 4.0);

        let r2 = r.transform(&m);

        assert_eq!(r2.origin(), Vec3::new(2.0, 6.0, 12.0));
        assert_eq!(r2.direction(), Vec3::new(0.0, 3.0, 0.0));
    }

    #[test]
    fn test_transform_with_identity_matrix_is_unchanged() {
        let r = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0));
        let m = Mat4::identity();

        let r2 = r.transform(&m);

        assert_eq!(r2, r);
    }

    #[test]
    fn test_transform_with_rotation_rotates_direction() {
        let r = Ray::new(Vec3::zero(), Vec3::new(1.0, 0.0, 0.0));
        let m = Mat4::rotation_y(std::f64::consts::FRAC_PI_2);

        let r2 = r.transform(&m);

        assert!(vec3_approx_eq(r2.direction(), Vec3::new(0.0, 0.0, -1.0)));
    }

    #[test]
    fn test_display_formats_origin_and_direction() {
        let r = Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let printed = format!("{}", r);

        assert!(printed.contains("Ray"));
        assert!(printed.contains("1.0000"));
        assert!(printed.contains("0.0000"));
    }
}
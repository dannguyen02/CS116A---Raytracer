use glam::{EulerRot, Mat4, Quat, Vec3};

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    matrix: Mat4,
    inverse: Mat4,
    normal_matrix: Mat4,
}

#[allow(dead_code)]
impl Transform {
    pub fn new(translation: Vec3, rotation: Quat, scale: Vec3) -> Self {
        let matrix = Mat4::from_scale_rotation_translation(scale, rotation, translation);
        let inverse = matrix.inverse();
        Self {
            translation,
            rotation,
            scale,
            matrix,
            inverse,
            normal_matrix: inverse.transpose(),
        }
    }

    /// Convenience constructor with the rotation given as X, Y, Z angles in degrees.
    pub fn from_euler_degrees(translation: Vec3, rot_deg: Vec3, scale: Vec3) -> Self {
        let r = Quat::from_euler(
            EulerRot::XYZ,
            rot_deg.x.to_radians(),
            rot_deg.y.to_radians(),
            rot_deg.z.to_radians(),
        );
        Self::new(translation, r, scale)
    }

    pub fn identity() -> Self {
        Self::new(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE)
    }

    pub fn point_to_local(&self, p: Vec3) -> Vec3 {
        self.inverse.transform_point3(p)
    }

    pub fn vector_to_local(&self, v: Vec3) -> Vec3 {
        self.inverse.transform_vector3(v)
    }

    pub fn point_to_world(&self, p: Vec3) -> Vec3 {
        self.matrix.transform_point3(p)
    }

    pub fn normal_to_world(&self, n: Vec3) -> Vec3 {
        self.normal_matrix.transform_vector3(n).normalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-4;

    #[test]
    fn point_round_trip() {
        let t = Transform::from_euler_degrees(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(30.0, 45.0, 10.0),
            Vec3::new(2.0, 0.5, 1.5),
        );
        let p = Vec3::new(-0.7, 4.0, 2.2);
        let back = t.point_to_world(t.point_to_local(p));
        assert!((back - p).length() < EPS);
    }

    #[test]
    fn translate_then_scale() {
        //Unit point (1,0,0) scaled by 2 then moved by (0,0,-5) -> (2,0,-5)
        let t = Transform::new(Vec3::new(0.0, 0.0, -5.0), Quat::IDENTITY, Vec3::splat(2.0));
        assert!((t.point_to_world(Vec3::X) - Vec3::new(2.0, 0.0, -5.0)).length() < EPS);
    }

    #[test]
    fn vectors_ignore_translation() {
        let t = Transform::new(Vec3::new(10.0, 10.0, 10.0), Quat::IDENTITY, Vec3::ONE);
        assert!((t.vector_to_local(Vec3::Y) - Vec3::Y).length() < EPS);
    }

    #[test]
    fn normal_stays_perpendicular_under_nonuniform_scale() {
        let t = Transform::new(Vec3::ZERO, Quat::IDENTITY, Vec3::new(3.0, 1.0, 1.0));
        let p = Vec3::new(1.0, 1.0, 0.0).normalize();
        let n_local = p; // unit sphere normal = point
        let tangent_local = Vec3::new(-1.0, 1.0, 0.0).normalize();
        let n_world = t.normal_to_world(n_local);
        let tangent_world = t.point_to_world(p + tangent_local * 1e-3) - t.point_to_world(p);
        assert!(n_world.dot(tangent_world.normalize()).abs() < 1e-3);
    }
}

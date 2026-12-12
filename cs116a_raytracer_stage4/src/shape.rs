use crate::camera::Ray;
use crate::material::Material;
use crate::transform::Transform;
use glam::{Vec2, Vec3};

#[derive(Debug, Clone, Copy)]
pub struct HitRecord {
    pub t: f32,             // distance along the ray
    pub point: Vec3,        // world space hit point
    pub normal: Vec3,       // unit world normal, facing the incoming ray
    pub material: Material, // surface properties for Blinn-Phong
    pub uv: Vec2,           // texture coordinates (0..1, 0..1) at the hit point
}

pub trait Shape: Send + Sync {
    fn transform(&self) -> &Transform;
    fn material(&self) -> &Material;

    fn local_intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<(f32, Vec3)>;

    /// Texture coordinates for a point in the shape's LOCAL space.
    /// Shapes without a mapping return (0, 0); the sphere overrides this.
    fn local_uv(&self, _local_point: Vec3) -> Vec2 {
        Vec2::ZERO
    }

    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let tr = self.transform();
        let local_ray = Ray {
            origin: tr.point_to_local(ray.origin),
            direction: tr.vector_to_local(ray.direction), // keep length so t matches
        };
        let (t, local_normal) = self.local_intersect(&local_ray, t_min, t_max)?;

        let point = ray.at(t);
        let uv = self.local_uv(local_ray.at(t)); // map in local space, so the texture turns with the object
        let mut normal = tr.normal_to_world(local_normal);
        if normal.dot(ray.direction) > 0.0 {
            normal = -normal;
        }
        Some(HitRecord {
            t,
            point,
            normal,
            material: *self.material(),
            uv,
        })
    }
}

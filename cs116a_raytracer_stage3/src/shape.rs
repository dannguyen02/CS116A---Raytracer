use crate::camera::Ray;
use crate::material::Material;
use crate::transform::Transform;
use glam::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct HitRecord {
    pub t: f32,             // distance along the ray
    pub point: Vec3,        // world space hit point
    pub normal: Vec3,       // unit world normal, facing the incoming ray
    pub material: Material, // surface properties for Blinn-Phong
}

pub trait Shape: Send + Sync {
    fn transform(&self) -> &Transform;
    fn material(&self) -> &Material;

    fn local_intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<(f32, Vec3)>;

    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let tr = self.transform();
        let local_ray = Ray {
            origin: tr.point_to_local(ray.origin),
            direction: tr.vector_to_local(ray.direction), // keep length so t matches
        };
        let (t, local_normal) = self.local_intersect(&local_ray, t_min, t_max)?;

        let point = ray.at(t);
        let mut normal = tr.normal_to_world(local_normal);
        if normal.dot(ray.direction) > 0.0 {
            normal = -normal;
        }
        Some(HitRecord {
            t,
            point,
            normal,
            material: *self.material(),
        })
    }
}

use crate::camera::Ray;
use crate::light::PointLight;
use crate::shape::{HitRecord, Shape};
use crate::optics::beer_lambert;
use crate::texture::Texture;
use glam::Vec3;

/// Extra dimming of light that passes through a stone, standing in for the light that
/// refraction scatters away from the straight shadow ray.
const GEM_SHADOW_LIGHT: f32 = 0.6;

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<PointLight>,
    pub textures: Vec<Texture>,
    pub ambient: Vec3,
    pub sky_top: Vec3,
    pub sky_horizon: Vec3,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            shapes: Vec::new(),
            lights: Vec::new(),
            textures: Vec::new(),
            ambient: Vec3::splat(0.05),
            sky_top: Vec3::new(0.30, 0.42, 0.65),
            sky_horizon: Vec3::new(0.72, 0.78, 0.86),
        }
    }

    pub fn add<S: Shape + 'static>(&mut self, shape: S) {
        self.shapes.push(Box::new(shape));
    }

    pub fn add_light(&mut self, light: PointLight) {
        self.lights.push(light);
    }

    //Store a texture and return its id for Material::with_texture.
    pub fn add_texture(&mut self, texture: Texture) -> usize {
        self.textures.push(texture);
        self.textures.len() - 1
    }

    //Nearest hit across all shapes.
    pub fn closest_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let mut closest = None;
        let mut t_max = t_max;
        for shape in &self.shapes {
            if let Some(h) = shape.hit(ray, t_min, t_max) {
                t_max = h.t;
                closest = Some(h);
            }
        }
        closest
    }

    #[allow(dead_code)]
    pub fn in_shadow(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> bool {
        let shadow_ray = Ray::new(origin, dir);
        self.shapes
            .iter()
            .any(|s| s.hit(&shadow_ray, 1e-4, max_dist).is_some())
    }

    /// How much light gets from `origin` to a light `max_dist` away along `dir` (RGB, 0 to 1).
    /// Opaque shapes block it completely. A stone lets some through: it loses the Fresnel
    /// reflection at the two surfaces, (1 - R0)^2, and is tinted by Beer-Lambert over the
    /// chord it travels inside. Glowing shapes (light panels) never block light.
    /// This is an approximation: real stones also bend and focus the light (caustics).
    pub fn transmittance(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Vec3 {
        let ray = Ray::new(origin, dir);
        let mut through = Vec3::ONE;
        for shape in &self.shapes {
            let m = shape.material();
            if m.emission != Vec3::ZERO {
                continue;
            }
            let Some(entry) = shape.hit(&ray, 1e-4, max_dist) else { continue };
            let Some(gem) = m.dielectric else { return Vec3::ZERO };
            let inside = Ray::new(entry.point + dir * 1e-4, dir);
            let chord = shape.hit(&inside, 1e-4, max_dist - entry.t).map_or(0.0, |exit| exit.t);
            let r0 = ((gem.ior - 1.0) / (gem.ior + 1.0)).powi(2);
            through *= (1.0 - r0).powi(2) * beer_lambert(gem.absorption, chord) * GEM_SHADOW_LIGHT;
        }
        through
    }

    pub fn background(&self, ray: &Ray) -> Vec3 {
        let k = ray.direction.y.clamp(0.0, 1.0).powf(0.6);
        self.sky_horizon.lerp(self.sky_top, k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Material;
    use crate::plane::Plane;
    use crate::sphere::Sphere;

    fn scene() -> Scene {
        let mut s = Scene::new();
        s.add(Plane::new(Vec3::ZERO, Vec3::Y, Material::lambert(Vec3::splat(0.5))));
        s.add(Sphere::new(Vec3::new(0.0, 1.0, 0.0), 1.0, Material::lambert(Vec3::X)));
        s
    }

    #[test]
    fn sphere_in_front_of_plane_wins() {
        // Straight down onto the sphere's top: hits sphere at y = 2 before plane at y = 0.
        let r = Ray::new(Vec3::new(0.0, 5.0, 0.0), -Vec3::Y);
        let h = scene().closest_hit(&r, 1e-4, f32::INFINITY).unwrap();
        assert!((h.t - 3.0).abs() < 1e-4);
        assert_eq!(h.material.diffuse, Vec3::X);
    }

    #[test]
    fn order_does_not_matter() {
        let mut s = Scene::new();
        s.add(Sphere::new(Vec3::new(0.0, 1.0, 0.0), 1.0, Material::lambert(Vec3::X)));
        s.add(Plane::new(Vec3::ZERO, Vec3::Y, Material::lambert(Vec3::splat(0.5))));
        let r = Ray::new(Vec3::new(0.0, 5.0, 0.0), -Vec3::Y);
        assert_eq!(s.closest_hit(&r, 1e-4, f32::INFINITY).unwrap().material.diffuse, Vec3::X);
    }

    #[test]
    fn point_under_sphere_is_shadowed() {
        //Light straight above the sphere: the floor point under it is blocked.
        let s = scene();
        let p = Vec3::new(0.0, 1e-3, 0.0);
        let light = Vec3::new(0.0, 10.0, 0.0);
        let to_l = light - p;
        assert!(s.in_shadow(p, to_l.normalize(), to_l.length()));
    }

    #[test]
    fn open_floor_is_lit() {
        let s = scene();
        let p = Vec3::new(5.0, 1e-3, 0.0);
        let light = Vec3::new(5.0, 10.0, 0.0);
        let to_l = light - p;
        assert!(!s.in_shadow(p, to_l.normalize(), to_l.length()));
    }

    #[test]
    fn blocker_behind_light_does_not_shadow() {
        //Light between the point and the sphere: sphere is past the light, so no shadow.
        let s = scene();
        let p = Vec3::new(0.0, 5.0, 0.0);
        let light = Vec3::new(0.0, 4.0, 0.0); //sphere top is at y = 2, below the light
        let to_l = light - p;
        assert!(!s.in_shadow(p, to_l.normalize(), to_l.length()));
    }
}

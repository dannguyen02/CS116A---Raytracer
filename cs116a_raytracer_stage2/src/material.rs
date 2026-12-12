
use crate::camera::Ray;
use crate::scene::Scene;
use crate::shape::HitRecord;
use glam::Vec3;

//How far to push shadow rays off the surface so they don't hit it again.
pub const SHADOW_BIAS: f32 = 1e-3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,
}

impl Material {
    pub fn new(diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self {
            diffuse,
            specular,
            shininess,
        }
    }

    //Matte surface: Blinn-Phong with no specular.
    pub fn lambert(diffuse: Vec3) -> Self {
        Self::new(diffuse, Vec3::ZERO, 1.0)
    }

    //Glossy surface.
    pub fn blinn_phong(diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self::new(diffuse, specular, shininess)
    }
}

pub fn shade_pixel(hit: &HitRecord, ray: &Ray, scene: &Scene) -> Vec3 {
    let m = hit.material;
    let n = hit.normal;
    let v = -ray.direction; // toward the viewer

    //Ambient keeps shadows from being pure black.
    let mut color = scene.ambient * m.diffuse;

    for light in &scene.lights {
        let to_light = light.position - hit.point;
        let dist = to_light.length();
        let l = to_light / dist;

        let n_dot_l = n.dot(l);
        if n_dot_l <= 0.0 {
            continue; //surface faces away from this light
        }

        //Hard shadow: is anything between the point and the light?
        let shadow_origin = hit.point + n * SHADOW_BIAS;
        if scene.in_shadow(shadow_origin, l, dist) {
            continue;
        }

        let h = (l + v).normalize();
        let diffuse = m.diffuse * n_dot_l;
        let specular = m.specular * n.dot(h).max(0.0).powf(m.shininess);
        color += light.radiance() * (diffuse + specular);
    }
    color
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::light::PointLight;
    use crate::plane::Plane;
    use crate::sphere::Sphere;

    const EPS: f32 = 1e-4;
    const KD: Vec3 = Vec3::new(0.8, 0.4, 0.2);

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < EPS
    }

    fn floor_hit(m: Material) -> (HitRecord, Ray) {
        let hit = HitRecord {
            t: 5.0,
            point: Vec3::ZERO,
            normal: Vec3::Y,
            material: m,
        };
        let ray = Ray::new(Vec3::new(0.0, 5.0, 0.0), -Vec3::Y);
        (hit, ray)
    }

    fn scene_with_light(pos: Vec3) -> Scene {
        let mut s = Scene::new();
        s.ambient = Vec3::splat(0.1);
        s.add_light(PointLight::new(pos, Vec3::ONE, 1.0));
        s
    }

    #[test]
    fn lambert_light_overhead() {
        let s = scene_with_light(Vec3::new(0.0, 10.0, 0.0));
        let (hit, ray) = floor_hit(Material::lambert(KD));
        assert!(close(shade_pixel(&hit, &ray, &s), KD * 1.1));
    }

    #[test]
    fn lambert_light_at_60_degrees() {
        let angle = 60.0_f32.to_radians();
        let s = scene_with_light(Vec3::new(angle.sin(), angle.cos(), 0.0) * 10.0);
        let (hit, ray) = floor_hit(Material::lambert(KD));
        assert!(close(shade_pixel(&hit, &ray, &s), KD * 0.1 + KD * 0.5));
    }

    #[test]
    fn light_below_surface_gives_ambient_only() {
        let s = scene_with_light(Vec3::new(0.0, -10.0, 0.0));
        let (hit, ray) = floor_hit(Material::lambert(KD));
        assert!(close(shade_pixel(&hit, &ray, &s), KD * 0.1));
    }

    #[test]
    fn specular_peak_when_half_vector_equals_normal() {
        let ks = Vec3::splat(0.5);
        let s = scene_with_light(Vec3::new(0.0, 10.0, 0.0));
        let (hit, ray) = floor_hit(Material::blinn_phong(KD, ks, 100.0));
        assert!(close(shade_pixel(&hit, &ray, &s), KD * 0.1 + KD + ks));
    }

    #[test]
    fn higher_shininess_gives_smaller_highlight() {
        let angle = 30.0_f32.to_radians();
        let s = scene_with_light(Vec3::new(angle.sin(), angle.cos(), 0.0) * 10.0);
        let low = Material::blinn_phong(Vec3::ZERO, Vec3::ONE, 8.0);
        let high = Material::blinn_phong(Vec3::ZERO, Vec3::ONE, 256.0);
        let (h1, r) = floor_hit(low);
        let (h2, _) = floor_hit(high);
        assert!(shade_pixel(&h1, &r, &s).x > shade_pixel(&h2, &r, &s).x);
    }

    #[test]
    fn shadowed_point_gets_only_ambient() {
        let mut s = scene_with_light(Vec3::new(0.0, 10.0, 0.0));
        s.add(Plane::new(Vec3::ZERO, Vec3::Y, Material::lambert(KD)));
        s.add(Sphere::new(Vec3::new(0.0, 1.0, 0.0), 1.0, Material::lambert(Vec3::ONE)));
        //Floor point (0.5, 0, 0) is under the sphere, so the light is blocked.
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.5, 0.0, 0.0),
            normal: Vec3::Y,
            material: Material::lambert(KD),
        };
        let ray = Ray::new(Vec3::new(0.5, 0.0, 5.0), -Vec3::Z);
        assert!(close(shade_pixel(&hit, &ray, &s), KD * 0.1));
    }

    #[test]
    fn two_lights_add_up() {
        let mut s = scene_with_light(Vec3::new(0.0, 10.0, 0.0));
        s.add_light(PointLight::new(Vec3::new(0.0, 20.0, 0.0), Vec3::ONE, 0.5));
        let (hit, ray) = floor_hit(Material::lambert(KD));
        assert!(close(shade_pixel(&hit, &ray, &s), KD * 0.1 + KD * 1.0 + KD * 0.5));
    }
}

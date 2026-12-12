use crate::camera::Ray;
use crate::scene::Scene;
use crate::shape::HitRecord;
use glam::{Vec2, Vec3};

//How far to push shadow rays off the surface so they don't hit it again.
pub const SHADOW_BIAS: f32 = 1e-3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,
    pub texture: Option<usize>, // index into scene.textures; replaces the diffuse color
    pub emission: Vec3,         // light the surface gives off itself (stars)
    pub dielectric: Option<Dielectric>, // Some: a transparent stone that refracts
}

/// A transparent material (a gemstone).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dielectric {
    pub ior: f32,         // index of refraction n (diamond 2.42, sapphire 1.77, emerald 1.57)
    pub absorption: Vec3, // Beer-Lambert sigma per unit length, RGB (absorbing red makes blue)
    pub dispersion: f32,  // spread of n across R, G, B (0 = no fire); blue bends the most
}

impl Dielectric {
    /// Index of refraction for one color channel (0 red, 1 green, 2 blue).
    pub fn ior_for_channel(&self, channel: Option<usize>) -> f32 {
        match channel {
            Some(c) => self.ior + self.dispersion * (c as f32 - 1.0),
            None => self.ior,
        }
    }
}

impl Material {
    pub fn new(diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self {
            diffuse,
            specular,
            shininess,
            texture: None,
            emission: Vec3::ZERO,
            dielectric: None,
        }
    }

    //Matte surface: Blinn-Phong with no specular.
    #[allow(dead_code)]
    pub fn lambert(diffuse: Vec3) -> Self {
        Self::new(diffuse, Vec3::ZERO, 1.0)
    }

    //Glossy surface.
    pub fn blinn_phong(diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self::new(diffuse, specular, shininess)
    }

    //Use a picture (from scene.add_texture) as the diffuse color.
    //Keep `diffuse` white so the picture's own colors show as they are.
    pub fn with_texture(mut self, id: usize) -> Self {
        self.texture = Some(id);
        self
    }

    //A cut gemstone: transparent, refracts with index `ior`, colored by absorption.
    //`specular` gives the small bright glints of the lights on the facets.
    pub fn gem(ior: f32, absorption: Vec3, dispersion: f32) -> Self {
        Self {
            dielectric: Some(Dielectric { ior, absorption, dispersion }),
            ..Self::new(Vec3::ZERO, Vec3::splat(0.9), 600.0)
        }
    }

    //A surface that glows with its own color, lit or not.
    pub fn emissive(color: Vec3) -> Self {
        Self { emission: color, ..Self::new(Vec3::ZERO, Vec3::ZERO, 1.0) }
    }

    //The diffuse color at this hit: the texture pixel at (u, v) times `diffuse`, or just `diffuse`.
    pub fn diffuse_at(&self, uv: Vec2, scene: &Scene) -> Vec3 {
        match self.texture {
            Some(id) => scene.textures[id].sample(uv) * self.diffuse,
            None => self.diffuse,
        }
    }
}

pub fn shade_pixel(hit: &HitRecord, ray: &Ray, scene: &Scene) -> Vec3 {
    let m = hit.material;
    let n = hit.normal;
    let v = -ray.direction; // toward the viewer

    //Diffuse color from the texture (if any) at this hit's (u, v).
    let kd = m.diffuse_at(hit.uv, scene);

    //Ambient keeps shadows from being pure black; emission is the surface's own glow.
    let mut color = m.emission + scene.ambient * kd;

    for light in &scene.lights {
        let to_light = light.position - hit.point;
        let dist = to_light.length();
        let l = to_light / dist;

        let n_dot_l = n.dot(l);
        if n_dot_l <= 0.0 {
            continue; //surface faces away from this light
        }

        //Shadow: how much of the light reaches this point? 0 behind opaque objects,
        //a tinted fraction behind a gemstone (see Scene::transmittance).
        let shadow_origin = hit.point + n * SHADOW_BIAS;
        let through = scene.transmittance(shadow_origin, l, dist);
        if through == Vec3::ZERO {
            continue;
        }

        let h = (l + v).normalize();
        let diffuse = kd * n_dot_l;
        let specular = m.specular * n.dot(h).max(0.0).powf(m.shininess);
        color += light.radiance() * through * (diffuse + specular);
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
            uv: Vec2::ZERO,
            front_face: true,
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
            uv: Vec2::ZERO,
            front_face: true,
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

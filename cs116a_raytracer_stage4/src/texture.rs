// CS116A Ray Tracer, Stage 4: Basic texture mapping
//
// A texture is a picture we look up with two numbers (u, v), each from 0 to 1:
//   u runs left to right across the image,
//   v runs top to bottom (image files store the top row first).
// The color found there becomes the diffuse color in the Blinn Phong shader.

use crate::render::GAMMA;
use glam::{Vec2, Vec3};
use std::f32::consts::PI;
use std::path::Path;

pub struct Texture {
    pub width: u32,
    pub height: u32,
    pixels: Vec<Vec3>, // linear RGB, row major, row 0 = top of the image
}

impl Texture {
    /// Load a PNG or JPEG. Colors are converted from the file's gamma encoded
    /// values to linear light, because the renderer applies gamma at the end.
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let img = image::open(&path)
            .map_err(|e| format!("{}: {e}", path.as_ref().display()))?
            .to_rgb8();
        let (width, height) = img.dimensions();
        let pixels = img
            .pixels()
            .map(|p| Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32) / 255.0)
            .map(|c| c.powf(GAMMA))
            .collect();
        Ok(Self { width, height, pixels })
    }

    /// Build a texture from a function of (column, row). Used by the tests.
    #[allow(dead_code)]
    pub fn from_fn(width: u32, height: u32, f: impl Fn(u32, u32) -> Vec3) -> Self {
        let mut pixels = Vec::with_capacity((width * height) as usize);
        for y in 0..height {
            for x in 0..width {
                pixels.push(f(x, y));
            }
        }
        Self { width, height, pixels }
    }

    fn texel(&self, x: i64, y: i64) -> Vec3 {
        // u wraps around (the left and right edges of a world map meet);
        // v is clamped (the top and bottom rows are the poles).
        let x = x.rem_euclid(self.width as i64) as u32;
        let y = y.clamp(0, self.height as i64 - 1) as u32;
        self.pixels[(y * self.width + x) as usize]
    }

    /// Nearest pixel lookup: the simplest version.
    #[allow(dead_code)]
    pub fn sample_nearest(&self, uv: Vec2) -> Vec3 {
        let x = (uv.x * self.width as f32).floor() as i64;
        let y = (uv.y * self.height as f32).floor() as i64;
        self.texel(x, y)
    }

    /// Bilinear lookup: blend the 4 nearest pixels so close-ups are smooth, not blocky.
    pub fn sample(&self, uv: Vec2) -> Vec3 {
        // Pixel centers sit at (i + 0.5) / width, so shift by half a pixel.
        let fx = uv.x * self.width as f32 - 0.5;
        let fy = uv.y * self.height as f32 - 0.5;
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let top = self.texel(x0, y0).lerp(self.texel(x0 + 1, y0), tx);
        let bottom = self.texel(x0, y0 + 1).lerp(self.texel(x0 + 1, y0 + 1), tx);
        top.lerp(bottom, ty)
    }
}

/// Spherical mapping for a point p on the unit sphere (y axis = north pole).
///
///   alpha = atan2(x, z)   angle around the y axis, in (-pi, pi]   (longitude)
///   theta = acos(y)       angle down from the north pole, in [0, pi] (latitude)
///   u = alpha / (2 pi) + 0.5
///   v = theta / pi
///
/// The front of the sphere (+z, facing a camera on the +z axis) gets u = 0.5,
/// the middle of the image. Moving right (+x) increases u, so the picture is not mirrored.
/// v = 0 at the north pole matches the image's top row, so north is up.
pub fn sphere_uv(p: Vec3) -> Vec2 {
    let p = p.normalize();
    let alpha = p.x.atan2(p.z);
    let theta = p.y.clamp(-1.0, 1.0).acos();
    Vec2::new(alpha / (2.0 * PI) + 0.5, theta / PI)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-5;

    fn close(a: Vec2, b: Vec2) -> bool {
        (a - b).length() < EPS
    }

    #[test]
    fn poles_and_equator() {
        assert!((sphere_uv(Vec3::Y).y - 0.0).abs() < EPS); // north pole: top row
        assert!((sphere_uv(-Vec3::Y).y - 1.0).abs() < EPS); // south pole: bottom row
        assert!(close(sphere_uv(Vec3::Z), Vec2::new(0.5, 0.5))); // front: image center
    }

    #[test]
    fn going_around_increases_u() {
        // Front (+z) -> right (+x) -> back (-z) covers u = 0.5 -> 0.75 -> 1.0.
        assert!(close(sphere_uv(Vec3::X), Vec2::new(0.75, 0.5)));
        assert!(close(sphere_uv(-Vec3::X), Vec2::new(0.25, 0.5)));
        // The back (-z) is the seam where the map's left and right edges meet: u = 0 or 1.
        let back = sphere_uv(-Vec3::Z).x;
        assert!(back.abs() < EPS || (back - 1.0).abs() < EPS);
    }

    #[test]
    fn latitude_45_degrees() {
        // 45 degrees above the equator is a quarter of the way from top to bottom.
        let p = Vec3::new(0.0, 1.0, 1.0).normalize();
        assert!((sphere_uv(p).y - 0.25).abs() < EPS);
    }

    #[test]
    fn uv_stays_in_range() {
        for i in 0..200 {
            let a = i as f32 * 0.37;
            let p = Vec3::new(a.cos() * (a * 0.7).sin(), (a * 1.3).cos(), a.sin());
            let uv = sphere_uv(p);
            assert!((0.0..=1.0).contains(&uv.x) && (0.0..=1.0).contains(&uv.y));
        }
    }

    fn quadrants() -> Texture {
        // 2 x 2 image: top left red, top right green, bottom left blue, bottom right white.
        Texture::from_fn(2, 2, |x, y| match (x, y) {
            (0, 0) => Vec3::X,
            (1, 0) => Vec3::Y,
            (0, 1) => Vec3::Z,
            _ => Vec3::ONE,
        })
    }

    #[test]
    fn nearest_lookup_reads_the_right_pixel() {
        let t = quadrants();
        assert_eq!(t.sample_nearest(Vec2::new(0.25, 0.25)), Vec3::X); // top left
        assert_eq!(t.sample_nearest(Vec2::new(0.75, 0.25)), Vec3::Y); // top right
        assert_eq!(t.sample_nearest(Vec2::new(0.25, 0.75)), Vec3::Z); // bottom left
    }

    #[test]
    fn bilinear_hits_pixel_centers_and_blends_between() {
        let t = quadrants();
        assert!((t.sample(Vec2::new(0.25, 0.25)) - Vec3::X).length() < EPS);
        // Halfway between the two top pixels (also wraps): a 50/50 mix of red and green.
        let mid = t.sample(Vec2::new(0.5, 0.25));
        assert!((mid - Vec3::new(0.5, 0.5, 0.0)).length() < EPS);
    }

    #[test]
    fn u_wraps_around() {
        let t = quadrants();
        assert_eq!(t.sample_nearest(Vec2::new(1.25, 0.25)), t.sample_nearest(Vec2::new(0.25, 0.25)));
    }
}

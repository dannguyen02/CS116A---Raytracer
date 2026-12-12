use glam::Vec3;
use image::{Rgb, RgbImage};
use std::path::Path;

pub struct Film {
    pub width: u32,
    pub height: u32,
    pixels: Vec<Vec3>,
}

impl Film {
    //Create a film filled with black.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![Vec3::ZERO; (width * height) as usize],
        }
    }

    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    fn index(&self, x: u32, y: u32) -> usize {
        assert!(x < self.width && y < self.height, "pixel ({x}, {y}) out of range");
        (y * self.width + x) as usize
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Vec3) {
        let i = self.index(x, y);
        self.pixels[i] = color;
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Vec3 {
        self.pixels[self.index(x, y)]
    }

    //Fill every pixel with one color.
    #[allow(dead_code)]
    pub fn clear(&mut self, color: Vec3) {
        self.pixels.iter_mut().for_each(|p| *p = color);
    }

    //Convert a [0,1] float channel to a byte.
    fn to_u8(c: f32) -> u8 {
        (c.clamp(0.0, 1.0) * 255.0).round() as u8
    }

    //Archive the film to a PNG file.
    pub fn save_png<P: AsRef<Path>>(&self, path: P) -> image::ImageResult<()> {
        let mut img = RgbImage::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let c = self.get_pixel(x, y);
                img.put_pixel(x, y, Rgb([Self::to_u8(c.x), Self::to_u8(c.y), Self::to_u8(c.z)]));
            }
        }
        img.save(path)
    }
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_film_is_black() {
        let f = Film::new(4, 3);
        assert_eq!(f.width, 4);
        assert_eq!(f.height, 3);
        for y in 0..3 {
            for x in 0..4 {
                assert_eq!(f.get_pixel(x, y), Vec3::ZERO);
            }
        }
    }

    #[test]
    fn set_then_get() {
        let mut f = Film::new(10, 10);
        let red = Vec3::new(1.0, 0.0, 0.0);
        f.set_pixel(3, 7, red);
        assert_eq!(f.get_pixel(3, 7), red);
        assert_eq!(f.get_pixel(7, 3), Vec3::ZERO); // x and y not swapped
    }

    #[test]
    #[should_panic]
    fn out_of_range_panics() {
        let f = Film::new(2, 2);
        f.get_pixel(2, 0);
    }

    #[test]
    fn png_round_trip() {
        //Paint a known pattern, save, read the file back and compare.
        let (w, h) = (8, 6);
        let mut f = Film::new(w, h);
        f.clear(Vec3::new(0.0, 0.0, 1.0)); // blue background
        f.set_pixel(0, 0, Vec3::new(1.0, 0.0, 0.0)); // top left red
        f.set_pixel(w - 1, h - 1, Vec3::new(0.0, 1.0, 0.0)); // bottom right green
        f.set_pixel(4, 2, Vec3::new(1.0, 1.0, 1.0)); // white

        let path = std::env::temp_dir().join("cs116a_film_test.png");
        f.save_png(&path).expect("save failed");

        let img = image::open(&path).expect("open failed").to_rgb8();
        assert_eq!(img.dimensions(), (w, h));
        assert_eq!(img.get_pixel(0, 0).0, [255, 0, 0]);
        assert_eq!(img.get_pixel(w - 1, h - 1).0, [0, 255, 0]);
        assert_eq!(img.get_pixel(4, 2).0, [255, 255, 255]);
        assert_eq!(img.get_pixel(1, 1).0, [0, 0, 255]);
        let _ = std::fs::remove_file(path);
    }
}

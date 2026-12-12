// CS116A Ray Tracer, Stage 2: Point light

use glam::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct PointLight {
    pub position: Vec3,
    pub color: Vec3,
    pub intensity: f32,
}

impl PointLight {
    pub fn new(position: Vec3, color: Vec3, intensity: f32) -> Self {
        Self {
            position,
            color,
            intensity,
        }
    }

    /// The RGB strength of the light.
    pub fn radiance(&self) -> Vec3 {
        self.color * self.intensity
    }
}

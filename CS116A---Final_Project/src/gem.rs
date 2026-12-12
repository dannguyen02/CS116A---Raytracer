// Gemstone 

use crate::material::Material;
use crate::mesh::PolyMesh;
use glam::Vec3;
use std::f32::consts::TAU;

/// The numbers that define a round brilliant. Defaults are Tolkowsky's ideal cut.
#[derive(Debug, Clone, Copy)]
pub struct CutParams {
    pub table: f32,          // table radius as a fraction of the girdle radius (0.53 = 53 %)
    pub crown_angle: f32,    // degrees between the bezel facets and the girdle plane
    pub pavilion_angle: f32, // degrees between the pavilion mains and the girdle plane
    pub girdle: f32,         // girdle thickness (fraction of the radius)
    pub star: f32,           // how far the star facets reach down the crown (0..1)
    pub lower_half: f32,     // how far the lower girdle facets reach toward the culet (0..1)
}

impl Default for CutParams {
    fn default() -> Self {
        Self { table: 0.53, crown_angle: 34.5, pavilion_angle: 40.75, girdle: 0.03, star: 0.5, lower_half: 0.77 }
    }
}

impl CutParams {
    pub fn crown_height(&self) -> f32 {
        (1.0 - self.table) * self.crown_angle.to_radians().tan()
    }
    pub fn pavilion_depth(&self) -> f32 {
        self.pavilion_angle.to_radians().tan()
    }
}

/// Point at angle `a` (radians around y), radius `r`, height `y`.
fn ring(a: f32, r: f32, y: f32) -> Vec3 {
    Vec3::new(r * a.cos(), y, -r * a.sin())
}

/// Round brilliant cut, girdle radius 1, girdle centered at y = 0.
pub fn round_brilliant(p: CutParams, material: Material) -> PolyMesh {
    let mut m = PolyMesh::new(material);
    let step = TAU / 8.0; // 8-fold symmetry
    let g_top = p.girdle / 2.0;
    let g_bot = -p.girdle / 2.0;
    let y_table = g_top + p.crown_height();
    let y_culet = g_bot - p.pavilion_depth();

    // Table: 8 corners T[k] on the crown cone, plus a center point for a triangle fan.
    let table_center = m.add_vertex(Vec3::new(0.0, y_table, 0.0));
    let t: Vec<usize> = (0..8).map(|k| m.add_vertex(ring(k as f32 * step, p.table, y_table))).collect();
    // Girdle: 16 points around the top edge (GU) and bottom edge (GL).
    let gu: Vec<usize> = (0..16).map(|j| m.add_vertex(ring(j as f32 * step / 2.0, 1.0, g_top))).collect();
    let gl: Vec<usize> = (0..16).map(|j| m.add_vertex(ring(j as f32 * step / 2.0, 1.0, g_bot))).collect();
    // Star points S[k], halfway between table corners, part way down the crown.
    let r_star = p.table + p.star * (1.0 - p.table);
    let y_star = y_table - p.star * p.crown_height();
    let s: Vec<usize> = (0..8).map(|k| m.add_vertex(ring((k as f32 + 0.5) * step, r_star, y_star))).collect();
    // Lower girdle points P[k] on the pavilion, `lower_half` of the way down to the culet.
    let r_low = 1.0 - p.lower_half;
    let y_low = g_bot - p.lower_half * p.pavilion_depth();
    let pl: Vec<usize> = (0..8).map(|k| m.add_vertex(ring((k as f32 + 0.5) * step, r_low, y_low))).collect();
    let culet = m.add_vertex(Vec3::new(0.0, y_culet, 0.0));

    let tri = |m: &mut PolyMesh, a: usize, b: usize, c: usize| m.add_triangle([a, b, c], [0, 0, 0]);
    for k in 0..8 {
        let k1 = (k + 1) % 8;
        let km = (k + 7) % 8;
        let (g0, g1, g2) = (2 * k, 2 * k + 1, (2 * k + 2) % 16);
        // Crown
        tri(&mut m, table_center, t[k], t[k1]); // table
        tri(&mut m, t[k], s[k], t[k1]); // star facet
        tri(&mut m, t[k], s[km], gu[g0]); // bezel (kite) = 2 triangles
        tri(&mut m, t[k], gu[g0], s[k]);
        tri(&mut m, s[k], gu[g0], gu[g1]); // upper girdle facets
        tri(&mut m, s[k], gu[g1], gu[g2]);
        // Girdle band (thin vertical sides)
        for j in [g0, g1] {
            let j2 = (j + 1) % 16;
            tri(&mut m, gu[j], gl[j], gl[j2]);
            tri(&mut m, gu[j], gl[j2], gu[j2]);
        }
        // Pavilion
        tri(&mut m, culet, pl[km], gl[g0]); // pavilion main (kite) = 2 triangles
        tri(&mut m, culet, gl[g0], pl[k]);
        tri(&mut m, pl[k], gl[g0], gl[g1]); // lower girdle facets
        tri(&mut m, pl[k], gl[g1], gl[g2]);
    }
    finish(m, Vec3::new(0.0, (y_table + y_culet) / 2.0, 0.0))
}

/// Simplest faceted stone (8 triangles): the fallback shape and a good first test.
#[allow(dead_code)]
pub fn octahedron(material: Material) -> PolyMesh {
    let mut m = PolyMesh::new(material);
    let v: Vec<usize> = [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z, Vec3::Y, -Vec3::Y]
        .iter()
        .map(|&p| m.add_vertex(p))
        .collect();
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.add_triangle([v[i], v[j], v[4]], [0, 0, 0]);
        m.add_triangle([v[j], v[i], v[5]], [0, 0, 0]);
    }
    finish(m, Vec3::ZERO)
}

/// Make every triangle wind counterclockwise seen from outside (the stone is convex, so
/// "outside" = away from its center), then give each facet its own flat normal.
fn finish(mut m: PolyMesh, center: Vec3) -> PolyMesh {
    for i in 0..m.triangles.len() {
        let [a, b, c] = m.triangles[i].v.map(|k| m.vertices[k]);
        let face = (b - a).cross(c - a);
        if face.dot((a + b + c) / 3.0 - center) < 0.0 {
            m.triangles[i].v.swap(1, 2);
        }
    }
    m.triangles.retain(|t| {
        let [a, b, c] = t.v.map(|k| m.vertices[k]);
        (b - a).cross(c - a).length() > 1e-9 // drop degenerate triangles
    });
    m.set_flat_normals();
    m.update_bounds();
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::Ray;
    use crate::shape::Shape;

    fn mat() -> Material {
        Material::lambert(Vec3::ONE)
    }

    #[test]
    fn tolkowsky_proportions() {
        let p = CutParams::default();
        // crown height = (1 - 0.53) tan(34.5) = 0.323, pavilion depth = tan(40.75) = 0.861
        assert!((p.crown_height() - 0.3231).abs() < 1e-3);
        assert!((p.pavilion_depth() - 0.8611).abs() < 1e-3);
    }

    #[test]
    fn brilliant_has_the_right_triangle_count() {
        // 8 table + 8 star + 16 bezel + 16 upper girdle + 32 girdle band + 16 mains + 16 lower girdle
        assert_eq!(round_brilliant(CutParams::default(), mat()).triangles.len(), 112);
    }

    #[test]
    fn every_normal_points_outward() {
        let g = round_brilliant(CutParams::default(), mat());
        let center = Vec3::new(0.0, -0.27, 0.0);
        for t in &g.triangles {
            let centroid = t.v.map(|k| g.vertices[k]).iter().sum::<Vec3>() / 3.0;
            assert!(g.normals[t.n[0]].dot(centroid - center) > 0.0);
        }
    }

    #[test]
    fn table_is_flat_and_on_top() {
        // A ray straight down the middle hits the table: flat, normal straight up.
        let g = round_brilliant(CutParams::default(), mat());
        let h = g.hit(&Ray::new(Vec3::new(0.1, 5.0, 0.05), -Vec3::Y), 1e-4, f32::INFINITY).unwrap();
        assert!((h.normal - Vec3::Y).length() < 1e-4);
        assert!((h.point.y - (0.015 + CutParams::default().crown_height())).abs() < 1e-4);
        assert!(h.front_face);
    }

    #[test]
    fn ray_inside_sees_the_back_side() {
        // From the center, any direction hits the stone from inside (front_face = false).
        let g = round_brilliant(CutParams::default(), mat());
        for d in [Vec3::X, -Vec3::Y, Vec3::new(0.3, 1.0, -0.2)] {
            let h = g.hit(&Ray::new(Vec3::new(0.0, -0.2, 0.0), d), 1e-4, f32::INFINITY).unwrap();
            assert!(!h.front_face);
        }
    }

    #[test]
    fn octahedron_is_closed_and_outward() {
        let o = octahedron(mat());
        assert_eq!(o.triangles.len(), 8);
        let h = o.hit(&Ray::new(Vec3::new(0.0, 0.0, 5.0), -Vec3::Z), 1e-4, f32::INFINITY).unwrap();
        assert!(h.front_face && (h.point.z - 1.0).abs() < 1e-4);
    }
}

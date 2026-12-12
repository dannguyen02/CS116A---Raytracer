// CS116A Ray Tracer, Stage 3: Polygon mesh (indexed triangles + vertex normals)
//
// Indexed method: every vertex position and every normal is stored once in a
// shared array, and each triangle stores INDICES into those arrays instead of
// copies. A triangle keeps a separate normal index for each corner, so one
// vertex can have different normals on different triangles (hard edges), or
// share one averaged normal (smooth shading).

use crate::camera::Ray;
use crate::material::Material;
use crate::shape::Shape;
use crate::transform::Transform;
use glam::{Mat3, Vec3};

/// One triangle: three vertex indices and three normal indices (one per corner).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tri {
    pub v: [usize; 3],
    pub n: [usize; 3],
}

/// Result of a ray / triangle test: ray parameter and barycentric coordinates.
#[derive(Debug, Clone, Copy)]
pub struct TriHit {
    pub t: f32,
    pub beta: f32,
    pub gamma: f32,
}

pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<Tri>,
    pub transform: Transform,
    pub material: Material,
    bounds: (Vec3, Vec3), // local space bounding box, used to skip rays that miss the mesh
}

#[allow(dead_code)]
impl PolyMesh {
    pub fn new(material: Material) -> Self {
        Self {
            vertices: Vec::new(),
            normals: Vec::new(),
            triangles: Vec::new(),
            transform: Transform::identity(),
            material,
            bounds: (Vec3::ZERO, Vec3::ZERO),
        }
    }

    pub fn from_parts(vertices: Vec<Vec3>, normals: Vec<Vec3>, triangles: Vec<Tri>, material: Material) -> Self {
        let mut m = Self { vertices, normals, triangles, ..Self::new(material) };
        m.update_bounds();
        m
    }

    pub fn with_transform(mut self, transform: Transform) -> Self {
        self.transform = transform;
        self
    }

    pub fn add_vertex(&mut self, p: Vec3) -> usize {
        self.vertices.push(p);
        self.vertices.len() - 1
    }

    pub fn add_normal(&mut self, n: Vec3) -> usize {
        self.normals.push(n.normalize());
        self.normals.len() - 1
    }

    pub fn add_triangle(&mut self, v: [usize; 3], n: [usize; 3]) {
        self.triangles.push(Tri { v, n });
    }

    /// The three corner positions and three corner normals of triangle i.
    pub fn triangle(&self, i: usize) -> ([Vec3; 3], [Vec3; 3]) {
        let tri = self.triangles[i];
        (
            tri.v.map(|k| self.vertices[k]),
            tri.n.map(|k| self.normals[k]),
        )
    }

    /// Iterate over all triangles as (positions, normals).
    pub fn iter_triangles(&self) -> impl Iterator<Item = ([Vec3; 3], [Vec3; 3])> + '_ {
        (0..self.triangles.len()).map(move |i| self.triangle(i))
    }

    /// Recompute the local bounding box. Call after adding vertices by hand.
    pub fn update_bounds(&mut self) {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for &p in &self.vertices {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        self.bounds = (lo, hi);
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.bounds
    }

    /// Give every triangle its own flat face normal (hard edges everywhere).
    pub fn set_flat_normals(&mut self) {
        self.normals.clear();
        for i in 0..self.triangles.len() {
            let [a, b, c] = self.triangles[i].v.map(|k| self.vertices[k]);
            let n = self.add_normal((b - a).cross(c - a));
            self.triangles[i].n = [n, n, n];
        }
    }

    /// One normal per vertex: the area weighted average of the face normals
    /// around it (smooth shading). Used for .obj files that have no "vn" lines.
    pub fn set_smooth_normals(&mut self) {
        let mut sum = vec![Vec3::ZERO; self.vertices.len()];
        for tri in &self.triangles {
            let [a, b, c] = tri.v.map(|k| self.vertices[k]);
            let face = (b - a).cross(c - a); // length = 2 * area, so bigger faces count more
            for k in tri.v {
                sum[k] += face;
            }
        }
        self.normals = sum.into_iter().map(|n| n.normalize_or(Vec3::Y)).collect();
        for tri in &mut self.triangles {
            tri.n = tri.v;
        }
    }

    fn ray_hits_bounds(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        let (lo, hi) = self.bounds;
        let inv = ray.direction.recip();
        let t0 = (lo - ray.origin) * inv;
        let t1 = (hi - ray.origin) * inv;
        let near = t0.min(t1).max_element().max(t_min);
        let far = t0.max(t1).min_element().min(t_max);
        near <= far
    }
}

/// Ray / triangle intersection with Cramer's rule (lecture 7, Marschner & Shirley 4.4.2).
/// Solves  e + t d = a + beta (b - a) + gamma (c - a)  for beta, gamma and t.
pub fn hit_triangle(e: Vec3, d: Vec3, [a, b, c]: [Vec3; 3], t_min: f32, t_max: f32) -> Option<TriHit> {
    let c0 = a - b;
    let c1 = a - c;
    let rhs = a - e;

    let det = Mat3::from_cols(c0, c1, d).determinant();
    if det.abs() < 1e-12 {
        return None; // ray parallel to the triangle's plane
    }
    // Test in order t, gamma, beta and stop as soon as one fails.
    let t = Mat3::from_cols(c0, c1, rhs).determinant() / det;
    if t <= t_min || t >= t_max {
        return None;
    }
    let gamma = Mat3::from_cols(c0, rhs, d).determinant() / det;
    if !(0.0..=1.0).contains(&gamma) {
        return None;
    }
    let beta = Mat3::from_cols(rhs, c1, d).determinant() / det;
    if beta < 0.0 || beta > 1.0 - gamma {
        return None;
    }
    Some(TriHit { t, beta, gamma })
}

/// Shading normal: weighted average of the three vertex normals,
/// n = alpha na + beta nb + gamma nc  with alpha = 1 - beta - gamma.
pub fn interpolate_normal([na, nb, nc]: [Vec3; 3], beta: f32, gamma: f32) -> Vec3 {
    let alpha = 1.0 - beta - gamma;
    (alpha * na + beta * nb + gamma * nc).normalize()
}

impl Shape for PolyMesh {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn material(&self) -> &Material {
        &self.material
    }

    /// Linear search: test every triangle and keep the closest hit.
    fn local_intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<(f32, Vec3)> {
        if self.triangles.is_empty() || !self.ray_hits_bounds(ray, t_min, t_max) {
            return None;
        }
        let mut closest = t_max;
        let mut best: Option<(usize, TriHit)> = None;
        for (i, tri) in self.triangles.iter().enumerate() {
            let corners = tri.v.map(|k| self.vertices[k]);
            if let Some(h) = hit_triangle(ray.origin, ray.direction, corners, t_min, closest) {
                closest = h.t; // later triangles must be closer
                best = Some((i, h));
            }
        }
        let (i, h) = best?;
        let normals = self.triangles[i].n.map(|k| self.normals[k]);
        Some((h.t, interpolate_normal(normals, h.beta, h.gamma)))
    }
}

/// Hardcoded test mesh: square pyramid with flat normals (hard edges).
pub fn pyramid(material: Material) -> PolyMesh {
    let mut m = PolyMesh::new(material);
    let apex = m.add_vertex(Vec3::new(0.0, 1.0, 0.0));
    let base = [
        m.add_vertex(Vec3::new(-1.0, 0.0, 1.0)),
        m.add_vertex(Vec3::new(1.0, 0.0, 1.0)),
        m.add_vertex(Vec3::new(1.0, 0.0, -1.0)),
        m.add_vertex(Vec3::new(-1.0, 0.0, -1.0)),
    ];
    for i in 0..4 {
        let (p, q) = (base[i], base[(i + 1) % 4]);
        m.add_triangle([p, q, apex], [0, 0, 0]);
    }
    m.add_triangle([base[0], base[2], base[1]], [0, 0, 0]);
    m.add_triangle([base[0], base[3], base[2]], [0, 0, 0]);
    m.set_flat_normals(); // each face gets its own normal: the apex has 4 different normals
    m.update_bounds();
    m
}

/// Hardcoded test mesh: a coarse sphere made of connected triangles.
/// smooth = true shares one normal per vertex (pointing out from the center),
/// smooth = false gives each triangle its own flat normal.
pub fn low_poly_sphere(rings: usize, segments: usize, smooth: bool, material: Material) -> PolyMesh {
    use std::f32::consts::PI;
    let mut m = PolyMesh::new(material);
    for r in 0..=rings {
        let phi = PI * r as f32 / rings as f32;
        for s in 0..segments {
            let theta = 2.0 * PI * s as f32 / segments as f32;
            let p = Vec3::new(phi.sin() * theta.cos(), phi.cos(), -phi.sin() * theta.sin());
            m.add_vertex(p);
            m.add_normal(p); // unit sphere: normal = position
        }
    }
    let idx = |r: usize, s: usize| r * segments + s % segments;
    for r in 0..rings {
        for s in 0..segments {
            let (a, b, c, d) = (idx(r, s), idx(r + 1, s), idx(r + 1, s + 1), idx(r, s + 1));
            if r != 0 {
                m.add_triangle([a, b, d], [a, b, d]);
            }
            if r != rings - 1 {
                m.add_triangle([d, b, c], [d, b, c]);
            }
        }
    }
    if !smooth {
        m.set_flat_normals();
    }
    m.update_bounds();
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-4;

    fn mat() -> Material {
        Material::lambert(Vec3::ONE)
    }

    fn unit_tri() -> [Vec3; 3] {
        [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)]
    }

    #[test]
    fn straight_on_hit_gives_t_and_barycentrics() {
        // Ray from (0.25, 0.5, 5) straight down -z: hits at t = 5, beta = 0.25, gamma = 0.5.
        let h = hit_triangle(Vec3::new(0.25, 0.5, 5.0), -Vec3::Z, unit_tri(), 0.0, f32::INFINITY).unwrap();
        assert!((h.t - 5.0).abs() < EPS);
        assert!((h.beta - 0.25).abs() < EPS);
        assert!((h.gamma - 0.5).abs() < EPS);
    }

    #[test]
    fn outside_and_parallel_miss() {
        let outside = hit_triangle(Vec3::new(0.75, 0.75, 5.0), -Vec3::Z, unit_tri(), 0.0, f32::INFINITY);
        assert!(outside.is_none()); // beta + gamma = 1.5 > 1
        let parallel = hit_triangle(Vec3::new(0.2, 0.2, 5.0), Vec3::X, unit_tri(), 0.0, f32::INFINITY);
        assert!(parallel.is_none());
        let behind = hit_triangle(Vec3::new(0.2, 0.2, 5.0), Vec3::Z, unit_tri(), 0.0, f32::INFINITY);
        assert!(behind.is_none());
    }

    #[test]
    fn normal_interpolation_is_weighted_average() {
        let ns = [Vec3::X, Vec3::Y, Vec3::Z];
        // At a corner the normal equals that corner's normal.
        assert!((interpolate_normal(ns, 0.0, 0.0) - Vec3::X).length() < EPS);
        assert!((interpolate_normal(ns, 1.0, 0.0) - Vec3::Y).length() < EPS);
        // At the centroid it is the normalized average.
        let c = interpolate_normal(ns, 1.0 / 3.0, 1.0 / 3.0);
        assert!((c - Vec3::ONE.normalize()).length() < EPS);
    }

    #[test]
    fn indexed_storage_shares_vertices() {
        let p = pyramid(mat());
        assert_eq!(p.vertices.len(), 5); // apex + 4 base corners, shared
        assert_eq!(p.triangles.len(), 6);
        // The apex is used by 4 triangles, each with a different normal (hard edges).
        let apex_normals: Vec<Vec3> = p.triangles.iter().take(4).map(|t| p.normals[t.n[2]]).collect();
        for i in 0..4 {
            for j in i + 1..4 {
                assert!((apex_normals[i] - apex_normals[j]).length() > 0.1);
            }
        }
        assert_eq!(p.iter_triangles().count(), 6);
    }

    #[test]
    fn mesh_hit_picks_nearest_triangle() {
        // Pyramid: ray straight down from above the apex hits a side face near y = 1, not the base.
        let p = pyramid(mat());
        let r = Ray::new(Vec3::new(0.1, 5.0, 0.0), -Vec3::Y);
        let h = p.hit(&r, 1e-4, f32::INFINITY).expect("hit");
        assert!((h.point.y - 0.9).abs() < 1e-3);
        assert!(h.normal.y > 0.0 && h.normal.x > 0.0); // the +x side face
    }

    #[test]
    fn smooth_sphere_normal_points_out_from_center() {
        let s = low_poly_sphere(8, 12, true, mat());
        let r = Ray::new(Vec3::new(0.3, 0.2, 5.0), -Vec3::Z);
        let h = s.hit(&r, 1e-4, f32::INFINITY).expect("hit");
        // Interpolated normal is close to the true sphere normal, the flat one less so.
        let true_n = h.point.normalize();
        assert!(h.normal.dot(true_n) > 0.995);
    }

    #[test]
    fn transformed_mesh_moves_with_transform() {
        let t = Transform::from_euler_degrees(Vec3::new(0.0, 0.0, -10.0), Vec3::ZERO, Vec3::splat(2.0));
        let p = pyramid(mat()).with_transform(t);
        let r = Ray::new(Vec3::new(0.0, 0.5, 0.0), -Vec3::Z);
        let h = p.hit(&r, 1e-4, f32::INFINITY).expect("hit");
        // Front face of a pyramid scaled by 2 at z = -10: at height 0.5 the face is at z = -10 + 1.5.
        assert!((h.point.z - (-8.5)).abs() < 1e-3);
    }

    #[test]
    fn smooth_normals_average_faces() {
        let mut p = pyramid(mat());
        p.set_smooth_normals();
        assert_eq!(p.normals.len(), p.vertices.len());
        // Apex normal of a symmetric pyramid points straight up.
        assert!((p.normals[0] - Vec3::Y).length() < EPS);
    }
}

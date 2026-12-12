// CS116A Ray Tracer, Stage 3: simplified Wavefront .obj reader
//
// Supported lines:
//   v  x y z        vertex position
//   vn x y z        vertex normal
//   f  a b c        triangle; each corner may be  v,  v/vt,  v//vn  or  v/vt/vn
//   o name / g name starts a new object (so a scene's vase, table and backdrop
//                    can get different materials)
// Everything else (vt, usemtl, mtllib, s, comments) is ignored.
// Indices in .obj start at 1 (negative indices count back from the end).
// Faces with more than 3 corners are split into a fan of triangles.
// If a face has no normals, smooth normals are computed by averaging face normals.

use crate::material::Material;
use crate::mesh::{PolyMesh, Tri};
use glam::Vec3;
use std::fs;
use std::path::Path;

/// One named object from an .obj file.
pub struct ObjObject {
    pub name: String,
    pub mesh: PolyMesh,
}

/// Raw triangles while parsing: corner indices into the file-wide arrays.
struct Corner {
    v: usize,
    n: Option<usize>,
}

struct Group {
    name: String,
    faces: Vec<[Corner; 3]>,
}

fn resolve(index: &str, count: usize, line_no: usize) -> Result<usize, String> {
    let i: i64 = index
        .parse()
        .map_err(|_| format!("line {line_no}: bad index '{index}'"))?;
    let k = if i > 0 { i - 1 } else { count as i64 + i }; // 1 based, or negative = relative
    if k < 0 || k as usize >= count {
        return Err(format!("line {line_no}: index {i} out of range (have {count})"));
    }
    Ok(k as usize)
}

fn parse_vec3(parts: &[&str], line_no: usize) -> Result<Vec3, String> {
    if parts.len() < 3 {
        return Err(format!("line {line_no}: expected 3 numbers"));
    }
    let f = |s: &str| s.parse::<f32>().map_err(|_| format!("line {line_no}: bad number '{s}'"));
    Ok(Vec3::new(f(parts[0])?, f(parts[1])?, f(parts[2])?))
}

/// Parse .obj text into separate objects, each one its own PolyMesh.
pub fn parse_obj_objects(text: &str, material: Material) -> Result<Vec<ObjObject>, String> {
    let mut positions: Vec<Vec3> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut groups = vec![Group { name: String::from("default"), faces: Vec::new() }];

    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.split('#').next().unwrap_or("").trim();
        let mut it = line.split_whitespace();
        let Some(keyword) = it.next() else { continue };
        let rest: Vec<&str> = it.collect();
        match keyword {
            "v" => positions.push(parse_vec3(&rest, line_no)?),
            "vn" => normals.push(parse_vec3(&rest, line_no)?.normalize_or(Vec3::Y)),
            "o" | "g" => {
                let name = rest.join(" ");
                // Reuse the current group if nothing was added to it yet.
                if groups.last().is_some_and(|g| g.faces.is_empty()) {
                    groups.last_mut().unwrap().name = name;
                } else {
                    groups.push(Group { name, faces: Vec::new() });
                }
            }
            "f" => {
                if rest.len() < 3 {
                    return Err(format!("line {line_no}: face needs at least 3 corners"));
                }
                let mut corners = Vec::with_capacity(rest.len());
                for c in &rest {
                    let mut fields = c.split('/');
                    let v = resolve(fields.next().unwrap_or(""), positions.len(), line_no)?;
                    let _vt = fields.next(); // texture coordinate: not used yet
                    let n = match fields.next() {
                        Some(s) if !s.is_empty() => Some(resolve(s, normals.len(), line_no)?),
                        _ => None,
                    };
                    corners.push((v, n));
                }
                // Fan: (0, 1, 2), (0, 2, 3), ... ; a triangle gives exactly one.
                for k in 1..corners.len() - 1 {
                    let pick = |j: usize| Corner { v: corners[j].0, n: corners[j].1 };
                    groups.last_mut().unwrap().faces.push([pick(0), pick(k), pick(k + 1)]);
                }
            }
            _ => {} // vt, usemtl, mtllib, s, l, ... ignored
        }
    }

    let mut objects = Vec::new();
    for g in groups.into_iter().filter(|g| !g.faces.is_empty()) {
        objects.push(ObjObject { name: g.name.clone(), mesh: build_mesh(&g, &positions, &normals, material) });
    }
    if objects.is_empty() {
        return Err(String::from("no faces found"));
    }
    Ok(objects)
}

/// Copy only the vertices and normals a group uses, so each object is a compact mesh.
fn build_mesh(g: &Group, positions: &[Vec3], normals: &[Vec3], material: Material) -> PolyMesh {
    let mut v_map = vec![usize::MAX; positions.len()];
    let mut n_map = vec![usize::MAX; normals.len()];
    let mut mesh = PolyMesh::new(material);
    let mut missing_normals = false;

    for face in &g.faces {
        let mut v = [0; 3];
        let mut n = [0; 3];
        for (k, c) in face.iter().enumerate() {
            if v_map[c.v] == usize::MAX {
                v_map[c.v] = mesh.add_vertex(positions[c.v]);
            }
            v[k] = v_map[c.v];
            match c.n {
                Some(ni) => {
                    if n_map[ni] == usize::MAX {
                        n_map[ni] = mesh.add_normal(normals[ni]);
                    }
                    n[k] = n_map[ni];
                }
                None => missing_normals = true,
            }
        }
        mesh.triangles.push(Tri { v, n });
    }
    if missing_normals {
        mesh.set_smooth_normals();
    }
    mesh.update_bounds();
    mesh
}

/// Parse .obj text into one mesh containing every face.
pub fn parse_obj(text: &str, material: Material) -> Result<PolyMesh, String> {
    let objects = parse_obj_objects(text, material)?;
    let mut all = PolyMesh::new(material);
    for o in objects {
        let (v0, n0) = (all.vertices.len(), all.normals.len());
        all.vertices.extend(o.mesh.vertices);
        all.normals.extend(o.mesh.normals);
        for t in o.mesh.triangles {
            all.triangles.push(Tri { v: t.v.map(|k| k + v0), n: t.n.map(|k| k + n0) });
        }
    }
    all.update_bounds();
    Ok(all)
}

pub fn load_obj<P: AsRef<Path>>(path: P, material: Material) -> Result<PolyMesh, String> {
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.as_ref().display()))?;
    parse_obj(&text, material)
}

pub fn load_obj_objects<P: AsRef<Path>>(path: P, material: Material) -> Result<Vec<ObjObject>, String> {
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.as_ref().display()))?;
    parse_obj_objects(&text, material)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mat() -> Material {
        Material::lambert(Vec3::ONE)
    }

    const TWO_TRIS: &str = "\
# a unit square made of two triangles, with normals
v 0 0 0
v 1 0 0
v 1 1 0
v 0 1 0
vn 0 0 1
f 1//1 2//1 3//1
f 1//1 3//1 4//1
";

    #[test]
    fn reads_vertices_normals_and_faces() {
        let m = parse_obj(TWO_TRIS, mat()).unwrap();
        assert_eq!(m.vertices.len(), 4);
        assert_eq!(m.normals.len(), 1); // shared normal stored once
        assert_eq!(m.triangles.len(), 2);
        assert_eq!(m.triangles[1].v, [0, 2, 3]); // 1 based in the file, 0 based here
        assert_eq!(m.normals[0], Vec3::Z);
    }

    #[test]
    fn all_index_formats() {
        let text = "v 0 0 0\nv 1 0 0\nv 0 1 0\nvt 0 0\nvn 0 0 1\n\
                    f 1 2 3\nf 1/1 2/1 3/1\nf 1//1 2//1 3//1\nf 1/1/1 2/1/1 3/1/1\nf -3 -2 -1\n";
        let m = parse_obj(text, mat()).unwrap();
        assert_eq!(m.triangles.len(), 5);
        for t in &m.triangles {
            assert_eq!(t.v, [0, 1, 2]);
        }
    }

    #[test]
    fn missing_normals_are_computed() {
        let m = parse_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n", mat()).unwrap();
        assert_eq!(m.normals.len(), 3);
        assert!((m.normals[0] - Vec3::Z).length() < 1e-5);
    }

    #[test]
    fn quad_becomes_two_triangles() {
        let m = parse_obj("v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n", mat()).unwrap();
        assert_eq!(m.triangles.len(), 2);
    }

    #[test]
    fn objects_are_split_by_name() {
        let text = "o Vase\nv 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n\
                    o Table\nv 0 0 1\nv 1 0 1\nv 0 1 1\nf 4 5 6\nf 4 6 5\n";
        let objs = parse_obj_objects(text, mat()).unwrap();
        assert_eq!(objs.len(), 2);
        assert_eq!(objs[0].name, "Vase");
        assert_eq!(objs[1].name, "Table");
        assert_eq!(objs[1].mesh.triangles.len(), 2);
        assert_eq!(objs[1].mesh.vertices.len(), 3); // only its own vertices
    }

    #[test]
    fn bad_index_is_an_error() {
        assert!(parse_obj("v 0 0 0\nf 1 2 3\n", mat()).is_err());
    }
}

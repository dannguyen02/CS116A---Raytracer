# CS116A Ray Tracer, Stage 3: AI Prompts and Answers

Topic: polygon meshes (indexed triangles, vertex normals), ray/triangle intersection, and a simplified .obj reader.
Questions are grouped by assignment step. Code refers to `src/mesh.rs`, `src/obj.rs` and `src/main.rs`.

---

## Part 1: Designing the PolyMesh

### Q1. What is the "indexed" method for storing a mesh, and why is it better than storing 3 copies of each vertex per triangle?

**Answer:** In the indexed method every vertex position is stored once in a shared array, and each triangle stores three *indices* into that array instead of three copies of the points.

```
vertices:  [ P0, P1, P2, P3, P4 ]
triangle:  [ 0, 1, 4 ]   means corners P0, P1, P4
```

Why it is better:
* **Less memory.** In a closed mesh each vertex is shared by about 6 triangles. Copies would store each point about 6 times.
* **Consistency.** Moving one vertex moves every triangle that uses it. With copies, the copies can drift apart and leave cracks.
* **Connectivity.** Two triangles that share an index share an edge, which is what lets us average normals across neighbors for smooth shading.
* It is also how .obj files store data, so reading a file maps directly onto the structure.

### Q2. Why store normals in their own array instead of one normal per vertex?

**Answer:** Because a vertex does not always have just one normal. If normals were tied one to one with vertices, every triangle touching a vertex would be forced to use the same normal there, so every edge would be shaded smooth. With a separate normal array, each triangle corner picks its own normal index. Corners that should look smooth point to the same averaged normal; corners on a sharp edge point to different normals. It also lets identical normals be stored once (a flat face's 3 corners can all use one entry), and it matches the .obj format, where `v` and `vn` are separate lists and each face corner is written `v//vn`.

### Q3. How can one vertex have more than one normal? Why does that create a hard edge?

**Answer:** The same vertex *index* can appear in several triangles, and each of those triangles can give that corner a *different normal index*. Example: the pyramid's apex is used by 4 side faces, and each face gives the apex its own face normal, so the apex has 4 normals.

Shading depends on the normal (n·l, n·h). At the shared edge, the triangle on one side uses its normal and the triangle on the other side uses a different one, so the brightness jumps suddenly across the edge. That sudden jump is what we see as a hard (sharp) edge. If both sides used the same averaged normal at the shared vertices, the brightness would change gradually and the edge would look smooth.

### Q4. What's the difference between a face normal and a vertex normal?

**Answer:**
* **Face normal:** perpendicular to the flat triangle itself, computed from its corners: n = normalize((b − a) × (c − a)). It is the same everywhere on the triangle, so it gives flat, faceted shading.
* **Vertex normal:** a normal assigned to a corner, usually the average of the face normals around that vertex. It approximates the normal of the smooth surface the mesh represents. Interpolating vertex normals across a triangle makes the shading change smoothly, so a coarse mesh looks curved.

The face normal describes the triangle's real geometry; vertex normals describe the surface we are pretending it is.

### Q5. What fields does my `PolyMesh` struct need?

**Answer:**

```rust
pub struct PolyMesh {
    pub vertices: Vec<Vec3>,   // each position stored once
    pub normals: Vec<Vec3>,    // each normal stored once
    pub triangles: Vec<Tri>,   // indices into vertices and normals
    pub transform: Transform,  // place the mesh in the world (same as other shapes)
    pub material: Material,    // how it is shaded
    bounds: (Vec3, Vec3),      // local bounding box, for a quick "ray missed the whole mesh" test
}
```

`transform` and `material` are needed because `PolyMesh` is a `Shape` like `Sphere` and `Plane`. The bounding box is optional but makes rendering much faster.

### Q6. How should I define a triangle?

**Answer:** Yes, two fixed size arrays of indices, one for vertex positions and one for normals:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tri {
    pub v: [usize; 3], // indices into mesh.vertices
    pub n: [usize; 3], // indices into mesh.normals, one per corner
}
```

`usize` is Rust's type for indexing into a `Vec`. Keeping `v` and `n` separate is what allows one vertex to have different normals in different triangles. `Copy` makes it cheap to pass around (it is just 6 numbers).

### Q7. How do I write a function that takes a triangle index and returns its 3 vertex positions and 3 normals?

**Answer:** Look up the triangle, then turn each index into the stored value. Arrays have a `.map()` method that does this for all three at once:

```rust
pub fn triangle(&self, i: usize) -> ([Vec3; 3], [Vec3; 3]) {
    let tri = self.triangles[i];
    (
        tri.v.map(|k| self.vertices[k]), // 3 positions
        tri.n.map(|k| self.normals[k]),  // 3 normals
    )
}
```

### Q8. How do I write an iterator over all triangles in Rust?

**Answer:** Return `impl Iterator<Item = ...>` and build it from a range of indices with `.map()`, reusing the function above:

```rust
pub fn iter_triangles(&self) -> impl Iterator<Item = ([Vec3; 3], [Vec3; 3])> + '_ {
    (0..self.triangles.len()).map(move |i| self.triangle(i))
}
```

* `impl Iterator` means "some iterator type"; the caller does not need to know the exact type.
* `+ '_` says the iterator borrows `self`, so it cannot outlive the mesh.
* `move` copies `i` into the closure.

Usage: `for (corners, normals) in mesh.iter_triangles() { ... }`

---

## Part 2: The hit function

### Q9. How does the ray-triangle test from Lecture 7 work? Why set the ray equal to a + β(b − a) + γ(c − a)?

**Answer:** A triangle is a *parametric* surface: every point in its plane can be reached by starting at corner a and walking β along edge (b − a) and γ along edge (c − a):

```
p = a + β(b − a) + γ(c − a)
```

The ray is p(t) = e + t·d. A hit is a point that is on both, so we set them equal:

```
e + t·d = a + β(b − a) + γ(c − a)
```

Moving the unknowns to one side gives:

```
β(a − b) + γ(a − c) + t·d = a − e
```

That is 3 equations (x, y, z) with 3 unknowns (β, γ, t). Solving it tells us *where* along the ray the plane is hit (t) and *where in the triangle* that point is (β, γ), which we then use for the inside test and for normal interpolation.

### Q10. What are barycentric coordinates (α, β, γ), and what does it mean when one is negative?

**Answer:** They describe a point as a weighted mix of the triangle's corners:

```
p = α·a + β·b + γ·c,   with α + β + γ = 1   (so α = 1 − β − γ)
```

Each weight says how close p is to that corner: at corner a, α = 1 and the others are 0; at the center all three are 1/3.

* All three between 0 and 1: p is **inside** the triangle. In code: β ≥ 0, γ ≥ 0, β + γ ≤ 1.
* One weight negative: p is **outside**, on the far side of the edge opposite that corner. For example, γ < 0 means p is past edge ab.

Example: a = (0,0), b = (4,0), c = (0,4), p = (1,2) gives β = 0.25, γ = 0.5, α = 0.25, so p is inside.

### Q11. How does Cramer's rule solve the 3×3 system for β, γ and t?

**Answer:** Write the system as a matrix with the three unknowns' coefficient vectors as columns:

```
[ (a − b)  (a − c)  d ] · [β, γ, t]ᵀ = (a − e)
       A                                rhs
```

Cramer's rule: each unknown = det(A with that unknown's column replaced by rhs) / det(A).

```
β = det[ rhs,     (a − c), d   ] / det(A)
γ = det[ (a − b), rhs,     d   ] / det(A)
t = det[ (a − b), (a − c), rhs ] / det(A)
```

If det(A) ≈ 0 the matrix is singular, which means the ray is parallel to the triangle's plane: no single solution, so no hit.

### Q12. Why check t first, then γ, then β, and stop early?

**Answer:** Each value costs a determinant, and most rays miss most triangles. Checking in an order that can reject quickly saves work:
1. **t** first: if the hit is behind the ray or farther than the closest hit already found, nothing else matters.
2. **γ** next: must be between 0 and 1.
3. **β** last: must satisfy β ≥ 0 and β + γ ≤ 1, which needs γ already computed.

Returning as soon as one test fails skips the remaining determinants. With thousands of triangles per ray, that adds up to a big speedup. (This order is from Marschner & Shirley 4.4.2.)

### Q13. How do I blend the three vertex normals with α, β, γ? Why normalize afterward?

**Answer:** Use the same barycentric weights that locate the hit point:

```
n = α·na + β·nb + γ·nc,   α = 1 − β − γ
```

```rust
pub fn interpolate_normal([na, nb, nc]: [Vec3; 3], beta: f32, gamma: f32) -> Vec3 {
    let alpha = 1.0 - beta - gamma;
    (alpha * na + beta * nb + gamma * nc).normalize()
}
```

Normalize because a weighted average of unit vectors pointing in different directions is *shorter* than 1. For example, the average of (1,0,0) and (0,1,0) is (0.5,0.5,0), length 0.707. Shading uses dot products as cosines (n·l), which is only true for unit vectors, so an unnormalized normal would make the middle of triangles too dark.

### Q14. How do I compute a 3×3 determinant in glam?

**Answer:** Build a `Mat3` from three column vectors and call `.determinant()`:

```rust
let det = Mat3::from_cols(c0, c1, d).determinant();
```

`from_cols` takes **columns**, which matches how the Cramer system is written (each unknown's coefficient vector is a column). The determinant is the scalar triple product c0 · (c1 × d).

### Q15. What should `hit_triangle` return: just t, or t plus β and γ?

**Answer:** t plus β and γ. t gives the hit point and lets the mesh find the closest triangle, but the normal interpolation needs β and γ too. Returning `Option` handles the miss case:

```rust
pub struct TriHit { pub t: f32, pub beta: f32, pub gamma: f32 }

pub fn hit_triangle(e: Vec3, d: Vec3, [a, b, c]: [Vec3; 3], t_min: f32, t_max: f32) -> Option<TriHit>
```

Keeping the normal out of this function also keeps it a pure geometry test that is easy to unit test.

### Q16. How does the mesh's hit loop over every triangle and keep only the closest hit?

**Answer:** Linear search: test each triangle, and every time one hits, make its t the new `t_max` so later triangles only count if they are closer.

```rust
let mut closest = t_max;
let mut best = None;
for (i, tri) in self.triangles.iter().enumerate() {
    let corners = tri.v.map(|k| self.vertices[k]);
    if let Some(h) = hit_triangle(ray.origin, ray.direction, corners, t_min, closest) {
        closest = h.t;          // shrink the range
        best = Some((i, h));
    }
}
let (i, h) = best?;             // no hit at all: return None
let normals = self.triangles[i].n.map(|k| self.normals[k]);
Some((h.t, interpolate_normal(normals, h.beta, h.gamma)))
```

The normal is interpolated only once, for the winning triangle.

### Q17. How does my mesh plug into the existing `Shape` trait?

**Answer:** Implement the same three methods as `Sphere` and `Plane`:

```rust
impl Shape for PolyMesh {
    fn transform(&self) -> &Transform { &self.transform }
    fn material(&self) -> &Material { &self.material }
    fn local_intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<(f32, Vec3)> {
        // linear search over triangles (Q16), in LOCAL space
    }
}
```

The trait's default `hit` already transforms the ray into local space, calls `local_intersect`, then transforms the hit point and normal back to world space and flips the normal to face the ray. So the mesh only has to work in its own coordinates, and `scene.add(mesh)` works like any other shape. (For multithreaded rendering the trait also requires `Send + Sync`.)

### Q18. What epsilon should I use for the "ray is parallel" check, and why not `== 0`?

**Answer:** Floating point math almost never produces exactly 0. A ray that is parallel up to rounding error gives something like 1e−9, so `== 0` misses it and we divide by a tiny number, getting huge, meaningless t values. Comparing `det.abs() < EPS` catches "too close to zero to trust."

The size depends on scale: the determinant is a product of three lengths, so for objects about 1 unit big it is around 1. A very small epsilon like `1e-12` only rejects truly degenerate cases; `1e-8` is also common. Too large an epsilon would reject real hits on grazing triangles.

---

## Part 3: Hardcoded test meshes

### Q19. What are the 5 vertices and 6 triangles of a square pyramid?

**Answer:**

```
0: apex (0, 1, 0)
1: (−1, 0,  1)   2: ( 1, 0,  1)
3: ( 1, 0, −1)   4: (−1, 0, −1)
```

Triangles (counterclockwise seen from outside, so normals point out):

```
sides: [1, 2, 0]  [2, 3, 0]  [3, 4, 0]  [4, 1, 0]
base:  [1, 3, 2]  [1, 4, 3]   (the square split into 2 triangles)
```

5 vertices shared by 6 triangles is a good small example of the indexed method: the apex is reused 4 times.

### Q20. What does vertex order (winding) do to the direction of a face normal?

**Answer:** The face normal is (b − a) × (c − a), and the cross product flips sign when you swap the order. Counterclockwise corners (seen from a side) make the normal point toward that side; clockwise makes it point away. Example: front face [1, 2, 0] gives (2,0,0) × (1,1,−1) = (0, 2, 2), pointing outward and up. Swapping two corners would give (0, −2, −2), pointing into the pyramid. Our `Shape::hit` flips normals to face the ray, so wrong winding does not break flat shading, but it does break *averaged* smooth normals (an inward face cancels out its neighbors). Keep winding consistent: counterclockwise from outside.

### Q21. How do I give the pyramid flat normals (one per face) so the edges look sharp?

**Answer:** Compute each triangle's face normal, store it once, and point all three corners of that triangle at it:

```rust
pub fn set_flat_normals(&mut self) {
    self.normals.clear();
    for i in 0..self.triangles.len() {
        let [a, b, c] = self.triangles[i].v.map(|k| self.vertices[k]);
        let n = self.add_normal((b - a).cross(c - a));
        self.triangles[i].n = [n, n, n];
    }
}
```

Each face is evenly lit, and neighboring faces have different normals, so the edges between them look sharp.

### Q22. How do I build a small set of connected triangles with shared averaged normals so it looks smooth?

**Answer:** Use connected triangles that share vertices, and give each vertex one normal that every triangle uses. Two ways to get that normal:
1. **From the shape you are approximating.** For a low poly sphere, the true normal at a point is its direction from the center, so normal = normalize(position). Set each triangle's normal indices equal to its vertex indices.
2. **By averaging face normals.** For any mesh, add up the face normals of all triangles touching a vertex, then normalize:

```rust
for tri in &self.triangles {
    let [a, b, c] = tri.v.map(|k| self.vertices[k]);
    let face = (b - a).cross(c - a);  // its length = 2 × area, so bigger faces count more
    for k in tri.v { sum[k] += face; }
}
// normals[k] = sum[k].normalize();  tri.n = tri.v;
```

Because neighbors share the same normal along their common edge, interpolation makes the shading continuous.

### Q23. How can I tell from a render whether my normals are flat or interpolated?

**Answer:**
* **Flat:** each triangle is one solid brightness, with visible facets like a disco ball, and highlights are blocky (whole triangles light up).
* **Interpolated:** brightness changes smoothly across triangles, and highlights are round and soft. But the **silhouette** (outline) is still made of straight segments, because interpolation changes shading, not shape.

Best test: render the *same* triangles twice, once flat and once smooth, side by side. That is `mesh_hardcoded.png`: red sphere flat, blue sphere smooth. To check the normals themselves, color each pixel by its normal: `color = 0.5 * n + 0.5`. Smooth normals give smooth color gradients; flat ones give patches.

### Q24. What unit tests prove my triangle hit is correct?

**Answer:** Use a simple triangle a = (0,0,0), b = (1,0,0), c = (0,1,0) in the z = 0 plane:

| Test | Ray | Expected |
|---|---|---|
| Known hit | from (0.25, 0.5, 5), direction (0,0,−1) | t = 5, β = 0.25, γ = 0.5 |
| Miss outside | from (0.75, 0.75, 5), down −z | None (β + γ = 1.5 > 1) |
| Parallel | from (0.2, 0.2, 5), direction (1,0,0) | None (det ≈ 0) |
| From behind | from (0.2, 0.2, 5), direction (0,0,+1) | None (t < 0) |

Plus mesh level tests: a ray down onto the pyramid hits the side face, not the base (closest hit); interpolated normals equal the corner normal at a corner and the normalized average at the center; a transformed mesh is hit where the transform puts it.

---

## Part 4: The .obj reader

### Q25. What do `v`, `vn`, `vt` and `f` lines mean in an .obj file?

**Answer:**

| Line | Meaning | Example |
|---|---|---|
| `v x y z` | vertex position | `v 1.0 0.0 -1.0` |
| `vn x y z` | vertex normal | `vn 0 1 0` |
| `vt u v` | texture coordinate (not needed yet) | `vt 0.5 0.5` |
| `f ...` | face, listing its corners by index | `f 1//1 2//1 3//1` |

Other lines (`#` comments, `o`/`g` object names, `s` smoothing groups, `usemtl`, `mtllib`) can be skipped, except `o`/`g`, which we use to split objects.

### Q26. What are the 4 ways a face corner can be written, and how do I split them?

**Answer:**

| Corner | Means |
|---|---|
| `1` | vertex only |
| `1/2` | vertex / texture |
| `1//3` | vertex / (no texture) / normal |
| `1/2/3` | vertex / texture / normal |

Split on `/`: the first field is always the vertex, the second (maybe empty) is texture, the third (if present and not empty) is the normal.

```rust
let mut fields = corner.split('/');
let v = fields.next();          // "1"
let _vt = fields.next();        // "", "2" or missing
let n = match fields.next() {   // "3" or missing
    Some(s) if !s.is_empty() => Some(s),
    _ => None,
};
```

### Q27. Why do .obj indices start at 1, and what do negative indices mean?

**Answer:** The format was designed in the 1980s and simply counts from 1, like many file formats and languages of that time. Rust vectors start at 0, so subtract 1: `f 1 2 3` means `vertices[0], vertices[1], vertices[2]`.

Negative indices count backward from the most recent element: `-1` is the last vertex read so far, `-2` the one before. Index = count + i. They let a program write a face right after its vertices without tracking totals.

```rust
let k = if i > 0 { i - 1 } else { count as i64 + i };
```

Always check the result is in range and return an error if not.

### Q28. How do I read a file line by line in Rust and split each line into words?

**Answer:**

```rust
let text = std::fs::read_to_string(path)?;          // whole file as a String
for line in text.lines() {
    let line = line.split('#').next().unwrap_or("").trim();  // drop comments
    let mut words = line.split_whitespace();
    let Some(keyword) = words.next() else { continue };      // skip blank lines
    let rest: Vec<&str> = words.collect();
    match keyword {
        "v" => { /* parse rest[0..3] */ }
        "f" => { /* parse corners */ }
        _ => {}                                              // ignore the rest
    }
}
```

`split_whitespace` handles any mix of spaces and tabs. `text.lines().enumerate()` also gives line numbers for error messages.

### Q29. How do I parse strings into numbers with error handling?

**Answer:** `parse::<f32>()` returns a `Result`, which is `Err` if the text is not a number. Turn it into a helpful message with `map_err`, and pass it up with `?`:

```rust
fn parse_vec3(parts: &[&str], line_no: usize) -> Result<Vec3, String> {
    if parts.len() < 3 {
        return Err(format!("line {line_no}: expected 3 numbers"));
    }
    let f = |s: &str| s.parse::<f32>()
        .map_err(|_| format!("line {line_no}: bad number '{s}'"));
    Ok(Vec3::new(f(parts[0])?, f(parts[1])?, f(parts[2])?))
}
```

The loader returns `Result<PolyMesh, String>`, so a bad file prints a clear error instead of crashing.

### Q30. What should happen when a face has no normals?

**Answer:** Compute them. Two options:
* **Flat:** one face normal per triangle (faceted look).
* **Smooth:** average the face normals around each vertex (Q22).

Our reader uses smooth normals when any face is missing them, because most models without `vn` (like the Utah teapot) are meant to look smooth. For a model that should look faceted, call `set_flat_normals()` instead.

### Q31. What should happen with faces that have 4 or more corners (quads)?

**Answer:** The assignment does not require quads, but they are easy to support by splitting into a **fan** of triangles from the first corner:

```
f 1 2 3 4   →   (1, 2, 3) and (1, 3, 4)
f with n corners → n − 2 triangles: (0, k, k+1) for k = 1 .. n−2
```

This is correct for convex polygons, which is what modelers produce. Simpler alternative: tell Blender to export **Triangulated Mesh** so there are no quads at all.

### Q32. Where can I find a small public domain .obj to test, and how many triangles is reasonable for a linear search?

**Answer:** The *common-3d-test-models* collection on GitHub (github.com/alecjacobson/common-3d-test-models) has classic models with their sources listed. We used the **Utah teapot** (Martin Newell, 6,320 triangles). Other good small ones: the Stanford bunny low-res versions, Blender's Suzanne (about 1,000 triangles).

Cost ≈ rays × triangles. A 1024×768 image with 4 rays per pixel is about 3 million rays, plus shadow rays. With linear search:
* under about 1,000 triangles: seconds
* about 5,000 to 10,000: tens of seconds to a few minutes (with the bounding box check and multiple threads)
* 100,000+: too slow without an acceleration structure (BVH)

### Q33. How do I scale and move a loaded model so it sits on the floor in view?

**Answer:** Models come in any size and position, so use the mesh's bounding box (min and max corner):
1. Scale s = desired height / (max.y − min.y).
2. The bottom center of the model is (center x, min.y, center z). Move it to the target spot: translation = target − s·bottom_center.

```rust
let (lo, hi) = mesh.bounds();
let s = height / (hi.y - lo.y);
let base = Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
Transform::new(position - r * (base * s), r, Vec3::splat(s))  // r = optional turn
```

Check: the bottom center goes to s·base, then rotated, then translated to exactly `position`.

---

## Part 5: The Blender scene

### Q34. How do I model a vase, a table and a backdrop with basic Blender tools?

**Answer:** (Blender 4.x; numbers typed after a key make it exact.)
* **Backdrop:** Add → Plane, **S 6**. Edit mode, select the back edge, **E Z 6** to extrude a wall up. Select the corner edge, **Ctrl+B** and scroll for about 8 segments to curve it. Shade Smooth. Name it *Backdrop*.
* **Table:** Add → Cube, scale **S X 2, S Y 1, S Z 0.05**, move **G Z 1.5**. Legs: a cube **S 0.1, S Z 7.25, G Z 0.725**, move to a corner, **Shift+D** to copy to the other 3 corners. Select all parts, **Ctrl+J** to join. Shade Flat. Name it *Table*.
* **Vase:** Add → Cylinder (32 vertices), **S 0.4, S Z 1.2**. Edit mode, **Ctrl+R** for 6 loop cuts. Select each ring (Option+click) and scale it to shape a base, belly, neck and lip. Delete the top face to open it. Shade Smooth, **G Z 2.03** onto the table. Name it *Vase*.
* Finally select all, **Ctrl+A → All Transforms**.

### Q35. What export settings make Blender write triangles and normals in a format my reader handles?

**Answer:** File → Export → Wavefront (.obj):
* **Forward Axis −Z, Up Axis Y** (defaults)
* Geometry: **Apply Modifiers ✓, Normals ✓, Triangulated Mesh ✓, UV Coordinates ✗**
* Grouping: **Object Groups ✓** (writes `o Vase`, `o Table`, ...)
* Materials: **Export ✗** (we set materials in code)

Save as `models/scene.obj`. Faces then look like `f 12//5 13//5 14//6`, which the reader handles.

### Q36. Why do Blender and my ray tracer disagree about which axis is up, and how does the exporter fix it?

**Answer:** Blender uses **Z up** (like architecture and CAD: x, y on the ground plane). Our ray tracer, like OpenGL and most game engines, uses **Y up** (the camera looks down −z). Exported directly, a vase would lie on its side.

The exporter's **Up Axis: Y** and **Forward Axis: −Z** options rotate everything as it is written: Blender (x, y, z) becomes (x, z, −y) in the file. So Blender's up (z) becomes the file's y, and the scene loads standing upright.

### Q37. How do I give each object its own material when it's all one .obj file?

**Answer:** Keep the objects separate while reading. Blender writes an `o Name` line before each object's faces. The reader starts a new group at each `o` (or `g`) and returns a list of `(name, mesh)` pairs instead of one big mesh. Then the scene code picks a material by name:

```rust
fn material_for(name: &str) -> Material {
    let n = name.to_lowercase();
    if n.contains("vase") { /* glossy blue */ }
    else if n.contains("table") { /* wood brown */ }
    else if n.contains("backdrop") { /* matte gray */ }
    else { /* default */ }
}
```

(A fuller approach would read the `usemtl` names and the `.mtl` file, but that is not needed for this stage.)

### Q38. Lights aren't stored in .obj, so where do I add them?

**Answer:** In the Rust scene setup (`blender_scene()` in `main.rs`), the same way as earlier stages, with `scene.add_light(PointLight::new(position, color, intensity))`. A classic 3 light setup:
* **Key:** strongest, warm, high and to one side (casts the main shadows).
* **Fill:** weaker, cool, on the other side (lifts the dark side).
* **Top/back:** dim, from above (separates objects from the backdrop).

Positions are placed relative to the scene's bounding box so they work whatever size the model is.

### Q39. How do I place 3 cameras to frame the scene from different angles?

**Answer:** Aim every camera at the subject (the table and vase), and place each one along a different direction at a distance based on the subject's size:

```
target = center of the vase + table bounding box
dist   = 1.3 × diagonal length of that box
eye    = target + normalize(direction) × dist
```

Directions used: front (0, 0.3, 1), three quarter left (−0.8, 0.35, 0.7), high (0.5, 0.9, 0.7). The backdrop is left out of the framing box, otherwise it is so big that the vase looks tiny. Each camera renders to its own image: `scene_front.png`, `scene_left.png`, `scene_high.png`.

---

## Part 6: Debugging and performance

### Q40. My mesh renders black, or with dark speckles. What should I check first?

**Answer:**
1. **Normals:** are they unit length and pointing the right way? Color by normal (Q23) to see. A zero normal (from a degenerate triangle) gives black.
2. **Indices:** off by one when reading .obj (forgot to subtract 1) scrambles triangles or panics.
3. **Speckles = shadow acne:** shadow rays hitting the surface they start on. Make sure secondary rays start at t > ε or are nudged off the surface.
4. **Wrong transform:** the mesh might be huge or far away. Print `mesh.bounds()`.
5. **Lights inside or behind the backdrop** make everything shadowed.

### Q41. Smooth normals show dark notches near the shadow edge. What causes this?

**Answer:** This is the **shadow terminator problem**. The shading normal is interpolated (smooth), but the real geometry is still flat triangles. Near the dark side, the smooth normal says "facing the light," while the shadow ray, starting on a flat triangle that sits slightly inside the ideal curved surface, immediately hits a neighboring triangle and reports "in shadow." The result is blocky dark notches along the terminator. Fixes: use more triangles (smaller facets, smaller error), or offset shadow ray origins more. It is a known limitation of smooth shading on coarse meshes, not a bug in the intersection.

### Q42. Rendering is very slow. Why does linear search get slow, and what simple tricks help?

**Answer:** Every ray tests every triangle, so cost ≈ (number of rays) × (number of triangles). Each shadow ray also tests every triangle. 3 million rays × 6,000 triangles ≈ 18 billion triangle tests.

Simple fixes that keep the linear search:
* **Bounding box check:** test the ray against the mesh's box first (6 plane checks). Rays that miss the box skip all its triangles. Big win when the mesh covers a small part of the image.
* **Multithreading:** pixels are independent, so split rows across CPU cores with `std::thread::scope`. About ×(number of cores).
* **Early exit** in the triangle test (Q12), and stop shadow rays at the first hit.
* For testing, render smaller images or 1 ray per pixel.

The real fix is an acceleration structure (BVH), which turns the per ray cost from linear to roughly logarithmic in the triangle count. That is a later topic.

### Q43. How do I check that my normals face the right way?

**Answer:**
* **Visualize them:** temporarily return `0.5 * n + 0.5` as the pixel color. Normals facing the camera (+z) look bluish; up (+y) greenish; right (+x) reddish. A sudden color flip between neighbors means inconsistent winding.
* **Unit test:** for a sphere-like mesh centered at the origin, an outward normal satisfies n · p > 0 at hit point p.
* **Pyramid check:** a symmetric pyramid's averaged apex normal must be straight up (0, 1, 0). If it is not, some faces are wound the wrong way.
* **In Blender:** Viewport Overlays → Face Orientation shows outward faces blue and inward faces red before exporting.

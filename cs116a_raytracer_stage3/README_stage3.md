# CS116A Ray Tracer, Stage 3: Polygon Meshes and .obj Files

## Run it

```
cargo test --release                 # 54 tests (40 from Stage 2 + 14 new)
cargo run --release                  # renders everything below
cargo run --release -- hardcoded     # only the hardcoded meshes
cargo run --release -- teapot        # only the teapot
cargo run --release -- scene         # only your Blender scene (models/scene.obj)
```

| Image | What it shows |
|---|---|
| `mesh_hardcoded.png` | Pyramid (hard edges), the same sphere mesh with flat normals (red) and smooth interpolated normals (blue) |
| `mesh_teapot.png` | Utah teapot read from `models/teapot.obj` (3,644 vertices, 6,320 triangles) |
| `scene_front.png`, `scene_left.png`, `scene_high.png` | Your Blender scene from three camera angles |

## What is new

| File | Change |
|---|---|
| `src/mesh.rs` | **New.** `PolyMesh` stores `vertices`, `normals` and `triangles` with the indexed method. Each `Tri` holds 3 vertex indices and 3 normal indices, so one vertex can have several normals (hard edges). `triangle(i)` and `iter_triangles()` fetch a triangle's corners and normals. `hit_triangle()` is the lecture's Cramer's rule test that returns t, β, γ. The shading normal is the weighted average `α·na + β·nb + γ·nc` with α = 1 − β − γ. The mesh's `hit` does a linear search over every triangle and keeps the closest (after a quick bounding box check that skips rays that miss the whole mesh). Also has the hardcoded test meshes `pyramid()` and `low_poly_sphere()`. |
| `src/obj.rs` | **New.** Simplified .obj reader: `v`, `vn`, `f` (corner formats `v`, `v/vt`, `v//vn`, `v/vt/vn`, negative indices). `o` and `g` lines split the file into named objects so the vase, table and backdrop can get different materials. Faces with more than 3 corners are split into triangles; files without `vn` get smooth normals computed by averaging face normals. |
| `src/render.rs` | Rows are split across all CPU cores (pixels are independent), since meshes make each ray much more expensive. |
| `src/shape.rs` | `Shape` now also requires `Send + Sync` so the scene can be shared between threads. |
| `src/main.rs` | The three Stage 3 tests and the Blender scene with 3 lights and 3 cameras. Cameras aim at the table and vase automatically, so any model scale works. Materials are picked by object name (vase = glossy blue, table = wood brown, backdrop = matte light gray). |

Teapot model: Martin Newell's Utah teapot, from the common-3d-test-models collection (github.com/alecjacobson/common-3d-test-models).

## Making the scene in Blender (vase, table, backdrop)

Blender 4.x. Record your screen while you do this for the demo video.

### 1. Start clean
1. **File → New → General.**
2. Click the default cube, press **X → Delete**. (The default camera and light are not exported to .obj, so they do not matter.)

### 2. Backdrop (a photo studio "sweep")
1. **Add → Mesh → Plane.** Press **S 6 Enter** to make it 12 × 12.
2. Press **Tab** (Edit Mode), press **2** (edge select), click the **back edge** of the plane.
3. Press **E** then **Z 6 Enter**: this extrudes a wall straight up.
4. Click the **corner edge** where the floor meets the wall, press **Ctrl+B** (bevel), drag the mouse to round it, and **scroll the wheel** to about 8 segments. Click to confirm.
5. **Tab** back to Object Mode. Right click → **Shade Smooth** (smooth curve). Press **F2** and name it **Backdrop**.

### 3. Table
1. **Add → Mesh → Cube.** Scale the top: **S X 2 Enter**, **S Y 1 Enter**, **S Z 0.05 Enter**. Move it up: **G Z 1.5 Enter**.
2. **Add → Mesh → Cube** for a leg: **S 0.1 Enter**, **S Z 7.25 Enter**, **G Z 0.725 Enter** (now it stands on the floor and reaches the table top). Then press **Numpad 7** (top view) and **G** to slide it under one corner.
3. With the leg selected, **Shift+D** to duplicate it, move it to the next corner. Repeat for 4 legs.
4. Select the top and all 4 legs (Shift+click), press **Ctrl+J** (join). Press **F2**, name it **Table**. Leave it flat shaded (Right click → **Shade Flat**) so the edges stay sharp.

### 4. Vase
1. **Add → Mesh → Cylinder.** In the popup at the bottom left set **Vertices 32**. Scale **S 0.4 Enter**, **S Z 1.2 Enter**.
2. **Tab** into Edit Mode. Press **Ctrl+R**, hover over the cylinder's side, **scroll up to 6 cuts**, click twice.
3. Shape the profile: **Alt+click** a horizontal ring to select it, then **S** and move the mouse to make it wider or narrower. Make a round belly near the bottom, a thin neck and a slightly wider lip.
4. Open the top: press **3** (face select), click the **top face**, **X → Faces**.
5. **Tab** to Object Mode, Right click → **Shade Smooth**. Move it onto the table top: **G Z 2.03 Enter** (table top surface is at z = 1.55, the vase is 0.96 tall). Press **F2**, name it **Vase**.

### 5. Apply transforms
Press **A** (select all), then **Ctrl+A → All Transforms**. This bakes the scaling into the vertices so the export matches what you see.

### 6. Export
1. **File → Export → Wavefront (.obj).**
2. Set these options:
   * **Forward Axis: −Z**, **Up Axis: Y** (the defaults; they match the ray tracer's y up)
   * Geometry: **Apply Modifiers ✓**, **Normals ✓**, **Triangulated Mesh ✓**, **UV Coordinates ✗**
   * Grouping: **Object Groups ✓** (writes the object names)
   * Materials: **Export ✗**
3. Save it as **`models/scene.obj`** inside this project folder.
4. Run `cargo run --release -- scene`. The terminal lists each object with its triangle count.

Keep the whole scene under about 5,000 triangles: the hit test is a linear search, so render time grows with the triangle count.

### 7. Lights and cameras
.obj files do not carry lights or cameras, so they are set in `blender_scene()` in `src/main.rs`:
* 3 point lights: a warm key light (front left, high), a cool fill light (right) and a dim top light.
* 3 cameras: `scene_front.png`, `scene_left.png` (three quarter view from the left) and `scene_high.png` (from above). Change the direction vectors in `cams` to move them.

If an object comes out with the wrong color, check its name in the terminal output: names containing "vase", "table" or "backdrop" pick the materials in `material_for()`.

## Things worth pointing out in the demo
* **Indexed storage:** the pyramid has 5 vertices, but the apex is used by 4 triangles that each have a different normal, which makes the hard edges.
* **Flat vs smooth:** the red and blue spheres are the same triangles. Only the normals differ; the blue one interpolates vertex normals with barycentric weights. Its silhouette is still faceted because interpolation changes shading, not shape.
* **Shadow terminator:** on coarse smooth meshes, shadow rays can clip neighboring flat triangles near the dark side, which shows up as small dark notches. More triangles make it smaller.

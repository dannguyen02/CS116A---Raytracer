# CS116A Ray Tracer, Stage 4: Basic Texture Mapping (Option 1, Earth)

## Before you run
Download **earth-map.jpg** from the assignment on Canvas and put it in the `textures` folder:

```
cs116a_raytracer_stage4/
└── textures/
    ├── earth-map.jpg      ← from Canvas (NASA Blue Marble, public domain)
    └── uv_test_grid.png   ← numbered test grid (included)
```

## Run it
```
cargo test --release              # 61 tests (Stage 3's 54 + 7 new texture tests)
cargo run --release               # renders test_grid.png and earth.png
cargo run --release -- grid       # only the test grid
cargo run --release -- earth      # only the Earth
```

| Image | What it shows |
|---|---|
| `test_grid.png` | The numbered grid on three spheres turned −90°, 0°, +90°. Letters read normally (not mirrored), row 1 is at the top (north), A to H runs left to right. |
| `earth.png` | Final image: the Earth map on a sphere with a 23.4° tilt, lit by one sun light, against a starfield of 450 small glowing spheres on black. |

## How the texture mapping works

1. **Hit point to local space.** `Shape::hit` (`src/shape.rs`) already moves the ray into the sphere's local space, where it is a unit sphere at the origin. The local hit point p is passed to `local_uv`, so the picture turns and tilts with the sphere's transform.
2. **Point to spherical angles to (u, v)** (`sphere_uv` in `src/texture.rs`):
   * α = atan2(x, z), the angle around the y axis (longitude), from −π to π
   * θ = acos(y), the angle down from the north pole (latitude), from 0 to π
   * u = α / 2π + 0.5 and v = θ / π, both from 0 to 1
   * The front of the sphere (+z) gets u = 0.5, the middle of the map. Moving right increases u, so the map is not mirrored. v = 0 is the north pole, which matches the image's top row, so north is up.
3. **(u, v) to a pixel** (`Texture::sample`): column = u × width, row = v × height. It blends the 4 nearest pixels (bilinear) so close-ups are smooth. u wraps around, since the map's left and right edges meet at the back of the sphere.
4. **Pixel as the diffuse color** (`Material::diffuse_at`, `shade_pixel` in `src/material.rs`): the texture color replaces kd in the Blinn Phong shader. The material's own diffuse is white so the map's colors show as they are; the specular highlight stays as before.
5. **Gamma:** image files store gamma encoded colors, so `Texture::load` converts them to linear light (power 2.2). The renderer converts back when saving, so the Earth's colors come out the same as the picture.

## What changed from Stage 3

| File | Change |
|---|---|
| `src/texture.rs` | **New.** `Texture` (load PNG/JPEG, nearest and bilinear lookup) and `sphere_uv`, plus 7 tests. |
| `src/shape.rs` | `HitRecord` has a `uv` field; the `Shape` trait has `local_uv` (default (0, 0)). |
| `src/sphere.rs` | `local_uv` returns `sphere_uv(point)`. |
| `src/material.rs` | `Material` has `texture` (which texture to use) and `emission` (self glow for the stars). `diffuse_at` picks the texture color. |
| `src/scene.rs` | `Scene` stores `textures`; `add_texture` returns an id. |
| `src/main.rs` | The grid test and the Earth with starfield. |
| `Cargo.toml` | `image` crate now also reads JPEG. |


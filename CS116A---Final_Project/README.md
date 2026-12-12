# Gemstones: modeling and rendering cut stones with refraction

CS 116A Final Project, Dan Nguyen.

Video links: [Final Project 5 minutes demonstration](https://drive.google.com/file/d/1Ny2W3S-3X7U-80M6ktZ9GJXdc594NFdi/view?usp=drive_link)

![hero](images/hero.png)

A sapphire, a diamond and an emerald, each a 57 facet round brilliant built in code, rendered by my course ray tracer extended with refraction, Fresnel reflection, total internal reflection, Beer Lambert absorption and dispersion.


## Build and run from a clean clone

```
cargo build --release
cargo test --release
cargo run --release              # renders every image into images/
cargo run --release -- hero      # just one set: hero, pair, bug, fire, measure
```

Needs only Rust (stable). Crates: `glam` (math) and `image` (PNG writing). No external assets: the stones and the studio are generated in code.

## Where the technique lives

| File | What it does |
|---|---|
| `src/gem.rs` | Builds the round brilliant mesh from Tolkowsky proportions (table 53 %, crown 34.5°, pavilion 40.75°): 57 facets, 112 triangles, flat normals, winding fixed to point outward |
| `src/optics.rs` | `reflect`, `refract` (Snell's law, returns `None` on total internal reflection), `schlick` (Fresnel), `beer_lambert`, `critical_angle_deg` |
| `src/render.rs` | Recursive `trace` and `shade_gem`: splits each ray into reflected and refracted rays weighted by Fresnel, handles TIR, applies absorption over the distance travelled inside the stone, splits R, G, B with different refraction indices for dispersion; jittered supersampling; counters for the measurement |
| `src/shape.rs` | `HitRecord.front_face`: tells whether a ray is entering or leaving the stone |
| `src/material.rs` | `Dielectric { ior, absorption, dispersion }` and `Material::gem` |
| `src/scene.rs` | `transmittance`: shadows through a gem are tinted by its color instead of fully black |
| `src/main.rs` | Studio scene, three stones, and every experiment below |

Key formulas:

* Snell: n₁ sin θ₁ = n₂ sin θ₂; TIR when sin θ₂ would exceed 1, i.e. θ₁ above the critical angle asin(n₂ / n₁) (24.4° for diamond)
* Schlick: R(θ) = R₀ + (1 − R₀)(1 − cos θ)⁵, with R₀ = ((n₁ − n₂)/(n₁ + n₂))²
* Beer Lambert: T = e^(−σ d), σ per color channel, d = distance travelled inside

| Stone | n | σ (R, G, B) | dispersion |
|---|---|---|---|
| Diamond | 2.42 | 0.01, 0.01, 0.02 | 0.022 |
| Sapphire | 1.77 | 2.6, 1.5, 0.12 | 0.006 |
| Emerald | 1.57 | 1.9, 0.15, 1.2 | 0.005 |

## Results

**Before and after** (same camera): the base Stage 4 renderer with opaque Blinn Phong stones vs. the gem material.

| Before | After |
|---|---|
| ![](images/before_opaque.png) | ![](images/after_gems.png) |

**Dispersion off / on:** the colored "fire" in the diamond appears only when blue bends more than red.

| Off | On |
|---|---|
| ![](images/fire_off.png) | ![](images/fire_on.png) |

**Known bug and fix:** with `epsilon = 0` a new ray starts exactly on the facet it leaves, floating point error makes it hit that same facet again, and the stone fills with speckle noise. Offsetting the reflected ray origin by +n·ε and the refracted ray by −n·ε (ε = 1e-4) fixes it.

| Bug (ε = 0) | Fixed (ε = 1e-4) |
|---|---|
| ![](images/bug_no_epsilon.png) | ![](images/bug_fixed_epsilon.png) |

## Measurement: recursion depth vs. time and trapped light

Conditions: 640×360, 4 samples per pixel (2×2 jittered), 3 stones × 112 triangles, 2 CPU threads, release build. Output also in `images/depth_measurement.csv`.

| max depth | time (s) | % of inside hits that are TIR | rays cut by depth limit |
|---|---|---|---|
| 2 | 1.9 | 74.3 % | 583,804 |
| 4 | 2.8 | 66.9 % | 609,077 |
| 8 | 4.8 | 63.9 % | 716,607 |
| 16 | 10.2 | 64.6 % | 729,477 |

![depth 2, 4, 8, 16](images/depth_02.png)

What it shows: about two thirds of the times a ray hits a facet from inside, it is totally internally reflected, so light bounces around a lot before it escapes. At depth 2 the stones are nearly black because those trapped rays are cut off. Depth 8 and 16 look the same while 16 costs over twice the time, so depth 8 to 12 is enough (the final images use 12). The number of cut rays keeps rising with depth because each hit can branch into a reflected and a refracted ray, so the tree grows even though the extra rays carry very little light. Times will differ on other machines.

## Limitations

* Dispersion uses three wavelengths (R, G, B), so the fire looks banded rather than a smooth rainbow.
* Light reaches the floor through a stone only as a tinted shadow; there are no real caustics (that needs photon mapping or path tracing).
* Facets are perfectly flat and sharp; no polish or girdle bruting detail.

## References

* T. Whitted, "An Improved Illumination Model for Shaded Display," *Communications of the ACM* 23(6), 1980.
* C. Schlick, "An Inexpensive BRDF Model for Physically based Rendering," *Computer Graphics Forum* 13(3), 1994.
* S. Guy and C. Soler, "Graphics Gems Revisited: Fast and Physically Based Rendering of Gemstones," *ACM Transactions on Graphics* 23(3), 2004.
* S. Marschner and P. Shirley, *Fundamentals of Computer Graphics*, 4th ed., ch. 13.
* M. Tolkowsky, *Diamond Design*, 1919.
* Base ray tracer: my CS 116A Stages 1 to 4 (camera, film, shapes, PolyMesh, OBJ reader, textures).

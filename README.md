# CS 116A Ray Tracer

Dan Nguyen · CS 116A Computer Graphics, Fall 2026 · Instructor: Kevin M. Smith

A ray tracer written in Rust over the semester, one folder per stage. Each stage builds on the one before it, and the final project extends Stage 4.

![Final project hero image](CS116A---Final_Project/images/hero.png)

## Final Project: Gemstones

Faceted gemstones (a diamond, a sapphire and an emerald) built as flat facet meshes and rendered with refraction, Fresnel reflection, total internal reflection, Beer Lambert absorption and dispersion.

* Code and full write up: [CS116A---Final_Project/README.md](CS116A---Final_Project/README.md)
* Poster: [CS116A---Final_Project/CS116_Poster](CS116A---Final_Project/CS116A_Poster.png)
* Video: [Demonstration Video](https://drive.google.com/file/d/1Ny2W3S-3X7U-80M6ktZ9GJXdc594NFdi/view)

Build and run:

```
git clone https://github.com/dannguyen02/CS116A---Raytracer.git
cd CS116A---Raytracer/CS116A---Final_Project
cargo test --release
cargo run --release
```

Images are written to `CS116A---Final_Project/images/`.

## Stages

| Folder | Stage | What it adds |
|---|---|---|
| [cs116a_raytracer_stage1](cs116a_raytracer_stage1) | Stage 1 | Camera, film, ray and sphere intersection, first render |
| [cs116a_raytracer_stage2](cs116a_raytracer_stage2) | Stage 2 | Lights, shading and shadows |
| [cs116a_raytracer_stage3](cs116a_raytracer_stage3) | Stage 3 | PolyMesh, ray and triangle intersection, OBJ file reader |
| [cs116a_raytracer_stage4](cs116a_raytracer_stage4) | Stage 4 | UV texture mapping (test grid and Earth) |
| [CS116A---Final_Project](CS116A---Final_Project) | Final project | Gemstones: refraction, Fresnel, TIR, absorption, dispersion |

Every stage is its own Cargo project. To run one, go into its folder and run `cargo run --release`.

## Requirements

Rust (stable) with Cargo. The only crates used are `glam` for vector math and `image` for reading and writing image files.

## Notes

* Build folders (`target/`) and video files are not committed. Videos are uploaded to Canvas and linked above.
* Assets: `cs116a_raytracer_stage3/models/teapot.obj` is the classic Utah teapot model; `cs116a_raytracer_stage4/textures/earth-map.jpg` is the Earth texture from the course Canvas page.

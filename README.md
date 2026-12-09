# Umbra

A CPU ray tracer written from scratch in Rust. It renders triangle meshes, textured planets and physically based atmospheres, and writes the results as PNGs.

![Earth from orbit, with the atmosphere visible as a thin blue rim](img/earth-1.png)

## Gallery

### Earth

| | |
|---|---|
| ![Low orbit over East Africa with the Moon in the distance](img/earth-4.png) | ![Sunset seen from 10 km above the surface](img/sunset.png) |
| Low orbit, wide lens, with the Moon | Sunset from 10 km altitude |
| ![Earth as a crescent from the night side](img/earth-3.png) | ![The sun's surface from close orbit](img/sun-orbit.png) |
| Night side | The sun, stopped down so its surface texture shows |

### Mars

| | |
|---|---|
| ![Mars from orbit](img/mars-orbit.png) | ![Sunrise on Mars, with a blue glow around the sun](img/mars-sunrise.png) |
| From orbit | Sunrise: dust scatters blue light forward, so the glow around the sun is blue |

### Meshes

| | |
|---|---|
| ![Race car model on a reflective gold floor, three-quarter view](img/camera-3.png) | ![Race car model, side view](img/camera-4.png) |
| SR17 car model, carbon fibre material | Side view |

More renders are in [`img/`](img).

## Features

- **Shapes**: spheres, infinite planes and triangle meshes loaded from Wavefront OBJ.
- **BVH**: each mesh builds a bounding volume hierarchy (median split on the longest axis), tested against brute force in the unit tests.
- **Shading**: Blinn-Phong with hard shadows, recursive mirror reflections (depth 3) and emissive materials.
- **Textures**: equirectangular image maps for planet surfaces and the star background.
- **Atmospheres**: single-scattering Rayleigh and Mie, ray marched through a spherical shell. Presets for Earth and Mars.
- **Post-processing**: bloom on the raw radiance, then exposure tone mapping.
- **Transforms**: position, quaternion rotation and scale on every object, including non-uniform scale.
- **Parallel**: scanlines are rendered across all cores with rayon.

The planet scenes are built at true scale in kilometres: Earth has a radius of 6,371 km and the sun sits 149.6 million km away.

## Running

You need a recent Rust toolchain (the crate uses the 2024 edition).

```sh
cargo run --release
```

Run it from the repository root, because asset paths are relative. It renders all three scenes (car, Earth, Mars) and writes the PNGs to `img/`, overwriting the ones there.

To run the tests:

```sh
cargo test --release
```

## Building a scene

Scenes are plain Rust functions in [`src/main.rs`](src/main.rs). A minimal one looks like this:

```rust
let mut scene = Scene::new(
    RGBA::new(0.03, 0.03, 0.04, 1.0),               // ambient light
    Texture::image("assets/stars_milky_way_4k.png"), // background
);
scene.exposure = Some(1.0);
scene.add_light(Light::new(sun_pos, RGBA::new(1.0, 1.0, 1.0, 1.0)));

scene.add(Sphere::new(
    Vec3::ZERO,
    6371.0,
    Material::matte(Texture::image("assets/earth_daymap_4k.png")),
    Some(Atmosphere::earth_like()),
));

let mut camera = Camera::new(1920, 1080, 35.0, eye, target, Vec3::Y);
camera.render(&scene);
camera.save_png("./img/earth.png");
```

## Layout

| Path | Contents |
|---|---|
| `src/camera.rs` | Camera, ray generation, shading, the trace loop, bloom and tone mapping |
| `src/atmosphere.rs` | Rayleigh and Mie scattering |
| `src/mesh.rs` | OBJ loader, triangle intersection and the BVH |
| `src/shape.rs` | The `Shape` trait, spheres and planes |
| `src/material.rs`, `src/texture.rs` | Materials and texture sampling |
| `src/transform.rs`, `src/ray.rs` | Object transforms and rays |
| `src/scene.rs`, `src/light.rs` | Scene container and point lights |
| `assets/` | Models and texture maps |
| `docs/` | Write-ups of the maths |

## Write-ups

- [Single-scattering atmospheric rendering](docs/atmosphere.pdf): the formulas behind the atmosphere.
- [Sun glare and horizon placement](docs/bloom-and-horizon.pdf): the bloom pass and the sunrise and sunset camera angles.

## Credits

Planet and star textures are from [Solar System Scope](https://www.solarsystemscope.com/textures/), licensed CC BY 4.0. See [`assets/TEXTURES.md`](assets/TEXTURES.md) for the details of each map.

Written by Connor Petri for CS-116A.

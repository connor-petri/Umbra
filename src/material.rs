// light.rs
// Author: Connor Petri
// CS-116A

use glam::Vec3;
use crate::texture::Texture;
use crate::camera::RGBA;

#[derive(Clone)]
pub struct Material {
    pub k_d:                Texture,
    pub k_e:                Texture, // Emissive texture
    pub k_s:                RGBA,
    pub k_m:                RGBA,
    pub k_t:                RGBA,
    pub emission_strength:  f32,
    pub p:                  f32,
    pub ior:                f32,
}

impl Material {
    pub fn new(k_d: impl Into<Texture>, k_s: RGBA, k_m: RGBA, p: f32) -> Self {
        Self {
            k_d: k_d.into(),
            k_e: Texture::Solid(RGBA::new(0.0, 0.0, 0.0, 0.0)),
            k_s,
            k_m,
            k_t: RGBA::new(0.0, 0.0, 0.0, 1.0),
            emission_strength: 0.0,
            p,
            ior: 1.0,
        }
    }

    pub fn matte(k_d: impl Into<Texture>) -> Self {
        Self::new(k_d, RGBA::new(0.0, 0.0, 0.0, 1.0), RGBA::new(0.0, 0.0, 0.0, 1.0), 1.0)
    }

    pub fn plastic(k_d: impl Into<Texture>) -> Self {
        Self::new(k_d, RGBA::new(0.5, 0.5, 0.5, 1.0), RGBA::new(0.05, 0.05, 0.05, 1.0), 32.0)
    }

    pub fn polished(k_d: impl Into<Texture>) -> Self {
        Self::new(k_d, RGBA::new(0.9, 0.9, 0.9, 1.0), RGBA::new(0.1, 0.1, 0.1, 1.0), 256.0)
    }

    pub fn mirror(k_d: impl Into<Texture>, k_m: RGBA) -> Self {
        Self::new(k_d, RGBA::new(0.9, 0.9, 0.9, 1.0), k_m, 256.0)
    }

    pub fn with_emission(mut self, k_e: impl Into<Texture>, strength: f32) -> Self {
        self.k_e = k_e.into();
        self.emission_strength = strength;
        self
    }

    pub fn is_emissive(&self) -> bool {
        self.emission_strength > 0.0
    }

    pub fn carbon_fiber() -> Self {
        Self::new(RGBA::new(0.03, 0.03, 0.035, 1.0),
                  RGBA::new(0.85, 0.85, 0.85, 1.0),
                  RGBA::new(0.2, 0.2, 0.22, 1.0),
                  96.0)
    }

    pub fn ceramic() -> Self {
        Self::new(RGBA::new(0.85, 0.82, 0.75, 1.0),
                  RGBA::new(0.8, 0.8, 0.8, 1.0),
                  RGBA::new(0.08, 0.08, 0.08, 1.0),
                  128.0)
    }
}
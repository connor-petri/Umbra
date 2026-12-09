// atmosphere.rs
// Author: Connor Petri
// CS-116A

use glam::Vec3;
use std::f32::consts::PI;
use crate::light::Light;
use crate::ray::Ray;


#[derive(Debug, Clone)]
pub struct Atmosphere {
    pub height:         f32,    // Atmosphere height from the planet's surface
    pub h_rayleigh:     f32,    // Rayleigh scattering height
    pub h_mie:          f32,    // Mie scattering height
    pub beta_r:         Vec3,   // Rayleigh scattering coefficient
    pub beta_m:         Vec3,   // Mie scattering coefficient
    pub beta_m_ext:     Vec3,   // Mie extinction coefficient
    pub g:              Vec3,   // Mie scattering asymmetry factor, per colour channel
    pub light_scale:    f32,    // Light scale factor
    pub view_samples:   u32,    // Number of view samples
    pub light_samples:  u32     // Number of light samples
}

impl Atmosphere {
    pub fn earth_like() -> Self {
        let beta_m = Vec3::splat(21e-3);
        Self {
            height:         100.0,
            h_rayleigh:     8.0,
            h_mie:          1.2,
            beta_r:         Vec3::new(5.8e-3, 13.5e-3, 33.1e-3),
            beta_m,
            beta_m_ext:     beta_m * 1.1,
            g:              Vec3::splat(0.76),
            light_scale:    20.0,
            view_samples:   16,
            light_samples:  8,
        }
    }

    /// Mars: a thin carbon dioxide atmosphere carrying suspended dust.
    pub fn martian() -> Self {
        let beta_m_ext = Vec3::splat(18e-3);
        // Fraction of intercepted light the dust scatters instead of
        // absorbing, for red, green and blue.
        let albedo = Vec3::new(0.96, 0.80, 0.55);
        Self {
            height:         100.0,
            h_rayleigh:     11.1,
            h_mie:          11.1,   // dust is mixed through the whole column
            beta_r:         Vec3::new(1.2e-4, 2.7e-4, 6.6e-4),
            beta_m:         beta_m_ext * albedo,
            beta_m_ext,
            g:              Vec3::new(0.70, 0.76, 0.82),
            light_scale:    4.5,
            view_samples:   16,
            light_samples:  8,
        }
    }

    // Density function for Rayleigh and Mie scattering
    fn densities(&self, h: f32) -> (f32, f32) {
        ((-h / self.h_rayleigh).exp(), (-h / self.h_mie).exp())
    }

    pub fn march(&self, ray: &Ray, t_hit: f32, center: Vec3, r_planet: f32,
                 lights: &[Light]) -> (Vec3, Vec3) {
        let r_atmos = r_planet + self.height;
        let o = ray.origin();
        let d = ray.direction();

        // Portion of the ray inside the shell, clamped to start no earlier
        // than the camera and end no later than the hit.
        let Some((t0, t1)) = sphere_roots(center, r_atmos, o, d) else {
            return (Vec3::ZERO, Vec3::ONE);
        };
        let t_a = t0.max(0.0);
        let t_b = t1.min(t_hit);
        if t_b <= t_a {
            return (Vec3::ZERO, Vec3::ONE);
        }

        let n = self.view_samples.max(1);
        let m = self.light_samples.max(1);
        let dt = (t_b - t_a) / n as f32;

        // Optical depth accumulated from the camera to the current sample.
        let mut tau_cam_r = 0.0_f32;
        let mut tau_cam_m = 0.0_f32;
        // Running scatter sums
        let mut sum_r = Vec3::ZERO;
        let mut sum_m = Vec3::ZERO;

        for i in 0..n {
            let p = o + d * (t_a + (i as f32 + 0.5) * dt);
            let (rho_r, rho_m) = self.densities((p - center).length() - r_planet);
            let d_r = rho_r * dt;
            let d_m = rho_m * dt;
            tau_cam_r += d_r;
            tau_cam_m += d_m;

            for light in lights {
                let s = (light.position - p).normalize();
                let mu = d.dot(s);

                // p is above the surface, so if the light ray meets the planet both roots are positive and p is in the planet's shadow.
                if let Some((s0, _)) = sphere_roots(center, r_planet, p, s) {
                    if s0 > 0.0 {
                        continue;
                    }
                }

                // p is inside the shell, so the far root is where the light ray leaves the atmosphere.
                let Some((_, t_exit)) = sphere_roots(center, r_atmos, p, s) else {
                    continue;
                };
                let dl = t_exit / m as f32;

                // Optical depth from the top of the atmosphere down to p.
                let mut tau_sun_r = 0.0;
                let mut tau_sun_m = 0.0;
                for j in 0..m {
                    let q = p + s * ((j as f32 + 0.5) * dl);
                    let (qr, qm) = self.densities((q - center).length() - r_planet);
                    tau_sun_r += qr * dl;
                    tau_sun_m += qm * dl;
                }

                // Attenuation over sun -> p -> camera, eq. (4) applied to the
                // concatenated path.
                let tau = self.beta_r * (tau_cam_r + tau_sun_r)
                        + self.beta_m_ext * (tau_cam_m + tau_sun_m);
                let a = (-tau).exp();

                let tint = Vec3::new(light.intensity.r, light.intensity.g, light.intensity.b)
                         * self.light_scale;

                sum_r += a * tint * (d_r * phase_rayleigh(mu));
                let phase_m = Vec3::new(phase_mie(mu, self.g.x),
                                        phase_mie(mu, self.g.y),
                                        phase_mie(mu, self.g.z));
                sum_m += a * tint * phase_m * d_m;
            }
        }

        let l_in = self.beta_r * sum_r + self.beta_m * sum_m;
        let t_view = (-(self.beta_r * tau_cam_r + self.beta_m_ext * tau_cam_m)).exp();
        (l_in, t_view)
    }
}

// Helper functions for sphere intersections and phase functions
fn sphere_roots(center: Vec3, r: f32, o: Vec3, d: Vec3) -> Option<(f32, f32)> {
    let m = o - center;
    let b = m.dot(d);
    let perp = m - d * b;
    let disc = r * r - perp.dot(perp);
    if disc < 0.0 {
        return None;
    }
    let s = disc.sqrt();
    Some((-b - s, -b + s))
}

// Rayleigh phase function
fn phase_rayleigh(mu: f32) -> f32 {
    3.0 / (16.0 * PI) * (1.0 + mu * mu)
}

// Henyey-Greenstein phase function for Mie scattering
fn phase_mie(mu: f32, g: f32) -> f32 {
    let g2 = g * g;
    (1.0 - g2) / (4.0 * PI * (1.0 + g2 - 2.0 * g * mu).powf(1.5))
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::RGBA;

    const R_EARTH: f32 = 6371.0;

    fn earth() -> Atmosphere { Atmosphere::earth_like() }
    fn sun_at(pos: Vec3) -> Vec<Light> {
        vec![Light::new(pos, RGBA::new(1.0, 1.0, 1.0, 1.0))]
    }
    /// Grazing ray `altitude` km above the surface, starting well outside.
    fn limb_ray(altitude: f32) -> Ray {
        Ray::new(Vec3::new(0.0, R_EARTH + altitude, -30_000.0), Vec3::Z)
    }

    #[test]
    fn sphere_roots_both_sides() {
        let (t0, t1) = sphere_roots(Vec3::ZERO, 2.0, Vec3::new(0.0, 0.0, -10.0), Vec3::Z).unwrap();
        assert!((t0 - 8.0).abs() < 1e-5);
        assert!((t1 - 12.0).abs() < 1e-5);
        assert!(sphere_roots(Vec3::ZERO, 2.0, Vec3::new(0.0, 5.0, -10.0), Vec3::Z).is_none());
    }

    #[test]
    fn sphere_roots_stay_sharp_at_planetary_scale() {
        // A ray 1 km above the surface from 30,000 km out must still hit the
        // planet-plus-one-km shell and clear the planet itself.
        let ray = limb_ray(1.0);
        assert!(sphere_roots(Vec3::ZERO, R_EARTH + 1.5, ray.origin(), ray.direction()).is_some());
        assert!(sphere_roots(Vec3::ZERO, R_EARTH + 0.5, ray.origin(), ray.direction()).is_none());
    }

    #[test]
    fn ray_that_misses_the_shell_is_untouched() {
        let ray = limb_ray(500.0);
        let (l_in, t) = earth().march(&ray, f32::INFINITY, Vec3::ZERO, R_EARTH,
                                      &sun_at(Vec3::new(0.0, 1.0e8, 0.0)));
        assert_eq!(l_in, Vec3::ZERO);
        assert_eq!(t, Vec3::ONE);
    }

    #[test]
    fn limb_under_a_high_sun_is_blue_and_dims_the_background() {
        // Sun straight above the grazing point and a thin column, so the
        // in-scatter is dominated by Rayleigh's lambda^-4 preference for blue.
        // Lower down the column saturates in blue first and goes pale.
        let (l_in, t) = earth().march(&limb_ray(32.0), f32::INFINITY, Vec3::ZERO, R_EARTH,
                                      &sun_at(Vec3::new(0.0, 1.0e8, 0.0)));
        assert!(l_in.z > l_in.y && l_in.y > l_in.x, "expected blue > green > red, got {l_in}");
        assert!(t.x < 1.0 && t.y < t.x && t.z < t.y, "expected T to drop fastest in blue, got {t}");
    }

    #[test]
    fn limb_on_the_terminator_is_reddened() {
        // Sun off to +X while the ray lies in the x = 0 plane: every sample is
        // lit by sunlight that crossed a long, low path, which strips the blue.
        let (l_in, _) = earth().march(&limb_ray(10.0), f32::INFINITY, Vec3::ZERO, R_EARTH,
                                      &sun_at(Vec3::new(1.0e8, 0.0, 0.0)));
        assert!(l_in.x > l_in.z, "expected red > blue at the terminator, got {l_in}");
    }

    #[test]
    fn night_side_scatters_nothing() {
        // Sun behind the planet relative to the ray: all samples are shadowed.
        let ray = Ray::new(Vec3::new(-(R_EARTH + 10.0), 0.0, -150.0), Vec3::Z);
        let (l_in, t) = earth().march(&ray, 300.0, Vec3::ZERO, R_EARTH,
                                      &sun_at(Vec3::new(1.0e8, 0.0, 0.0)));
        assert_eq!(l_in, Vec3::ZERO);
        assert!(t.z < 1.0, "the air still attenuates, got {t}");
    }

    #[test]
    fn hit_distance_clips_the_march() {
        // Same ray, but a surface before the shell entrance: nothing to march.
        let (l_in, t) = earth().march(&limb_ray(10.0), 1.0, Vec3::ZERO, R_EARTH,
                                      &sun_at(Vec3::new(0.0, 1.0e8, 0.0)));
        assert_eq!(l_in, Vec3::ZERO);
        assert_eq!(t, Vec3::ONE);
    }
}

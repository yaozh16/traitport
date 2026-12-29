//! Precess a family of inclined circular orbits around a common axis.
use std::f32::consts::TAU;
use swarm_api::{Motion, MotionModule};

struct Orbit {
    longitude: f32,
    inclination: f32,
}

impl Motion for Orbit {
    fn create(u: f32, v: f32) -> Self {
        Self {
            longitude: u * TAU,
            inclination: v * TAU,
        }
    }

    fn position(&self, phase: f32, xy: &mut [f32]) {
        // Project a ring rotated around its vertical axis.
        let (y, x) = (self.longitude + phase).sin_cos();
        let (tilt, width) = (self.inclination + phase * 0.25).sin_cos();
        xy[0] = 0.95 * x * width;
        xy[1] = 0.88 * y + 0.32 * x * tilt;
    }
}

traitport::export!(MotionModule => Orbit);

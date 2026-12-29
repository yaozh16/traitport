//! Rotate three winding arms around a dense galactic core.
use std::f32::consts::TAU;
use swarm_api::{Motion, MotionModule};

struct Spiral {
    radius: f32,
    angle: f32,
}

impl Motion for Spiral {
    fn create(u: f32, v: f32) -> Self {
        let arm = (v * 3.).floor();
        let spread = (v * 3.).fract() - 0.5;
        Self {
            radius: 0.045 + 0.9 * u,
            angle: arm * TAU / 3. + 5.4 * u + spread.powi(3) * 4.8,
        }
    }

    fn position(&self, phase: f32, xy: &mut [f32]) {
        let (sin, cos) = (self.angle - phase).sin_cos();
        xy[0] = self.radius * cos;
        xy[1] = self.radius * sin;
    }
}

traitport::export!(MotionModule => Spiral);

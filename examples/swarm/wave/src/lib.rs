//! Superimpose two traveling waves on a bundle of strands.
use std::f32::consts::TAU;
use swarm_api::{Motion, MotionModule};

struct Wave {
    x: f32,
    offset: f32,
}

impl Motion for Wave {
    fn create(u: f32, v: f32) -> Self {
        Self {
            x: u * 2. - 1.,
            offset: v - 0.5,
        }
    }

    fn position(&self, phase: f32, xy: &mut [f32]) {
        let angle = self.x * TAU;
        xy[0] = 0.97 * self.x;
        xy[1] = 0.51 * (angle - phase + self.offset * 2.7).sin()
            + 0.27 * (angle * 1.5 + phase).cos()
            + self.offset * 0.31;
    }
}

traitport::export!(MotionModule => Wave);

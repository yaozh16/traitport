//! Offset concentric polar curves to form a breathing rosette.
use std::f32::consts::TAU;
use swarm_api::{Motion, MotionModule};

struct Bloom {
    angle: f32,
    ring: f32,
}

impl Motion for Bloom {
    fn create(u: f32, v: f32) -> Self {
        Self {
            angle: TAU * u,
            ring: v,
        }
    }

    fn position(&self, phase: f32, xy: &mut [f32]) {
        let petal = (6. * self.angle + 3. * self.ring + phase).cos();
        let radius = 0.30 + self.ring * 0.39 + petal * 0.21 + phase.sin() * 0.07;
        let (sin, cos) = self.angle.sin_cos();
        xy[0] = radius * cos;
        xy[1] = radius * sin;
    }
}

traitport::export!(MotionModule => Bloom);

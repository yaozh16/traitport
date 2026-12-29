//! A particle gets two initial coordinates and samples its path on a repeating clock.
#[traitport::interface(id = "example.motion", version = 1)]
pub trait Motion {
    /// The host distributes both seeds over [0, 1).
    fn create(u: f32, v: f32) -> Self;

    /// Write x and y in [-1, 1] for the supplied phase in radians.
    fn position(&self, phase: f32, xy: &mut [f32]);
}

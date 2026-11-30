use samples_api::{Calibration, CalibrationModule};

struct OffsetCalibration {
    offset: u64,
}

impl Calibration for OffsetCalibration {
    fn create(offset: u64) -> Self {
        Self { offset }
    }

    fn apply(&self, readings: &mut [u64]) {
        for reading in readings {
            *reading = reading.saturating_add(self.offset);
        }
    }
}

traitport::export!(CalibrationModule => OffsetCalibration);

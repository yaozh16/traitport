//! Decode packed fields, call the lookup stage and scale the result.
pub struct State {
    extent_offset: u64,
    index_offset: u64,
    minimum: u64,
}

impl State {
    pub fn new(seed: u64) -> Self {
        Self {
            extent_offset: 120 + (seed & 31),
            index_offset: 65 + ((seed >> 2) & 15),
            minimum: 180 + (seed & 63),
        }
    }

    #[inline]
    pub fn call(&self, input: u64, lookup: impl FnOnce(u64) -> u64) -> u64 {
        let units = 1 + (input & 0x3ff);
        let length = 1 + ((input >> 10) & 0x3f);
        let width = 1 + ((input >> 16) & 0x3f);
        let height = 1 + ((input >> 22) & 0x3f);
        let index = (input >> 28) & 7;
        let scale_flag = input & (1 << 31) != 0;
        let scale = units.max((length * width * height).div_ceil(500));
        let extent_adjustment = if length + width + height > 130 {
            self.extent_offset
        } else {
            0
        };
        let index_adjustment = if index >= 6 { self.index_offset } else { 0 };
        let table_value = lookup(index);
        let base = (table_value * scale).max(self.minimum);
        let flag_adjustment = if scale_flag { base.div_ceil(4) } else { 0 };
        base + flag_adjustment + index_adjustment + extent_adjustment
    }
}

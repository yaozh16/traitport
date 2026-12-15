use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn create() -> Self {
        Self::default()
    }
    fn scan(&self, seed: u64, mut visitor: traitport::ByteVisitor<'_>) -> usize {
        if !visitor.visit(&[]) {
            return 0;
        }
        for j in 0..64 {
            let row = seed.wrapping_add(j).to_le_bytes();
            if !visitor.visit(&row) {
                return j as usize + 1;
            }
        }
        64
    }
}
traitport::export!(api::OperationModule => Service);

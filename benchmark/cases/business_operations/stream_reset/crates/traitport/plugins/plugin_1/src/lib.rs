use api::*;
#[derive(Default)]
struct Service;
impl Operation for Service {
    fn create() -> Self {
        Self::default()
    }
    fn stream(&self, seed: u64, mut visitor: traitport::ByteVisitor<'_>) -> u64 {
        // Treat both stream lengths as runtime input so the compiler cannot
        // unroll the entire retry into thirteen layout-sensitive call sites.
        let [first, retry] = std::hint::black_box([4u64, 8]);
        for j in 0..first {
            if !visitor.visit(&(seed + j).to_le_bytes()) {
                return 0;
            }
        }
        if !visitor.visit(&[]) {
            return 0;
        }
        for j in 0..retry {
            if !visitor.visit(&(seed + j + 17).to_le_bytes()) {
                return 0;
            }
        }
        seed + 24
    }
}
traitport::export!(api::OperationModule => Service);

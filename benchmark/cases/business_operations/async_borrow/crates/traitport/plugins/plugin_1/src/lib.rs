//! Suspend once, then consume the original request and context on resumption.
struct Handler;

impl api::Operation for Handler {
    fn create() -> Self {
        Self
    }

    fn poll(&self, request: &[u8], context: &[u64; 1], state: &mut [u64]) -> bool {
        if state[0] == 0 {
            state[0] = 1;
            return false;
        }
        state[0] = request
            .iter()
            .fold(context[0], |h, &b| h.rotate_left(7) ^ u64::from(b));
        true
    }
}

traitport::export!(api::OperationModule => Handler);

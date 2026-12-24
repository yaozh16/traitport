//! Keep both borrows live across one wake and a second poll.
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::{RNone, ROption, RSlice, RSome};

struct Service;

struct Request<'a> {
    fields: RSlice<'a, u8>,
    context: &'a u64,
    waiting: bool,
}

impl api::Resume for Request<'_> {
    fn poll_once(&mut self, signal: api::WakeRef<'_>) -> ROption<u64> {
        if self.waiting {
            self.waiting = false;
            signal.notify();
            return RNone;
        }
        // Read the retained borrows only after the executor has resumed us.
        RSome(self.fields.iter().fold(*self.context, |state, byte| {
            state.rotate_left(7) ^ u64::from(*byte)
        }))
    }
}

impl api::Operation for Service {
    fn invoke<'a>(&'a self, request: RSlice<'a, u8>, context: &'a u64) -> api::Task<'a> {
        api::Resume_TO::from_value(
            Request {
                fields: request,
                context,
                waiting: true,
            },
            abi_stable::sabi_trait::TD_Opaque,
        )
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service, abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}

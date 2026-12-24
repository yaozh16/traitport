//! Allow, deny or rewrite the input before the host consumes it.

use api::{Action, Decision};
#[no_mangle]
pub extern "C" fn before(value: u64) -> Decision {
    match value % 8 {
        0 => Decision {
            action: Action::Deny,
            value,
        },
        1 => Decision {
            action: Action::Rewrite,
            value: value ^ 71,
        },
        _ => Decision {
            action: Action::Allow,
            value: 0,
        },
    }
}

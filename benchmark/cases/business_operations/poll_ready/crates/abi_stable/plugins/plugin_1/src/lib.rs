//! Keep both sockets in the plugin while the host polls the read descriptor.
use abi_stable::prefix_type::PrefixTypeTrait;
use std::os::unix::net::UnixStream;

struct Service {
    rx: UnixStream,
    tx: UnixStream,
}

impl Default for Service {
    fn default() -> Self {
        let (rx, tx) = UnixStream::pair().unwrap();
        Self { rx, tx }
    }
}

impl api::Operation for Service {
    fn descriptor(&self) -> i32 {
        std::os::fd::AsRawFd::as_raw_fd(&self.rx)
    }
    fn signal(&self) {
        std::io::Write::write_all(&mut &self.tx, &[7]).unwrap();
    }
    fn drain(&self) -> u64 {
        let mut b = [0];
        std::io::Read::read_exact(&mut &self.rx, &mut b).unwrap();
        b[0] as u64
    }
}

extern "C" fn create() -> api::Object {
    api::Operation_TO::from_value(Service::default(), abi_stable::sabi_trait::TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}

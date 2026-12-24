//! Stable interface containers and borrowed UTF-8 views.
//!
//! On Unix and Windows, storage is independent of a plugin's Rust allocator.
//! Matching native descriptors permit those allocations to move between images.
//! Other targets use local Rust allocation and retain ordinary value encoding,
//! as do containers with unsupported native element types.
//! Short strings store their bytes inline. Conversions from standard containers
//! move or copy their elements into independent storage.
mod allocation;
mod string;
mod vector;

pub use crate::value::Utf8View;
#[cfg(target_os = "linux")]
pub(crate) use allocation::platform as linux_alloc;
pub(crate) use allocation::Allocation;
pub use string::String;
pub use vector::{IntoIter, Vec};

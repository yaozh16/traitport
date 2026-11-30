//! Owned interface data with a stable layout and a process allocator domain.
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

pub use string::String;
pub use vector::{IntoIter, Vec};

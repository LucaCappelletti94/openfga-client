#![doc = include_str!("../README.md")]
#![no_std]
#![warn(
    missing_debug_implementations,
    rust_2018_idioms,
    unreachable_pub,
    clippy::pedantic
)]
#![forbid(unsafe_code)]

extern crate alloc;

pub use prost_wkt_types;

mod conversions;
mod display;

#[expect(
    clippy::doc_markdown,
    clippy::must_use_candidate,
    clippy::too_many_lines,
    clippy::uninlined_format_args,
    reason = "prost-build and pbjson-build write this code"
)]
mod generated {
    include!("gen/openfga.v1.rs");
    include!("gen/openfga.v1.serde.rs");
}

pub use generated::*;

/// The encoded `FileDescriptorSet` of the `openfga.v1` protos, with their comments and custom
/// options.
pub const FILE_DESCRIPTOR_SET: &[u8] = include_bytes!("gen/openfga.v1.bin");

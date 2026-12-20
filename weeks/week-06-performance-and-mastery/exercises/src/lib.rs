//! Week 6 exercises.
//!
//! Each module is one topic. Run one module's tests with
//! `cargo test -p week06 <module>`, for example `cargo test -p week06 ring_buffer`.
//!
//! Modules that contain `unsafe` code must also pass under Miri:
//! `cargo +nightly miri test -p week06 ring_buffer`.

pub mod layout;
pub mod macros;
pub mod mini_vec;
pub mod perf;
pub mod ring_buffer;
pub mod unsafe_basics;
pub mod versioning;

#[cfg(test)]
pub(crate) mod alloc_count;

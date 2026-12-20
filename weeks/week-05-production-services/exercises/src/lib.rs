//! Week 5 exercises: building production services.
//!
//! Each module is one topic. Implement every `todo!()` until its tests pass.
//! Run one module with `cargo test -p week05 <module>`, for example
//! `cargo test -p week05 api_errors`.
//!
//! Suggested order: the order of the `pub mod` lines below.

pub mod api_errors;
pub mod architecture;
pub mod idempotency;
pub mod middleware;
pub mod projections;
pub mod resilience;
pub mod routing;
pub mod runtime;

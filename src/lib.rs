//! Few-qubit quantum simulator and noise engine. See `docs/` for the design.
//!
//! Qubit 0 is the least significant bit of a basis index.

#![forbid(unsafe_code)]

pub mod circuit;
pub mod cli;
pub mod engine;
pub mod error;
pub mod linalg;
pub mod metrics;
pub mod quantum;
pub mod report;
pub mod sampling;

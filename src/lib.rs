//! Rust port of the RTC (tax reform) calculators published by Receita Federal.
//! Parity with the Java original is the only goal.

pub mod dados;
pub mod decimal;
pub mod json;
pub mod http;

/// Crate version, printed by the binary.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

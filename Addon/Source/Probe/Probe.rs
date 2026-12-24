//! # Addon::Probe::Probe: compiled probe bootstrap
//!
//! ## Contract
//!
//! - `Const:&str`: the compiled probe bootstrap, built by `Compile::Probe!`
//!   from `Probe.ts`.
//! - `Source::Const`: the TypeScript source text tracked by `include_str!` so
//!   cargo rebuilds when it changes.
//!
//! ## Limits
//!
//! - A compile-time string constant; it does not read the file at run time.

pub mod Source;

/// Compiled probe bootstrap.
pub const Const:&str = Compile::Probe!("Probe.ts");

//! # Water::Probe: the compiled probe bootstrap
//!
//! ## What this is
//!
//! `Addon/Probe.ts` is the surveyor probe source. `Compile::Probe!` compiles it
//! with Rest at compile time (Rest as a library dependency of the proc macro)
//! and expands to the emitted JavaScript as `Bootstrap`, shared by the napi-rs
//! addon (`Element/Water/Addon`) and Shock (the reverse probe).
//!
//! ## What it refuses
//!
//! - A missing or uncompilable probe source: the macro fails the build.

/// Tracks the probe source so cargo rebuilds when it changes.
const _Source:&str = include_str!("../../Addon/Probe.ts");

/// Probe bootstrap compiled from `Addon/Probe.ts` by Rest at compile time.
pub const Bootstrap:&str = Compile::Probe!("Addon/Probe.ts");

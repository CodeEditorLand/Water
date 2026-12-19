//! # Addon::Probe: the compiled probe bootstrap
//!
//! ## What this is
//!
//! `Probe.ts` is the surveyor probe source. `Compile::Probe!` compiles it with
//! Rest at compile time (Rest is a library dependency of the proc macro) and
//! expands to the emitted JavaScript as `Bootstrap`, which the addon runs in
//! the host context on load.
//!
//! ## What it refuses
//!
//! - A missing or uncompilable probe source: the macro fails the build.

/// Tracks the probe source so cargo rebuilds when it changes.
const _Source:&str = include_str!("../Probe.ts");

/// Probe bootstrap compiled from `Probe.ts` by Rest at compile time.
pub const Bootstrap:&str = Compile::Probe!("Probe.ts");

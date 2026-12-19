//! # Addon::Probe: the compiled probe bootstrap
//!
//! ## Contract
//!
//! - `Bootstrap:&str`: JavaScript bootstrap compiled from `Probe.ts` at compile
//!   time by `Compile::Probe!`.
//! - `_Source:&str`: includes `../Probe.ts` so cargo rebuilds when the source
//!   changes.
//! - Refuses a missing or uncompilable probe source at build time (mechanism:
//!   proc-macro compile error).
//!
//! ## Limits
//!
//! - Compilation happens at build time; it does not read or compile `Probe.ts`
//!   at runtime.
//! - `Bootstrap` is emitted JavaScript text, not a validated runtime result.

/// Tracks the probe source so cargo rebuilds when it changes.
const _Source:&str = include_str!("../Probe.ts");

/// Probe bootstrap compiled from `Probe.ts` by Rest at compile time.
pub const Bootstrap:&str = Compile::Probe!("Probe.ts");

//! # Script::Drain: the expression that drains the addon's memory store
//!
//! ## Contract
//!
//! - `Text:&str`: compiled `Drain/Drain.ts` (Rest, build time); an IIFE that
//!   calls `globalThis.__WaterNative.drain()` when the addon exposes `drain`
//!   and returns the JSON array text, else `'[]'`.
//! - Refuses a missing or uncompilable source (mechanism: `Compile::Probe!`
//!   macro fails the build).
//!
//! ## Limits
//!
//! - Returns the addon's text verbatim; it does not validate the JSON.

/// Tracks the script source so cargo rebuilds when it changes.
const _Source:&str = include_str!("../Drain/Drain.ts");

/// Compiled `Drain.ts` (Rest, build time).
pub const Text:&str = Compile::Probe!("Drain/Drain.ts");

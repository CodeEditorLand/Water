//! # Script::Drain: the expression that drains the addon's memory store
//!
//! ## What this is
//!
//! Compiles `Drain/Drain.ts` with Rest at build time; the compiled text is an
//! IIFE that calls `globalThis.__WaterNative.drain()` and returns the JSON
//! array text (or `'[]'` when no probe is loaded).
//!
//! ## What it refuses
//!
//! - A missing or uncompilable source: the macro fails the build.

/// Tracks the script source so cargo rebuilds when it changes.
const _Source:&str = include_str!("../Drain/Drain.ts");

/// Compiled `Drain.ts` (Rest, build time).
pub const Text:&str = Compile::Probe!("Drain/Drain.ts");

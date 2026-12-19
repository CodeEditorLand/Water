//! # Script::Switch: the expression that toggles the probe switch
//!
//! ## What this is
//!
//! Compiles `Switch/Switch.ts` with Rest at build time; the compiled text is a
//! function expression called via `Runtime.callFunctionOn` with `"on"` or
//! `"off"`, calling `__WaterNative.arm(Mode === "on")`.
//!
//! ## What it refuses
//!
//! - A missing or uncompilable source: the macro fails the build.

/// Tracks the script source so cargo rebuilds when it changes.
const _Source:&str = include_str!("../Switch/Switch.ts");

/// Compiled `Switch.ts` (Rest, build time).
pub const Text:&str = Compile::Probe!("Switch/Switch.ts");

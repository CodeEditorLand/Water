//! # Script::Switch: the expression that toggles the probe switch
//!
//! ## Contract
//!
//! - `Text:&str`: compiled `Switch/Switch.ts` (Rest, build time); a function
//!   expression taking `Mode` that calls `__WaterNative.arm(Mode === "on")`
//!   when the addon exposes `arm` and returns `Mode`, else `'no-probe'`. When
//!   `Mode` is `"on"` it also records one `CDP/switch` row and lets a record
//!   failure surface instead of swallowing it.
//! - `MUST` be called via `Runtime.callFunctionOn` with `"on"` or `"off"`; any
//!   other value disarms the probe.
//! - Refuses a missing or uncompilable source (mechanism: `Compile::Probe!`
//!   macro fails the build).
//!
//! ## Limits
//!
//! - Returns `'no-probe'` when no addon is loaded; the caller treats that as an
//!   outcome string.

/// Tracks the script source so cargo rebuilds when it changes.
const _Source:&str = include_str!("../Switch/Switch.ts");

/// Compiled `Switch.ts` (Rest, build time).
pub const Text:&str = Compile::Probe!("Switch/Switch.ts");

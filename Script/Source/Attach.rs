//! # Script::Attach: the expression that loads the probe addon in a target
//!
//! ## Contract
//!
//! - `Text:&str`: compiled `Attach/Attach.ts` (Rest, build time); an IIFE
//!   taking the probe path argument that loads the addon with `process.dlopen`
//!   when available, else `process.getBuiltinModule("module")._load`, else
//!   `require`, and returns `'installed'`.
//! - Refuses a missing or uncompilable source (mechanism: `Compile::Probe!`
//!   macro fails the build).
//!
//! ## Limits
//!
//! - The compiled text performs no I/O until it is called in the target; it
//!   does not read `globalThis.__WaterProbePath__`.

/// Tracks the script source so cargo rebuilds when it changes.
const _Source:&str = include_str!("../Attach/Attach.ts");

/// Compiled `Attach.ts` (Rest, build time).
pub const Text:&str = Compile::Probe!("Attach/Attach.ts");
